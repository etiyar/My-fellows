//! Slapstick: a pet fires a toy rocket at a pet that breathes fire, or pushes the red button and jets drop cartoon bombs.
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
const HIT: f32 = 0.4;
/// The rocket: first and last speed (px/s), and how long it flies at most.
const SPEED: (f32, f32) = (110.0, 250.0);
const FLY_MS: i64 = 11_000;
/// From here the fire reaches it, and here it goes off.
const FIRE_AT: f32 = 150.0;
const MELTS_AT: f32 = 74.0;
const TOUCH: f32 = 26.0;
/// Bombs: soot this near, flight that near.
const SOOT_AT: f32 = 62.0;
const RUN_AT: f32 = 240.0;
const SOOT_MS: u64 = 12_000;
const JET_UP: f32 = 200.0;
const PRANK_CD_MS: i64 = 12 * 60_000;

/// The red button rests: nobody pushes it of his own accord and no menu offers it. It comes back with parcels instead of
/// bombs, so the jets, the drawings and the scene itself stay ready (`Together::new` still plays it).
pub(super) const RAID_RESTS: bool = true;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Prank {
    /// The rocket is for `to`. `hits`: it cannot stop it. `over`: ms since the bang.
    Rocket { to: String, hits: bool, burns: bool, over: Option<i64> },
    /// `last`: the one for the pet itself has been dropped.
    Raid { ms: i64, last: bool, over: Option<i64> },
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
        (w("rocket", has("rocket") && self.target(lo, hi).is_some()), w("raid", (self.forced == Some("raid") || !RAID_RESTS) && has("raid") && !self.others.is_empty()))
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
        steps.push(play(self.prank_clip(if rocket { "rocket" } else { "raid" }, s)?, false));
        if rocket {
            steps.push(Step::Fire);
            steps.push(play(format!("recoil_{s}"), false));
            steps.push(Step::Sleep { clip: format!("peek_{s}"), ms: FLY_MS + 4000 });
        } else {
            steps.push(Step::Button);
            steps.push(play(format!("skyward_{s}"), false));
            steps.push(Step::Sleep { clip: format!("hide_{s}"), ms: 20_000 });
        }
        self.pose = Pose::Side;
        Some(())
    }

    /// `Step::Fire`: the rocket is on its way.
    pub(super) fn fire_rocket(&mut self) {
        // It may be busy by now, but it was free when this one took aim.
        let Some(to) = self.prank_to.take().filter(|t| self.others.iter().any(|o| o.name == *t)) else { return };
        let k = self.size_ratio.max(0.1);
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        self.sky.rocket = Some(Rocket { x: self.x + d * MUZZLE.0 * k, h: MUZZLE.1 * k, vx: d * SPEED.0, vh: 20.0, ms: 0 });
        for i in 0..6 {
            let v = -20.0 - 16.0 * i as f32;
            self.emit(Kind::Smoke, MUZZLE.0 - 90.0, MUZZLE.1, (v, 6.0));
        }
        self.prank = Some(Prank::Rocket { to, hits: self.rng.next_f32() < HIT, burns: false, over: None });
    }

    /// `Step::Button`.
    pub(super) fn push_button(&mut self, lo: f32, hi: f32) {
        let d = if self.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
        for n in 0..3 {
            let back = 150.0 + 95.0 * n as f32;
            let x = if d > 0.0 { lo - back } else { hi + back };
            let drops = (0..2)
                .map(|_| lo + (hi - lo) * (0.08 + 0.84 * self.rng.next_f32()))
                // Its own one comes later.
                .filter(|x| (x - self.x).abs() > 90.0)
                .collect();
            self.sky.jets.push(Jet { x, h: JET_UP + 26.0 * (n % 2) as f32, dir: d, drops });
        }
        self.prank = Some(Prank::Raid { ms: 0, last: false, over: None });
    }

    /// The waiting pose ends, and this comes next.
    fn go_on(&mut self, next: Vec<Step>) {
        self.queue = next.into();
        if let State::Sleeping { left_ms } = &mut self.state {
            *left_ms = 0;
        }
    }

    /// Hears the rocket: up and away, to and fro.
    fn fly_for_it(&mut self, from: f32, lo: f32, hi: f32) {
        self.drop_everything();
        self.sign(Kind::Exclaim);
        let away = if self.x >= from { 1.0 } else { -1.0 };
        self.facing = if away > 0.0 { Facing::Right } else { Facing::Left };
        self.pose = Pose::Side;
        let (near, far) = if away > 0.0 { (lo + (hi - lo) * 0.45, hi) } else { (hi - (hi - lo) * 0.45, lo) };
        self.queue.push_back(Step::Takeoff { to_alt: 0.0 });
        for i in 0..8 {
            let alt = self.max_alt.min(170.0) * if i % 2 == 0 { 0.7 } else { 0.95 };
            self.queue.push_back(Step::Cruise { target: if i % 2 == 0 { far } else { near }, alt, land: false });
        }
        self.queue.push_back(Step::FlyDown);
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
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

    /// Away from a bomb at `x`.
    fn scatter(&mut self, x: f32, lo: f32, hi: f32) {
        if !matches!(self.state, State::Sit { .. } | State::SideIdle { .. } | State::Walk { .. }) || self.is_airborne() {
            return;
        }
        let d = if self.x >= x { 1.0 } else { -1.0 };
        let d = if (d > 0.0 && hi - self.x < 80.0) || (d < 0.0 && self.x - lo < 80.0) { -d } else { d };
        let to = (self.x + d * 260.0).clamp(lo, hi);
        self.drop_everything();
        self.facing = if d > 0.0 { Facing::Right } else { Facing::Left };
        self.pose = Pose::Side;
        self.sign(Kind::Exclaim);
        let s = side(self.facing);
        let steps = if self.can_dash(s) {
            let mut v = self.dash_steps(to, None);
            v.push(Step::Play { clip: format!("turn_{s}"), reverse: true, hold: false });
            v
        } else {
            vec![Step::Walk { target: to, run: self.pack.has(&format!("run_{s}")) }, Step::Play { clip: format!("stand_{s}"), reverse: true, hold: false }]
        };
        self.queue.extend(steps);
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }
}

