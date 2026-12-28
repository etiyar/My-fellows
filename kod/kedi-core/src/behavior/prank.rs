//! Slapstick: a pet fires a toy rocket at a pet that breathes fire, or pushes the red button and jets drop parcels
//! (`behavior/show.rs`).
//! Nobody is hurt: whoever is too near a bang is dizzy and full of soot for a while.
//! The pack says who can do it (scene roles `rocket`, `raid`) and who can be shot down (`sooty`).
use super::*;
use crate::fx::Kind;
use crate::sky::{Jet, Rocket, Sky};

/// Where the rocket leaves the tube (px of the pet).
const MUZZLE: (f32, f32) = (72.0, 54.0);
/// The other one has to be this far away, or there is no chase. A narrow screen (a phone) takes less.
const FAR: f32 = 260.0;
pub(super) fn far(lo: f32, hi: f32) -> f32 {
    FAR.min((hi - lo) * 0.5)
}
/// Both need this much width.
pub(super) const ROOM: f32 = 240.0;
/// How often the first one hits, and the second one.
const HIT: (f32, f32) = (0.35, 0.6);
/// The rocket: first and last speed (px/s), and how long it flies at most.
const SPEED: (f32, f32) = (110.0, 250.0);
const FLY_MS: i64 = 11_000;
/// From here the fire reaches it, and here it goes off.
const FIRE_AT: f32 = 150.0;
const MELTS_AT: f32 = 74.0;
const TOUCH: f32 = 26.0;
/// The chase: the fastest it flies (px/s), how far behind the other one its body stays, how long everything may last.
const HUNT_V: f32 = 330.0;
const BEHIND: f32 = 205.0;
const CHASE_MS: i64 = 24_000;
/// It runs so long after the dive has begun.
const RUNS_MS: i64 = 260;
/// Where the tube stands beside the pet (px).
const TUBE_AT: f32 = 54.0;
/// So often a second rocket follows the first one, if the other one is this far away.
const AGAIN: (f32, f32) = (0.7, 190.0);
const SOOT_MS: u64 = 12_000;
/// Jets fly no higher than this over the floor.
const MOST_UP: f32 = 420.0;
pub(super) const PRANK_CD_MS: i64 = 12 * 60_000;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Prank {
    /// The rocket is for `to`. `hits`: it cannot stop it. `over`: ms since the bang.
    Rocket { to: String, hits: bool, burns: bool, over: Option<i64> },
    /// The angry one comes after it. `runs`: since when it runs (ms of the chase).
    Chase { by: String, dir: f32, ms: i64, runs: Option<i64> },
}

/// The fire pass behind one that runs: where to be, and how fast it is (px/s).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Hunt {
    pub goal: f32,
    pub v: f32,
}

impl Hunt {
    /// The next place. It speeds up and slows down softly; over the last flames it only glides on.
    pub fn fly(&mut self, x: f32, dir: f32, after: bool, r: f32, dt: i64) -> f32 {
        let sec = dt as f32 / 1000.0;
        let want = if after { ((self.goal - x) * dir * 3.0).clamp(0.0, HUNT_V * r) } else { gecis::HIZ * r };
        self.v += (want - self.v).clamp(-460.0 * r * sec, 620.0 * r * sec);
        x + dir * self.v * sec
    }
}

impl Cat {
    pub fn sky(&self) -> &Sky {
        &self.sky
    }

    /// 0 clean to 100 black. It wears off at the end.
    pub fn soot(&self) -> u32 {
        (self.soot_until.saturating_sub(self.now_ms) / 30).min(100) as u32
    }

    fn sooty(&mut self) {
        self.soot_until = self.now_ms + SOOT_MS;
        self.seen.smoke_until = self.now_ms + 5000;
        self.sign(Kind::Dizzy);
    }

    pub(super) fn prank_clip(&self, role: &str, s: &str) -> Option<String> {
        self.pack.clips.iter().find(|(n, c)| n.ends_with(s) && c.scene.as_ref().is_some_and(|x| x.role.as_deref() == Some(role))).map(|(n, _)| n.clone())
    }

