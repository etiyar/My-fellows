//! The voyage in the hot air balloon. An empty balloon drifts in from the side and touches down. One after the other leaps
//! into the basket; the pet that breathes fire is the burner. They rise, cross the screen, some sleep, some look down, a bird
//! flies beside them. On the other side the balloon comes down with a bump, everybody leaps out, and the wind takes it away.
//! Nobody is needed by name: whoever has a drawing for the rim (`rim`) hangs its paws over it, others just sit in it.
use super::*;
use crate::balloon::{Balloon, BASKET, RIM, SEAT, SIZES};
use crate::fx::Kind;

/// A bigger envelope only if they still fly so high; the smallest one may stay lower (px).
const FLIGHT: (f32, f32) = (80.0, 45.0);
/// How high they fly at most, over the floor (px).
const HIGH: f32 = 330.0;
/// So much higher sits the burner in the air (px).
const LOOKOUT: f32 = 34.0;
const COME_MS: f32 = 11_000.0;
/// Whoever is not in the basket by then stays at home.
const BOARD_MS: i64 = 42_000;
const LEAVE_MS: i64 = 22_000;
/// The voyage takes so long, whatever the width of the screen.
const CRUISE_MS: (f32, f32) = (34_000.0, 52_000.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Coming,
    Boarding,
    Rising,
    Cruise,
    Landing,
    Leaving,
    Away,
}

#[derive(Clone, Debug, PartialEq)]
struct Seat {
    name: String,
    /// Its place in the basket (px from the middle), and the drawing for the rim.
    dx: f32,
    rim: Option<String>,
    told: i64,
    aboard: bool,
    out: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Voyage {
    phase: Phase,
    ms: i64,
    from: (f32, f32),
    to: f32,
    /// 1.0: it crosses the screen to the right.
    dir: f32,
    high: f32,
    seats: Vec<Seat>,
    k: f32,
    bump: f32,
    bump_v: f32,
    cruise: f32,
    heat_in: i64,
    b: Balloon,
}

impl Voyage {
    pub(super) fn carries(&self, name: &str) -> bool {
        self.seats.iter().any(|s| s.name == name)
    }