pub(super) fn direct(cats: &mut [Cat], dt: u32, lo: f32, hi: f32) {
    for i in 0..cats.len() {
        if !cats[i].active || cats[i].prank.is_none() && cats[i].sky.is_empty() {
            continue;
        }
        let now = cats[i].now_ms;
        for x in cats[i].sky.tick(dt, now, lo, hi) {
            for (j, c) in cats.iter_mut().enumerate().filter(|(_, c)| c.active && !c.is_carried() && c.alt < 40.0) {
                let d = (c.x - x).abs();
                if d < SOOT_AT {
                    c.sooty();
                }
                if d < RUN_AT && j != i {
                    c.scatter(x, lo, hi);
                }
            }
        }
        match cats[i].prank.clone() {
            Some(Prank::Rocket { to, hits, burns, over }) => rocket(cats, i, &to, (hits, burns, over), dt, lo, hi),
            Some(Prank::Raid { ms, last, over }) => raid(cats, i, (ms, last, over), dt, lo, hi),
            None => {}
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
        if ms > 500 && waits {
            let s = side(cats[i].facing);
            let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
            if hits {
                cats[i].go_on(vec![play("cheer", false), play("turn", true)]);
                cats[i].sign(Kind::Heart);
            } else {
                // Now the other one is angry.
                cats[i].sign(Kind::Sweat);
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
            } else {
                cats[j].sooty();
            }
        }
        if bang && burns {
            cats[j].sign(Kind::Anger);
            // It lands and starts the fire pass at once, before it thinks of anything else.
            let d = if cats[i].x >= cats[j].x { 1.0 } else { -1.0 };
            if !cats[j].gecis_mumkun(lo, hi) {
                // No room for a pass: it blows at him from the floor.
                let clip = cats[j].clip_for("breath", if d > 0.0 { "right" } else { "left" });
                if cats[j].pack.has(&clip) {
                    cats[j].facing = if d > 0.0 { Facing::Right } else { Facing::Left };
                    cats[j].queue.push_back(Step::Play { clip, reverse: false, hold: false });
                }
            } else if cats[j].strafe_play != Frequency::Off && cats[i].can_dash("left") && cats[i].can_dash("right") {
                (cats[j].chase_dir, cats[j].forced) = (Some(d), Some("strafe"));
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

fn raid(cats: &mut [Cat], i: usize, (ms, mut last, mut over): (i64, bool, Option<i64>), dt: u32, _lo: f32, _hi: f32) {
    if ms == 0 {
        for c in cats.iter_mut().filter(|c| c.active && c.free_guest()) {
            c.sign(Kind::Exclaim);
        }
    }
    let ms = ms + dt as i64;
    let quiet = cats[i].sky.jets.is_empty() && cats[i].sky.bombs.is_empty();
    if quiet && !last {
        // One is left, and it knows where the button was pushed.
        last = true;
        let x = cats[i].x;
        cats[i].sky.bombs.push(crate::sky::Bomb { x, h: JET_UP + 40.0, vx: 0.0, vh: 0.0 });
    } else if quiet && over.is_none() {
        over = Some(0);
    }
    if let Some(t) = &mut over {
        *t += dt as i64;
        if *t > 900 {
            let s = side(cats[i].facing);
            // Picked up or woken in between, it does something else by now.
            if matches!(cats[i].state, State::Sleeping { .. }) && cats[i].clip.starts_with("hide") {
                cats[i].go_on(vec![Step::Play { clip: format!("turn_{s}"), reverse: true, hold: false }]);
            }
            cats[i].prank = None;
            return;
        }
    }
    cats[i].prank = (ms < 30_000).then_some(Prank::Raid { ms, last, over });
}