    /// Could be shot at now.
    pub(super) fn is_target(&self) -> bool {
        self.free_guest() && self.max_alt >= 60.0 && ["left", "right"].iter().all(|s| self.can_fly_side(s) && self.prank_clip("sooty", s).is_some())
    }

    /// The one it would fire at: (name, which way).
    fn target(&self, lo: f32, hi: f32) -> Option<(String, Facing)> {
        let o = self.others.iter().filter(|o| o.target && (o.x - self.x).abs() >= far(lo, hi) * self.size_ratio.min(1.0)).min_by(|a, b| (a.x - self.x).abs().total_cmp(&(b.x - self.x).abs()))?;
        Some((o.name.clone(), if o.x > self.x { Facing::Right } else { Facing::Left }))
    }

    /// (weight of the rocket, weight of the red button)
    pub(super) fn prank_weights(&self, lo: f32, hi: f32) -> (f32, f32) {
        if !self.feat_scenes || !self.feat_pair || self.floor.is_some() || self.stage_taken() || hi - lo < ROOM {
            return (0.0, 0.0);
        }
        let w = |name: &str, can: bool| {
            let asked = self.forced == Some(name);
            if can && (asked || self.prank_cd_ms <= 0) { if asked { 1.0 } else { self.params.w_yawn.max(self.params.w_stretch) * 0.35 } } else { 0.0 }
        };
        let has = |role: &str| self.prank_clip(role, "right").is_some() && self.prank_clip(role, "left").is_some();
        (w("rocket", has("rocket") && self.target(lo, hi).is_some()), w("raid", has("raid") && self.parcels.is_none() && !self.others.is_empty()))
    }

    pub(super) fn prank_steps(&mut self, rocket: bool, lo: f32, hi: f32, steps: &mut Vec<Step>) -> Option<()> {
        self.prank_to = if rocket { Some(self.target(lo, hi)?.0) } else { None };
        let face = if rocket { self.target(lo, hi)?.1 } else if self.x < (lo + hi) / 2.0 { Facing::Right } else { Facing::Left };
        self.prank_cd_ms = PRANK_CD_MS;
        self.turn_to(face, steps);
        let s = side(face);
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        if self.pose == Pose::Front {
            steps.push(play(format!("turn_{s}"), false));
        }
        let clip = self.prank_clip(if rocket { "rocket" } else { "raid" }, s)?;
        if rocket {
            // It eyes the other one while the tube comes up beside it, pats it and takes it.
            self.shots = 0;
            steps.push(Step::Tube);
            steps.push(Step::Sleep { clip: format!("peek_{s}"), ms: 1100 });
            steps.push(Step::Sleep { clip: format!("cheer_{s}"), ms: 600 });
        }
        steps.push(play(clip, false));
        if rocket {
            steps.push(Step::Fire);
            steps.push(play(format!("recoil_{s}"), false));
            steps.push(Step::Sleep { clip: format!("peek_{s}"), ms: FLY_MS + 4000 });
        } else {
            steps.push(Step::Button);
            steps.push(play(format!("skyward_{s}"), false));
            steps.push(Step::Sleep { clip: format!("skyward_{s}"), ms: 2200 });
            steps.push(play(format!("turn_{s}"), true));
        }
        self.pose = if rocket { Pose::Side } else { Pose::Front };
        Some(())
    }

    /// `Step::Fire`: the rocket is on its way.
    pub(super) fn fire_rocket(&mut self) {
        // It may be busy by now, but it was free when this one took aim.
        let Some(to) = self.prank_to.take().filter(|t| self.others.iter().any(|o| o.name == *t)) else { return };
        self.shots += 1;
        let k = self.size_ratio.max(0.1);
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        self.sky.rocket = Some(Rocket { x: self.x + d * MUZZLE.0 * k, h: MUZZLE.1 * k, vx: d * SPEED.0, vh: 20.0, ms: 0 });
        for i in 0..6 {
            let v = -20.0 - 16.0 * i as f32;
            self.emit(Kind::Smoke, MUZZLE.0 - 90.0, MUZZLE.1, (v, 6.0));
        }
        self.prank = Some(Prank::Rocket { to, hits: self.rng.next_f32() < if self.shots > 1 { HIT.1 } else { HIT.0 }, burns: false, over: None });
    }