    pub(super) fn shift_x(&mut self, d: f32) {
        (self.from.0, self.to, self.cruise, self.b.x) = (self.from.0 + d, self.to + d, self.cruise + d, self.b.x + d);
    }
}

/// Between the wind of the start and the wind of the end: slow, quick, slow.
fn ease(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

impl Cat {
    /// The clip with which it heats the air.
    fn burner(&self, s: &str) -> Option<String> {
        self.prank_clip("balloon", s)
    }

    /// The biggest balloon that this screen has room for: (which envelope, height of the flight).
    fn voyage_size(&self, lo: f32, hi: f32) -> Option<(usize, f32)> {
        let k = self.size_ratio.max(0.1);
        let sky = self.ceiling / k;
        let flight = |n: usize| (sky - Balloon::tall(n) - 6.0).min(HIGH);
        // Not wider than two fifths of the way, or it would fill the screen of a phone.
        let fits = |n: &usize| flight(*n) >= FLIGHT.0 && SIZES[*n].0 as f32 * k <= (hi - lo) * 0.4;
        let n = (0..SIZES.len()).find(fits).unwrap_or(SIZES.len() - 1);
        (flight(n) >= FLIGHT.1 && hi - lo > (BASKET.0 + 40.0) * k).then_some((n, flight(n)))
    }

    pub(super) fn can_voyage(&self, lo: f32, hi: f32) -> bool {
        self.feat_scenes && self.feat_pair && self.floor.is_none() && self.voyage.is_none() && self.burner("right").is_some() && self.burner("left").is_some() && self.voyage_size(lo, hi).is_some()
    }

    pub(super) fn start_voyage(&mut self, lo: f32, hi: f32) {
        let Some((size, flight)) = self.voyage_size(lo, hi) else { return };
        let k = self.size_ratio.max(0.1);
        // From the side where it sits to the other one, with the wind.
        let dir = if self.x < (lo + hi) / 2.0 { 1.0 } else { -1.0 };
        let half = BASKET.0 / 2.0 * k;
        let (a, b) = (lo - 40.0 + half + 30.0 * k, hi + 40.0 - half - 30.0 * k);
        let (at, to) = if dir > 0.0 { (a.max(self.x.min(b)).min(lo + (hi - lo) * 0.36).max(a), b) } else { (b.min(self.x.max(a)).max(hi - (hi - lo) * 0.36).min(b), a) };
        let start = if dir > 0.0 { lo - 60.0 - half * 1.2 } else { hi + 60.0 + half * 1.2 };
        self.voyage = Some(Box::new(Voyage {
            phase: Phase::Coming,
            ms: 0,
            from: (start, flight * 0.75 * k),
            to: at,
            dir,
            high: flight * k,
            seats: Vec::new(),
            k,
            bump: 0.0,
            bump_v: 0.0,
            cruise: to,
            heat_in: 0,
            b: Balloon { x: start, h: flight * 0.75 * k, lean: 0.0, size, full: 0.55, glow: 0.0, k },
        }));
    }

    /// Sits in something that carries it and shows this clip. The show moves it.
    fn aboard(&mut self, clip: &str, x: f32, lift: f32) {
        (self.x, self.lift, self.lift_v) = (x, lift, 0.0);
        if !matches!(self.state, State::Aboard) {
            self.queue.clear();
            self.state = State::Aboard;
        }
        if self.clip != clip {
            self.set_clip(clip);
        }
    }
}

pub(super) fn direct(cats: &mut [Cat], dt: u32, lo: f32, hi: f32) {
    cats.iter_mut().for_each(|c| c.behind &= c.is_airborne());
    for i in 0..cats.len() {
        let Some(mut v) = cats[i].voyage.take() else { continue };
        if !cats[i].active {
            v.seats.iter().for_each(|s| thrown_out(cats, &s.name));
            cats[i].sky.balloon = None;
            continue;
        }
        let goes_on = tick(cats, i, &mut v, dt, lo, hi);
        cats[i].sky.balloon = goes_on.then(|| v.b.clone());
        cats[i].voyage = goes_on.then_some(v);
    }
}

fn thrown_out(cats: &mut [Cat], name: &str) {
    let Some(c) = cats.iter_mut().find(|c| c.name == name && c.active) else { return };
    if c.perch.as_deref() == Some("balloon") {
        c.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        c.leave_perch();
    } else if c.queue.iter().any(|s| matches!(s, Step::Leap { perch: Some(p), .. } if p == "balloon")) {
        // Still on its way to a basket that does not wait for it.
        c.inside = None;
        c.stop_and_wait();
    }
}

fn tick(cats: &mut [Cat], i: usize, v: &mut Voyage, dt: u32, lo: f32, hi: f32) -> bool {
    let (ms, sec, k) = (dt as i64, dt as f32 / 1000.0, v.k);
    let first = v.ms == 0 && v.phase == Phase::Coming;
    v.ms += ms;
    let now = cats[i].now_ms;
    if first {
        for c in cats.iter_mut().filter(|c| c.active && !c.flee && !c.force_sleep && !c.is_carried() && !c.is_airborne()) {
            c.stop_and_wait();
            c.heard();
        }
        v.seats = seats(cats, i, v);
    }
    let t = v.ms as f32;
    let enter = |v: &mut Voyage, p: Phase| (v.phase, v.ms, v.from) = (p, 0, (v.b.x, v.b.h));
    let wind = (now as f32 / 1700.0).sin();
    let mut lean = 0.03 * wind;
    match v.phase {
        Phase::Coming => {
            let p = t / COME_MS;
            v.b.x = v.from.0 + (v.to - v.from.0) * (1.0 - (1.0 - p.min(1.0)).powi(2));
            v.b.h = v.from.1 * (1.0 - ease(p)) + 5.0 * k * wind * (1.0 - p).max(0.0);
            lean += -0.10 * v.dir * (1.0 - p).max(0.0);
            v.b.h = v.b.h.max(0.0);
            if p >= 1.0 {
                (v.b.x, v.b.h, v.bump_v) = (v.to, 0.0, 46.0 * k);
                enter(v, Phase::Boarding);
            }
        }
        Phase::Boarding => {
            board(cats, v, lo, hi);
            let waiting = v.seats.iter().any(|s| !s.aboard);
            if !waiting && t > 1500.0 || v.ms > BOARD_MS {
                let empty = !v.seats.iter().any(|s| s.aboard && s.name == cats[i].name);
                v.seats.iter().filter(|s| !s.aboard).for_each(|s| thrown_out(cats, &s.name));
                v.seats.retain(|s| s.aboard);
                v.heat_in = 0;
                enter(v, if empty { Phase::Leaving } else { Phase::Rising });
            }
        }
        Phase::Rising => {
            // Two long breaths of fire, then the ground lets go.
            v.b.full = (0.55 + t / 9_000.0).min(1.0);
            let p = ((t - 3_800.0) / 9_500.0).clamp(0.0, 1.0);
            v.b.h = v.high * ease(p);
            v.b.x = v.from.0 + v.dir * 26.0 * k * p * p;
            if p >= 1.0 {
                enter(v, Phase::Cruise);
            }
        }
        Phase::Cruise => {
            let far = (v.cruise - v.from.0).abs();
            let all = (far / (34.0 * k) * 1000.0).clamp(CRUISE_MS.0, CRUISE_MS.1);
            let p = t / all;
            v.b.x = v.from.0 + (v.cruise - v.from.0) * ease(p);
            let speed = 6.0 * p * (1.0 - p);
            v.b.h = v.high * (1.0 - 0.10 * (t / 5200.0).sin().powi(2)) + 3.0 * k * (t / 1500.0).sin();
            // The basket lags behind the wind, and swings when the wind changes.
            lean += v.dir * 0.05 * speed;
            if p >= 1.0 {
                enter(v, Phase::Landing);
            }
        }
        Phase::Landing => {
            let p = t / 8_500.0;
            v.b.h = v.from.1 * (1.0 - ease(p));
            v.b.full = 1.0 - 0.4 * p.min(1.0);
            if p >= 1.0 {
                (v.b.h, v.bump_v) = (0.0, 78.0 * k);
                for s in &v.seats {
                    if let Some(c) = cats.iter_mut().find(|c| c.name == s.name) {
                        c.sign(if s.name.len() % 2 == 0 { Kind::Exclaim } else { Kind::Dizzy });
                    }
                }
                cats[i].dust(6, 0.0);
                enter(v, Phase::Leaving);
            }
        }
        Phase::Leaving => {
            leave(cats, v, lo, hi);
            if v.ms > 1200 && v.seats.iter().all(|s| s.out && !cats.iter().any(|c| c.name == s.name && c.perch.as_deref() == Some("balloon"))) || v.ms > LEAVE_MS {
                v.seats.iter().for_each(|s| thrown_out(cats, &s.name));
                v.seats.clear();
                enter(v, Phase::Away);
            }
        }
        Phase::Away => {
            // Light as it is now, the wind takes it: up and over the edge it came from the other side of.
            let p = t / 1000.0;
            v.b.h = v.from.1 + 7.0 * k * p * p.min(6.0);
            v.b.x += v.dir * 9.0 * k * p.min(9.0) * sec;
            lean += 0.05 * v.dir * (p / 5.0).min(1.0);
            for c in cats.iter_mut().filter(|c| c.active && v.ms < 7000) {
                c.stay_seated(c.x);
            }
            let out = BASKET.0 * 0.6 * k;
            if v.b.x < lo - 70.0 - out || v.b.x > hi + 70.0 + out || v.b.h > cats[i].ceiling + 30.0 {
                return false;
            }
        }
    }
    // A bump: the basket hops and settles.
    v.bump_v -= 620.0 * k * sec;
    v.bump = (v.bump + v.bump_v * sec).max(0.0);
    if v.bump <= 0.0 && v.bump_v < 0.0 {
        v.bump_v = if v.bump_v < -40.0 * k { -v.bump_v * 0.42 } else { 0.0 };
    }
    let resting = v.phase == Phase::Boarding || v.phase == Phase::Leaving;
    if resting {
        v.b.h = v.bump;
    }
    v.b.lean += (lean - v.b.lean) * (1.6 * sec).min(1.0);
    burn(cats, i, v, ms);
    carry(cats, v, i);
    escort(cats, v, lo, hi);
    if matches!(v.phase, Phase::Coming | Phase::Boarding) {
        for c in cats.iter_mut().filter(|c| c.active && !c.flee && !c.force_sleep) {
            c.stay_seated(c.x);
        }
    }
    true
}

/// Who rides, and where: the burner in the middle, the widest beside it, the others at the ends.
fn seats(cats: &[Cat], i: usize, v: &Voyage) -> Vec<Seat> {
    let host = &cats[i];
    let rides = |c: &&Cat| {
        let bird = c.max_alt >= 60.0 && c.can_fly_side("right");
        c.active && !c.flee && !c.force_sleep && c.floor.is_none() && c.name != host.name && scenes::same_size(c.size_ratio, host.size_ratio) && (!bird || c.pack.has("rim") || c.pack.has("rim_right"))
    };
    let face = if v.dir > 0.0 { "right" } else { "left" };
    let rim = |c: &Cat| [format!("rim_{face}"), "rim".to_string()].into_iter().find(|n| c.pack.has(n));
    let wide = |c: &Cat| rim(c).and_then(|n| c.pack.get(&n)).map_or(c.sit_w() as f32 * 0.6, |k| k.frame_w as f32 - 6.0);
    let mut who: Vec<&Cat> = cats.iter().filter(rides).collect();
    who.sort_by(|a, b| wide(b).total_cmp(&wide(a)));
    let half = BASKET.0 / 2.0 - 12.0;
    // The biggest looks out in front, the burner sits behind it, the small ones at the other end.
    let mut out = vec![Seat { name: host.name.clone(), dx: -20.0 * v.dir, rim: None, told: 0, aboard: false, out: false }];
    let (mut ahead, mut behind) = (half, -half);
    for (n, c) in who.into_iter().take(4).enumerate() {
        let w = wide(c).min(half);
        let dx = if n == 0 { ahead -= w; ahead + w / 2.0 } else { behind += w; behind - w / 2.0 };
        out.push(Seat { name: c.name.clone(), dx: dx * v.dir, rim: rim(c), told: 0, aboard: false, out: false });
    }
    out
}

fn board(cats: &mut [Cat], v: &mut Voyage, lo: f32, hi: f32) {
    let (k, x) = (v.k, v.b.x);
    // One after the other, or they would leap on each other.
    let mut calls = v.ms > 900 && !v.seats.iter().any(|s| s.told > 0 && v.ms - s.told < 1500);
    for s in v.seats.iter_mut().rev() {
        let Some(c) = cats.iter_mut().find(|c| c.active && c.name == s.name) else { continue };
        if s.aboard {
            continue;
        }
        if c.perch.as_deref() == Some("balloon") && !matches!(c.state, State::Leap(_)) && c.queue.is_empty() {
            s.aboard = true;
            c.sign(if s.dx > 0.0 { Kind::Heart } else { Kind::Note });
            continue;
        }
        let ready = c.free_guest() && c.floor.is_none();
        if calls && ready && (s.told == 0 || v.ms - s.told > 9_000) {
            calls = false;
            s.told = v.ms;
            let half = (BASKET.0 / 2.0 + 30.0) * k;
            // From the side it is on, if there is room beside the basket.
            let d = if c.x < x { -1.0 } else { 1.0 };
            let from = [x + d * half, x - d * half].into_iter().find(|p| (lo..=hi).contains(p)).unwrap_or((x + d * half).clamp(lo, hi));
            c.climb_aboard(from, x + s.dx * k, SEAT * k);
        } else if ready {
            c.stay_seated(c.x);
        }
    }
}

impl Cat {
    fn climb_aboard(&mut self, from: f32, seat: f32, up: f32) {
        let f = if seat >= from { Facing::Right } else { Facing::Left };
        let way = if (from - self.x).abs() < 4.0 { f } else if from >= self.x { Facing::Right } else { Facing::Left };
        let play = |c: &str, f: Facing, reverse: bool| Step::Play { clip: format!("{c}_{}", side(f)), reverse, hold: false };
        let mut steps = vec![play("stand", way, false)];
        if (from - self.x).abs() >= 4.0 {
            steps.push(Step::WalkTo { target: from, run: (from - self.x).abs() > 110.0 && self.pack.has(&format!("run_{}", side(way))) && self.pack.has(&format!("pounce_{}", side(f))) });
        }
        if way != f {
            steps.extend([play("stand", way, true), play("turn", way, true), Step::Face(f), play("turn", f, false), play("stand", f, false)]);
        }
        steps.extend(self.leap_steps(f, seat, up, Some("balloon".into())));
        steps.extend([play("stand", f, true), play("turn", f, true)]);
        self.settle(Some(way), steps);
        self.get_going();
    }
}

/// Everybody in the basket goes where it goes.
fn carry(cats: &mut [Cat], v: &Voyage, host: usize) {
    let k = v.k;
    let flies = !matches!(v.phase, Phase::Boarding | Phase::Leaving | Phase::Coming);
    let me = cats[host].name.clone();
    for s in v.seats.iter().filter(|s| s.aboard && !s.out) {
        let Some(c) = cats.iter_mut().find(|c| c.name == s.name && c.perch.as_deref() == Some("balloon")) else { continue };
        let (x, h) = (v.b.x + s.dx * k, v.b.h);
        c.facing = if v.dir > 0.0 { Facing::Right } else { Facing::Left };
        if s.name == me {
            let clip = c.burner(side(c.facing)).unwrap_or_default();
            let sits = c.sitting_clip("sit_breath").unwrap_or("sit_breath".into());
            let burns = v.heat_in < 0;
            c.inside = Some("balloon".into());
            // In the air it stands up on something behind the others and looks out over them.
            let up = if flies { (v.b.h / (90.0 * k)).clamp(0.0, 1.0) * LOOKOUT } else { 0.0 };
            c.aboard(if burns { &clip } else { &sits }, x, h + (SEAT + up) * k);
        } else if let Some(rim) = s.rim.as_ref().filter(|_| flies) {
            // Its paws hang over the rim, so it is in front of the basket.
            c.inside = None;
            c.aboard(rim, x, h + RIM * k);
        } else {
            c.inside = Some("balloon".into());
            c.aboard("sit_breath", x, h + SEAT * k);
        }
    }
}

/// The burner breathes fire upwards from time to time. `heat_in` counts down to it, below zero it burns.
fn burn(cats: &mut [Cat], i: usize, v: &mut Voyage, ms: i64) {
    let c = &mut cats[i];
    let works = matches!(v.phase, Phase::Rising | Phase::Cruise) && c.perch.as_deref() == Some("balloon");
    let clip = c.burner(side(c.facing)).unwrap_or_default();
    let long = c.pack.get(&clip).map_or(0, |k| k.total_ms() as i64);
    let before = v.heat_in;
    v.heat_in -= ms;
    if !works {
        v.heat_in = v.heat_in.max(1);
        v.b.glow *= 0.8;
        return;
    }
    if before >= 0 && v.heat_in < 0 && c.clip == clip {
        c.player.seek(0);
    }
    if v.heat_in < -long {
        v.heat_in = if v.phase == Phase::Rising { 500 } else { 5_200 + (c.fx_rng.next_f32() * 3_600.0) as i64 };
    }
    let flame = (c.clip == clip).then(|| c.scene_of(&clip).and_then(|s| s.flame.get(c.player.frame() as usize).copied().flatten())).flatten();
    if let Some([ahead, up]) = flame {
        for n in 0..3 {
            let (a, b) = ((c.fx_rng.next_f32() - 0.5) * 26.0 - 62.0, 120.0 + 70.0 * c.fx_rng.next_f32());
            c.emit(Kind::Flame, ahead + n as f32 - 1.0, up + 3.0, (a, b));
        }
    }
    v.b.glow += (if flame.is_some() { 1.0 } else { 0.0 } - v.b.glow) * 0.25;
}

/// A bird that needs no basket flies to and fro beside it.
fn escort(cats: &mut [Cat], v: &Voyage, lo: f32, hi: f32) {
    if !matches!(v.phase, Phase::Rising | Phase::Cruise) {
        return;
    }
    for c in cats.iter_mut().filter(|c| c.active && !c.summoned && !c.called && !c.force_sleep && !c.flee && !v.seats.iter().any(|s| s.name == c.name) && c.max_alt >= 60.0 && c.can_fly_side("left") && c.can_fly_side("right")) {
        let k = c.size_ratio.max(0.1);
        // It passes behind basket and envelope, never in front of the passengers.
        c.behind = c.is_airborne();
        let level = ((v.b.h + 40.0 * v.k) / k).clamp(50.0, c.max_alt);
        let around = |n: i32| (v.b.x + v.dir * 60.0 * v.k + if n % 2 == 0 { 1.0 } else { -1.0 } * 250.0 * v.k).clamp(lo, hi);
        if c.free_guest() && c.floor.is_none() && v.b.h > 70.0 * v.k {
            let to = if (around(0) - c.x).abs() > 60.0 { around(0) } else { around(1) };
            let f = if to >= c.x { Facing::Right } else { Facing::Left };
            let steps = vec![Step::Takeoff { to_alt: 0.0 }, Step::Cruise { target: to, alt: level, land: false }];
            c.settle(Some(f), steps);
            c.get_going();
            c.sign(Kind::Note);
        } else if c.alt > 40.0 && matches!(c.state, State::Fly { .. }) && c.queue.iter().filter(|s| matches!(s, Step::Cruise { .. })).count() == 0 {
            c.queue.retain(|s| !matches!(s, Step::Land | Step::FlyDown));
            // It was about to come down: not now. Lower than this it lands first.
            if let State::Fly { goal, land, .. } = &mut c.state {
                (*goal, *land) = (level, false);
            }
            let n = (c.now_ms / 1000) as i32;
            let next = if (c.x - around(0)).abs() < (c.x - around(1)).abs() { 1 } else { 0 };
            let up = if n % 3 == 0 { 0.75 } else { 1.0 };
            c.queue.push_back(Step::Cruise { target: around(next), alt: level * up, land: false });
            c.queue.push_back(Step::FlyDown);
        }
    }
}

fn leave(cats: &mut [Cat], v: &mut Voyage, lo: f32, hi: f32) {
    let k = v.k;
    if v.ms < 1300 {
        return;
    }
    let turn = ((v.ms - 1300) / 1100) as usize;
    let half = (BASKET.0 / 2.0 + 34.0) * k;
    let all = v.seats.len();
    for (n, s) in v.seats.iter_mut().enumerate() {
        // Whoever stands at the end goes first, the burner last.
        if s.out || turn < all - 1 - n {
            continue;
        }
        let Some(c) = cats.iter_mut().find(|c| c.name == s.name && c.perch.as_deref() == Some("balloon")) else {
            s.out = true;
            continue;
        };
        s.out = true;
        let d = if s.dx >= 0.0 { 1.0 } else { -1.0 };
        let spread = 24.0 * (n as f32) * k;
        let to = [v.b.x + d * (half + spread), v.b.x - d * (half + spread)].into_iter().find(|p| (lo..=hi).contains(p)).unwrap_or(v.b.x.clamp(lo, hi));
        let f = if to >= c.x { Facing::Right } else { Facing::Left };
        c.inside = Some("balloon".into());
        c.lift = SEAT * k;
        c.set_clip("sit_breath");
        c.facing = f;
        c.pose = Pose::Side;
        let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{}", side(f)), reverse, hold: false };
        let mut steps = vec![play("turn", false), play("stand", false)];
        steps.extend(c.leap_steps(f, to, 0.0, None));
        steps.push(play("stand", true));
        c.queue = steps.into();
        c.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        c.sign(Kind::Heart);
    }
}