    /// `Step::Tube`.
    pub(super) fn bring_tube(&mut self) {
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        self.sky.tube = Some(crate::sky::Tube { x: self.x + d * TUBE_AT * self.size_ratio, up: 0.01, wanted: true, held: false });
    }

    /// The tube is there as long as it is needed, and only once: beside the pet or in its paws.
    fn mind_tube(&mut self) {
        let used = |n: &str| ["aim", "recoil", "peek", "cheer"].iter().any(|c| n.starts_with(c));
        let wanted = used(&self.clip) || self.queue.iter().any(|s| matches!(s, Step::Play { clip, .. } | Step::Sleep { clip, .. } if used(clip)));
        let drawn = self.current_clip().is_some_and(|c| c.order.get(self.player.frame() as usize) == Some(&0));
        let held = self.clip.starts_with("aim") || self.clip.starts_with("recoil") || self.clip.starts_with("cheer") && drawn;
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let x = self.x + d * TUBE_AT * self.size_ratio;
        if let Some(t) = &mut self.sky.tube {
            (t.wanted, t.held) = (wanted, held);
            if wanted {
                t.x = x;
            }
        }
    }

    /// `Step::Button`: jets cross the sky, high up, and let parcels go. How many, where and what is different every time.
    pub(super) fn push_button(&mut self, lo: f32, hi: f32) {
        let up = self.ceiling.min(MOST_UP) - 34.0;
        self.sky.ceiling = up;
        let jets = self.rng.range_u32(2, 3);
        let mut left = self.rng.range_u32(4, 6);
        for n in 0..jets {
            let d = if self.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
            let back = 150.0 + (260.0 + 420.0 * self.rng.next_f32()) * n as f32;
            let x = if d > 0.0 { lo - back } else { hi + back };
            let share = if n + 1 == jets { left } else { (left / (jets - n)).max(1) };
            left -= share;
            let drops = (0..share).map(|_| lo + (hi - lo) * (0.06 + 0.88 * self.rng.next_f32())).collect();
            self.sky.jets.push(Jet { x, h: up - 22.0 * (n % 2) as f32, dir: d, drops });
        }
        self.parcels = Some(show::Parcels::default());
    }

    /// The waiting pose ends, and this comes next.
    fn go_on(&mut self, next: Vec<Step>) {
        // It ends the way its last picture looks.
        self.pose = match next.last() {
            Some(Step::Play { clip, reverse: true, .. }) if clip.starts_with("turn") => Pose::Front,
            _ => Pose::Side,
        };
        self.queue = next.into();
        if let State::Sleeping { left_ms } = &mut self.state {
            *left_ms = 0;
        }
    }

    /// Hears the rocket: up and away, to and fro.
    fn fly_for_it(&mut self, from: f32, lo: f32, hi: f32) {
        self.sign(Kind::Exclaim);
        let away = if self.x >= from { 1.0 } else { -1.0 };
        let (near, far) = if away > 0.0 { (lo + (hi - lo) * 0.45, hi) } else { (hi - (hi - lo) * 0.45, lo) };
        let mut next = vec![Step::Takeoff { to_alt: 0.0 }];
        for i in 0..8 {
            let alt = self.max_alt.min(170.0) * if i % 2 == 0 { 0.7 } else { 0.95 };
            next.push(Step::Cruise { target: if i % 2 == 0 { far } else { near }, alt, land: false });
        }
        next.push(Step::FlyDown);
        self.forced = None;
        self.settle(Some(if away > 0.0 { Facing::Right } else { Facing::Left }), next);
        self.get_going();
    }

    /// Flies on where it is, far from `x`.
    fn keep_away(&mut self, x: f32, lo: f32, hi: f32) {
        let (near, far) = if self.x >= x { (lo + (hi - lo) * 0.62, hi) } else { (hi - (hi - lo) * 0.62, lo) };
        let first = (self.x - far).abs() > (self.x - near).abs();
        self.queue = (0..6).map(|i| Step::Cruise { target: if (i % 2 == 0) == first { far } else { near }, alt: self.max_alt.min(170.0) * if i % 2 == 0 { 0.7 } else { 0.95 }, land: false }).collect();
        self.queue.push_back(Step::FlyDown);
    }

    /// Comes down on `x` in a fire pass, from right behind it: takes off if it has to, never lands first.
    fn hunt_down(&mut self, x: f32, dir: f32, lo: f32, hi: f32) -> bool {
        let s = if dir > 0.0 { "right" } else { "left" };
        if !(self.can_fly_side(s) && gecis::var(&self.pack, s)) {
            return false;
        }
        let Some((low, boy)) = gecis::alcak_yukseklik(&self.pack, s, self.max_alt, &mut self.rng) else { return false };
        let r = self.size_ratio;
        let from = (x - dir * (BEHIND + gecis::DALIS_DX * 0.6) * r).clamp(lo, hi);
        let high = (self.max_alt * 0.85).max(low);
        self.squeeze = 1.0;
        let mut steps = Vec::new();
        if !self.is_airborne() {
            let f = if from >= self.x { Facing::Right } else { Facing::Left };
            if f == self.facing && self.pose == Pose::Front {
                steps.push(Step::Play { clip: format!("turn_{}", side(f)), reverse: false, hold: false });
            }
            self.face_for_takeoff(f, &mut steps);
            steps.push(Step::Takeoff { to_alt: 0.0 });
        }
        steps.push(Step::Cruise { target: from, alt: high, land: false });
        if (from - self.x) * dir < 0.0 {
            // It has flown past him: it turns in the air before it dives.
            steps.push(Step::Cruise { target: (from + dir * 14.0 * r).clamp(lo, hi), alt: high, land: false });
        }
        steps.push(Step::Strafe { dir, pass: CHASE_MS, low, boy });
        steps.push(Step::FlyDown);
        (self.forced, self.hunt) = (None, Some(Hunt { goal: x, v: 60.0 * r }));
        self.pose = Pose::Side;
        self.queue = steps.into();
        self.sign(Kind::Anger);
        match &mut self.state {
            State::Sleeping { left_ms } => *left_ms = 0,
            State::Fly { target, land, .. } => (*target, *land) = (self.x, false),
            _ => self.get_going(),
        }
        true
    }

    /// Turns to the rocket and blows.
    fn blow_at(&mut self, x: f32) {
        self.facing = if x >= self.x { Facing::Right } else { Facing::Left };
        self.queue.clear();
        self.queue.push_back(Step::FlyDown);
        self.klip_degistir(&format!("strafe_{}", side(self.facing)));
        self.state = State::Sleeping { left_ms: 1500 };
    }

    fn blow(&mut self) {
        let mouth = self.current_clip().and_then(|c| c.mouth.first().copied()).unwrap_or([60.0, 60.0]);
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        for _ in 0..2 {
            let (v, rise) = (150.0 + 90.0 * self.fx_rng.next_f32(), 34.0 * (self.fx_rng.next_f32() - 0.5));
            let up = mouth[1] + self.alt;
            self.fx.add(Kind::Flame, self.x + mouth[0] * self.size_ratio, up, (d * v, rise), self.now_ms, &mut self.fx_rng);
        }
    }

    /// Shot down: falls, lies there, gives up.
    fn crash(&mut self) {
        let s = side(self.facing);
        let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
        self.queue.clear();
        self.asleep = false;
        self.pose = Pose::Side;
        let down = self.prank_clip("sooty", s).unwrap_or_default();
        self.queue.push_back(Step::Play { clip: down, reverse: false, hold: false });
        self.queue.extend([play("flag", false), play("flag", false), play("sootsit", false), play("shake", false), play("stand", true)]);
        self.klip_degistir(&format!("sootfall_{s}"));
        let ms = (((2.0 * self.alt * self.size_ratio / 700.0).max(0.0).sqrt() * 1000.0) as i64).max(380);
        self.state = State::Fall { left_ms: ms, total_ms: ms, from_alt: self.alt };
        self.seen.smoke_until = self.now_ms + 9000;
        self.sign(Kind::Dizzy);
    }
}

pub(super) fn direct(cats: &mut [Cat], dt: u32, lo: f32, hi: f32) {
    for i in 0..cats.len() {
        if cats[i].hunt.is_some() && !cats.iter().any(|c| c.active && matches!(&c.prank, Some(Prank::Chase { by, .. }) if *by == cats[i].name)) {
            cats[i].give_up();
        }
        if !cats[i].active || cats[i].prank.is_none() && cats[i].sky.is_empty() {
            continue;
        }
        cats[i].mind_tube();
        let now = cats[i].now_ms;
        let gone = cats[i].sky.tick(dt, now, lo, hi);
        if !gone.is_empty() {
            let mut rng = cats[i].rng.clone();
            let gifts = show::choose_gifts(cats, &mut rng, gone.len());
            cats[i].rng = rng;
            for ((x, h), g) in gone.into_iter().zip(gifts) {
                if let Some(p) = cats[i].parcels.as_mut() {
                    p.drop(x, h, g);
                }
            }
        }
        match cats[i].prank.clone() {
            Some(Prank::Rocket { to, hits, burns, over }) => rocket(cats, i, &to, (hits, burns, over), dt, lo, hi),
            Some(Prank::Chase { by, dir, ms, runs }) => chase(cats, i, &by, (dir, ms + dt as i64, runs), lo, hi),
            None => {}
        }
    }
}

/// `j` is angry at `i`: it comes from behind, with fire. False: it cannot.
pub(super) fn begin_chase(cats: &mut [Cat], i: usize, j: usize, lo: f32, hi: f32) -> bool {
    let able = cats[i].can_dash("left") && cats[i].can_dash("right") && cats[j].strafe_play != Frequency::Off && cats[j].gecis_mumkun(lo, hi);
    if !able {
        return false;
    }
    let x = cats[i].x;
    // Away from it, unless there is no way to run: then it flies over him first.
    let away = if x >= cats[j].x { 1.0 } else { -1.0 };
    let way = |d: f32| if d > 0.0 { hi - x } else { x - lo };
    let dir = if way(away) >= (hi - lo) * 0.38 || way(away) >= way(-away) { away } else { -away };
    if !cats[j].hunt_down(x, dir, lo, hi) {
        return false;
    }
    cats[i].prank = Some(Prank::Chase { by: cats[j].name.clone(), dir, ms: 0, runs: None });
    true
}

/// It waits until the other one dives, runs with the flames behind it, over the edge and in again on the other side. The other
/// one stays behind it all the time, and comes down where it is alone.
fn chase(cats: &mut [Cat], i: usize, by: &str, (dir, ms, mut runs): (f32, i64, Option<i64>), lo: f32, hi: f32) {
    let j = cats.iter().position(|c| c.active && c.name == by && c.hunt.is_some());
    let waits = matches!(cats[i].state, State::Sleeping { .. } | State::Daring { .. });
    let running = matches!(cats[i].state, State::Dash { .. }) || matches!(cats[i].queue.front(), Some(Step::Dash { .. }));
    let Some(j) = j.filter(|_| ms < CHASE_MS && (waits || runs.is_some())) else {
        if waits {
            let s = side(cats[i].facing);
            let back = Step::Play { clip: format!("turn_{s}"), reverse: true, hold: false };
            cats[i].queue = vec![back].into();
            cats[i].pose = Pose::Front;
            cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        }
        cats[i].prank = None;
        return;
    };
    if let State::Sleeping { left_ms } | State::Daring { left_ms, .. } = &mut cats[i].state {
        *left_ms = (*left_ms).max(1000);
    }
    if let State::Strafe { t, .. } = cats[j].state {
        if runs.is_none() && t >= RUNS_MS {
            runs = Some(ms);
            cats[i].run_from_fire(dir, lo, hi);
        }
        // Whoever sits in the way runs too, or it would sit in the fire.
        let (x, near) = (cats[j].x, 330.0 * cats[j].size_ratio);
        for (n, c) in cats.iter_mut().enumerate().filter(|(n, _)| *n != i && *n != j) {
            let ahead = (c.x - x) * dir;
            if runs.is_some() && c.active && ahead > 0.0 && ahead < near + 20.0 * n as f32 && c.free_guest() && c.floor.is_none() && c.can_dash("left") && c.can_dash("right") {
                c.run_from_fire(dir, lo, hi);
            }
        }
        // Behind it as long as it runs away from here; when it is over the edge or stops, that was it.
        let flees = running && cats[i].arriving.is_none() && (cats[i].x - cats[j].x) * dir > 0.0;
        let k = cats[j].size_ratio;
        if let Some(h) = cats[j].hunt.as_mut().filter(|_| flees || runs.is_none()) {
            h.goal = cats[i].x - dir * BEHIND * k;
        }
        let gone = runs.is_some_and(|r| ms - r > 900) && !flees;
        if gone {
            let left = matches!(cats[i].arriving, Some(_)) || (cats[i].x - cats[j].x) * dir < 0.0;
            if let State::Strafe { t, pass, .. } = &mut cats[j].state {
                *pass = (*pass).min((*t - gecis::DALIS_MS).max(0));
            }
            // Far from where the other one ends.
            let to = if left == (dir > 0.0) { hi - (hi - lo) * 0.12 } else { lo + (hi - lo) * 0.12 };
            // It flies a lap of honour while the floor still burns.
            let (up, mid) = (cats[j].max_alt * 0.8, (to + (lo + hi) / 2.0) / 2.0);
            cats[j].queue = vec![Step::Cruise { target: mid, alt: up, land: false }, Step::Cruise { target: to, alt: up, land: false }, Step::FlyDown].into();
            cats[i].prank = None;
            return;
        }
    }
    cats[i].prank = Some(Prank::Chase { by: by.to_string(), dir, ms, runs });
}

impl Cat {
    /// Where its fire is about to be, while it hunts.
    pub(super) fn fire_ahead(&self) -> Option<f32> {
        let (h, State::Strafe { t, pass, dir, .. }) = (self.hunt.as_ref()?, &self.state) else { return None };
        (*t > 700 && *t < gecis::DALIS_MS + pass).then(|| self.x + dir * (170.0 * self.size_ratio + h.v * 0.8))
    }

    /// Runs over the edge with the fire behind it. It comes in again on the other side where nothing burns, or waits outside
    /// until the flames are out.
    fn run_from_fire(&mut self, dir: f32, lo: f32, hi: f32) {
        let k = self.size_ratio;
        let burns_from = self.x - dir * 130.0 * k;
        self.run_for_it(dir, lo, hi);
        let (inn, stop) = if dir > 0.0 { (lo, burns_from.min(lo + (hi - lo) * 0.3)) } else { (hi, burns_from.max(hi - (hi - lo) * 0.3)) };
        let Some(n) = self.queue.iter().position(|s| matches!(s, Step::Around)) else { return };
        if (stop - inn) * dir > 60.0 * k {
            // The slide takes some way too.
            let slide = 65.0 * k;
            if let Some(Step::Dash { target, .. }) = self.queue.get_mut(n + 1) {
                *target = if dir > 0.0 { (stop - slide).max(lo) } else { (stop + slide).min(hi) };
            }
        } else {
            self.queue.truncate(n);
            self.queue.push_back(Step::WaitOut { home: inn - dir * self.outside(), ms: 6_500 });
        }
    }

    /// Nobody left to chase: the fire stops, it climbs and comes down somewhere.
    fn give_up(&mut self) {
        match &mut self.state {
            State::Strafe { t, pass, .. } => *pass = (*pass).min((*t - gecis::DALIS_MS).max(0)),
            _ => {
                self.hunt = None;
                if self.queue.iter().any(|s| matches!(s, Step::Strafe { .. })) {
                    self.queue.retain(|s| !matches!(s, Step::Strafe { .. }));
                }
            }
        }
    }
}

fn rocket(cats: &mut [Cat], i: usize, to: &str, (hits, mut burns, over): (bool, bool, Option<i64>), dt: u32, lo: f32, hi: f32) {
    let j = cats.iter().position(|c| c.active && c.name == to);
    let k = cats[i].size_ratio.max(0.1);
    let Some(mut r) = cats[i].sky.rocket.clone() else {
        // The bang is over: the prank ends when the pet has seen it.
        let ms = over.unwrap_or(0) + dt as i64;
        let waits = matches!(cats[i].state, State::Sleeping { .. });
        // A hit is seen at once; a miss takes a moment to understand.
        if ms > if hits { 60 } else { 500 } && waits {
            let s = side(cats[i].facing);
            let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
            if hits {
                // It dances as long as the other one lies there and waves its flag.
                let mut dance = vec![play("cheer", false), play("cheer", false)];
                if cats[i].pack.has(&format!("tailchase_{s}")) {
                    dance.extend([play("stand", false), play("tailchase", false), play("turn", false)]);
                }
                dance.extend([play("cheer", false), play("turn", true)]);
                cats[i].go_on(dance);
                cats[i].sign(Kind::Heart);
            } else {
                // Now the other one is angry.
                cats[i].sign(Kind::Sweat);
                let play_again = cats[i].shots == 1 && j.is_some_and(|j| cats[j].is_airborne() && !cats[j].is_carried() && (cats[j].x - cats[i].x).abs() > AGAIN.1 * cats[i].size_ratio);
                if play_again && cats[i].rng.next_f32() < AGAIN.0 {
                    if let Some(j) = j {
                        // It has time for another one, while the other one still flies to and fro.
                        let f = if cats[j].x >= cats[i].x { Facing::Right } else { Facing::Left };
                        let aim = |c: &Cat, s: &str| c.prank_clip("rocket", s).unwrap_or_default();
                        let mut next = Vec::new();
                        if f != cats[i].facing {
                            next.extend([play("turn", true), Step::Face(f), Step::Play { clip: format!("turn_{}", side(f)), reverse: false, hold: false }]);
                        }
                        let s = side(f);
                        next.extend([Step::Play { clip: aim(&cats[i], s), reverse: false, hold: false }, Step::Fire]);
                        next.push(Step::Play { clip: format!("recoil_{s}"), reverse: false, hold: false });
                        next.push(Step::Sleep { clip: format!("peek_{s}"), ms: FLY_MS + 4000 });
                        cats[i].prank_to = Some(to.to_string());
                        cats[i].go_on(next);
                        cats[i].prank = None;
                        cats[j].keep_away(cats[i].x, lo, hi);
                        return;
                    }
                }
                if j.is_some_and(|j| begin_chase(cats, i, j, lo, hi)) {
                    return;
                }
                let runs = cats[i].can_dash("left") && cats[i].can_dash("right");
                if let Some(j) = j.filter(|j| runs && !cats[*j].gecis_mumkun(lo, hi)) {
                    let d = if cats[i].x >= cats[j].x { 1.0 } else { -1.0 };
                    cats[i].run_for_it(d, lo, hi);
                    cats[i].prank = None;
                    return;
                }
                let dares = runs && j.is_some_and(|j| cats[j].strafe_play != Frequency::Off);
                cats[i].go_on(if dares { vec![play("stand", false), Step::Dare(to.to_string()), play("stand", true)] } else { vec![play("turn", true)] });
            }
            cats[i].prank = None;
        } else {
            cats[i].prank = if ms > 6000 { None } else { Some(Prank::Rocket { to: to.to_string(), hits, burns, over: Some(ms) }) };
        }
        return;
    };
    let now = cats[i].now_ms;
    if r.ms == 0 {
        // Whatever it does: a rocket is a rocket.
        if let Some(j) = j.filter(|j| !cats[*j].is_carried() && !cats[*j].is_guest() && !cats[*j].is_airborne() && cats[*j].floor.is_none()) {
            cats[j].fly_for_it(r.x, lo, hi);
        }
    }
    r.ms += dt as i64;
    let aim = j.map(|j| (cats[j].x, (cats[j].alt + 42.0) * cats[j].size_ratio));
    let (ax, ah) = aim.unwrap_or((r.x + r.vx, r.h - 40.0));
    // Slower on a narrow screen, so the flight has its time there too.
    let speed = (SPEED.0 + (SPEED.1 - SPEED.0) * (r.ms as f32 / 5000.0).min(1.0)) * ((hi - lo) / 528.0).clamp(0.55, 1.0);
    let (dx, dh) = (ax - r.x, ah - r.h);
    let dist = dx.hypot(dh).max(1.0);
    // It turns slowly and wobbles, as a toy does.
    let turn = (3.2 * dt as f32 / 1000.0).min(1.0);
    let wobble = (r.ms as f32 / 170.0).sin() * 60.0;
    r.vx += (dx / dist * speed - r.vx) * turn;
    r.vh += (dh / dist * speed + wobble - r.vh) * turn;
    r.x = (r.x + r.vx * dt as f32 / 1000.0).clamp(lo - 60.0, hi + 60.0);
    r.h = (r.h + r.vh * dt as f32 / 1000.0).max(12.0);
    if r.ms / 70 != (r.ms - dt as i64) / 70 {
        let c = &mut cats[i];
        let (v, len) = (r.vx.hypot(r.vh).max(1.0), 11.0 * k);
        let (x, up) = (r.x - r.vx / v * len, (r.h - r.vh / v * len) / k);
        c.fx.add(if r.ms / 70 % 2 == 0 { Kind::Smoke } else { Kind::Flame }, x, up, (0.0, 4.0), now, &mut c.fx_rng);
    }
    let mut hits = hits;
    let mut bang = r.ms > FLY_MS || j.is_none();
    if let Some(j) = j {
        let reach = cats[j].size_ratio.max(0.4);
        if !hits && cats[j].is_airborne() && !cats[j].is_carried() && dist < FIRE_AT * reach && !burns && r.ms > 900 {
            cats[j].blow_at(r.x);
            burns = true;
        }
        if burns {
            cats[j].blow();
        }
        if burns && dist < MELTS_AT * reach {
            bang = true;
        } else if dist < TOUCH * reach.max(0.6) {
            bang = true;
            let floor = cats[j].is_carried() || !cats[j].is_target_clip();
            if !floor {
                cats[j].crash();
                hits = true;
            } else {
                cats[j].sooty();
            }
        }
        if bang && burns {
            cats[j].sign(Kind::Anger);
            if !cats[j].gecis_mumkun(lo, hi) {
                // No room for a pass: it blows at him from the floor.
                let d = if cats[i].x >= cats[j].x { 1.0 } else { -1.0 };
                let clip = cats[j].clip_for("breath", if d > 0.0 { "right" } else { "left" });
                if cats[j].pack.has(&clip) {
                    cats[j].facing = if d > 0.0 { Facing::Right } else { Facing::Left };
                    cats[j].queue.push_back(Step::Play { clip, reverse: false, hold: false });
                }
            } else {
                // It stays in the air until it is clear what the other one does next.
                cats[j].keep_away(cats[i].x, lo, hi);
            }
            if let State::Sleeping { left_ms } = &mut cats[j].state {
                *left_ms = 0;
            }
        }
    }
    if bang {
        cats[i].sky.bang(r.x, r.h, now);
        cats[i].sky.rocket = None;
    } else {
        cats[i].sky.rocket = Some(r);
    }
    cats[i].prank = Some(Prank::Rocket { to: to.to_string(), hits, burns, over });
}

impl Cat {
    fn is_target_clip(&self) -> bool {
        self.pack.has(&format!("sootfall_{}", side(self.facing)))
    }
}
