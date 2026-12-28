//! Big scenes that need more than a drawing: things fall from the sky, and everybody has a part. The pet that began it keeps
//! the scene (`Cat::show`), its pictures are in `Cat::sky`. Each scene is a list of things and of errands: who goes where and
//! does what with which thing. Nobody is pulled out of what it does: an errand begins when the pet has time.
use super::*;
use crate::fx::Kind;
use crate::props::{Pic, Prop};

/// A parcel sinks this fast (px/s) and swings this far.
const SINK: f32 = 62.0;
const SWING: f32 = 9.0;
const FALL: f32 = 900.0;
/// The parcel stands closed for so long, then it opens, then it is pressed flat and fades.
const CLOSED_MS: i64 = 900;
const OPEN_MS: i64 = 2600;
const FADE_MS: i64 = 1400;
/// What nobody wants is taken by anybody after so long, and is gone in the end.
const FREE_MS: i64 = 9_000;
const LAST_MS: i64 = 75_000;
/// How often somebody else is quicker.
const THIEF: f32 = 0.22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gift {
    Fish,
    Mouse,
    Bone,
    Stick,
    Corn,
    Chili,
}

impl Gift {
    const ALL: [Gift; 6] = [Gift::Fish, Gift::Mouse, Gift::Bone, Gift::Stick, Gift::Corn, Gift::Chili];

    fn word(self) -> &'static str {
        match self {
            Gift::Fish => "fish",
            Gift::Mouse => "mouse",
            Gift::Bone => "bone",
            Gift::Stick => "stick",
            Gift::Corn => "corn",
            Gift::Chili => "chili",
        }
    }

    fn pic(self) -> Pic {
        match self {
            Gift::Fish => Pic::Fish,
            Gift::Mouse => Pic::Mouse,
            Gift::Bone => Pic::Bone,
            Gift::Stick => Pic::Stick,
            Gift::Corn => Pic::Corn,
            Gift::Chili => Pic::Chili,
        }
    }

    fn eaten(self) -> bool {
        matches!(self, Gift::Fish | Gift::Corn | Gift::Chili)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum What {
    /// Hangs on its parachute, or has landed (`since`: ms).
    Parcel { gift: Gift, since: Option<i64> },
    Canopy { ms: i64 },
    /// `vx`, `vh`: it was hit or hops out of the parcel. `runs`: the wind-up mouse drives off.
    Gift { gift: Gift, vx: f32, vh: f32, ms: i64, runs: bool, taken: Option<String> },
    /// Falls on somebody's head.
    HeadBox { on: String, vh: f32 },
    /// The big box to climb into. `on_floor`: ms since it landed, `used`: since somebody climbed out of it.
    Carton { on_floor: Option<i64>, who: Option<String>, used: Option<i64> },
    /// Has fallen off the head.
    Loose { vx: f32, vh: f32, ms: i64 },
}

#[derive(Clone, Debug, PartialEq)]
struct Thing {
    what: What,
    x: f32,
    h: f32,
    n: u32,
}

/// Somebody is busy with a gift: `at` it, or still on the way.
#[derive(Clone, Debug, PartialEq)]
struct Errand {
    pet: String,
    thing: u32,
    at: bool,
    ms: i64,
    turns: u32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Parcels {
    ms: i64,
    things: Vec<Thing>,
    errands: Vec<Errand>,
    next: u32,
    /// The box for a head is still to come.
    headbox: bool,
    carton: bool,
    pub over: bool,
}

impl Parcels {
    pub(super) fn shift_x(&mut self, d: f32) {
        self.things.iter_mut().for_each(|t| t.x += d);
    }
}

impl Cat {
    fn likes(&self, g: Gift) -> bool {
        self.pack.card.likes.iter().any(|l| l == g.word())
    }

    /// Has time for an errand.
    fn at_leisure(&self) -> bool {
        self.active && self.free_guest() && self.floor.is_none() && self.pack.has("eat_right") && self.pack.has("eat_left")
    }

    /// Goes to a thing on the floor and puts its mouth to it.
    fn go_and_eat(&mut self, x: f32, lo: f32, hi: f32) -> bool {
        let k = self.size_ratio.max(0.1);
        let bite = self.pack.get("eat_right").and_then(|c| c.bite).map_or(40.0, |b| b[0]) * k;
        let d = if x >= self.x { 1.0 } else { -1.0 };
        let Some(d) = [d, -d].into_iter().find(|d| (lo..=hi).contains(&(x - d * bite))) else { return false };
        let (at, f) = (x - d * bite, if d > 0.0 { Facing::Right } else { Facing::Left });
        let way = if at >= self.x { Facing::Right } else { Facing::Left };
        let play = |c: &str, f: Facing, reverse: bool| Step::Play { clip: format!("{c}_{}", side(f)), reverse, hold: false };
        let mut steps = Vec::new();
        let first = if (at - self.x).abs() < 4.0 { f } else { way };
        steps.push(play("stand", first, false));
        if first == way && (at - self.x).abs() >= 4.0 {
            let run = (at - self.x).abs() > 110.0 && self.pack.has(&format!("run_{}", side(way)));
            steps.push(Step::WalkTo { target: at, run });
        }
        if first != f {
            // Past it and round: it sits down, turns, and gets up again.
            steps.extend([play("stand", first, true), play("turn", first, true), Step::Face(f), play("turn", f, false), play("stand", f, false)]);
        }
        steps.extend([play("eat", f, false), play("eat", f, false), play("stand", f, true)]);
        self.settle(Some(first), steps);
        self.get_going();
        true
    }
}

impl Parcels {
    pub(super) fn drop(&mut self, x: f32, h: f32, gift: Gift) {
        self.next += 1;
        self.things.push(Thing { what: What::Parcel { gift, since: None }, x, h, n: self.next });
    }

    fn add(&mut self, what: What, x: f32, h: f32) {
        self.next += 1;
        self.things.push(Thing { what, x, h, n: self.next });
    }
}

/// What is in the parcels: something for everybody who is there, the rest by chance, in any order.
pub(super) fn choose_gifts(cats: &[Cat], rng: &mut Rng, n: usize) -> Vec<Gift> {
    let wanted: Vec<Gift> = Gift::ALL.into_iter().filter(|g| cats.iter().any(|c| c.active && c.likes(*g))).collect();
    let all = if wanted.is_empty() { Gift::ALL.to_vec() } else { wanted };
    let mut pool = all.clone();
    (0..n)
        .map(|_| {
            if pool.is_empty() {
                pool = all.clone();
            }
            pool.remove(rng.range_u32(0, pool.len() as u32 - 1) as usize)
        })
        .collect()
}

pub(super) fn direct(cats: &mut [Cat], dt: u32, lo: f32, hi: f32) {
    for i in 0..cats.len() {
        let Some(mut p) = cats[i].parcels.take() else { continue };
        if cats[i].active {
            parcels(cats, i, &mut p, dt, lo, hi);
            if !p.over {
                cats[i].parcels = Some(p);
            }
        } else {
            cats[i].sky.props.clear();
        }
    }
}

fn parcels(cats: &mut [Cat], i: usize, p: &mut Parcels, dt: u32, lo: f32, hi: f32) {
    let (ms, sec) = (dt as i64, dt as f32 / 1000.0);
    p.ms += ms;
    if p.ms == ms {
        (p.headbox, p.carton) = (true, true);
        // Everybody leaves what it does and watches the sky.
        for c in cats.iter_mut().filter(|c| c.active && !c.flee && !c.force_sleep && !c.is_carried() && !c.is_airborne() && !c.on_stage()) {
            c.stop_and_wait();
            c.heard();
        }
    }
    let open = !cats[i].sky.jets.is_empty() || p.things.iter().any(|t| matches!(t.what, What::Parcel { .. } | What::Gift { runs: false, .. } | What::HeadBox { .. }));
    if open && p.ms < 50_000 {
        for c in cats.iter_mut().filter(|c| c.active && !c.flee && !c.force_sleep) {
            c.stay_seated(c.x);
        }
    }
    // ---- the things
    let mut new: Vec<(What, f32, f32)> = Vec::new();
    for t in &mut p.things {
        match &mut t.what {
            What::Parcel { since: None, .. } => {
                t.h -= SINK * sec;
                t.x += ((p.ms as f32 / 520.0) + t.n as f32).cos() * SWING * sec * 1.9;
                if t.h <= 0.0 {
                    t.h = 0.0;
                    if let What::Parcel { since, .. } = &mut t.what {
                        *since = Some(0);
                    }
                    new.push((What::Canopy { ms: 0 }, t.x + 14.0, 20.0));
                }
            }
            What::Parcel { gift, since: Some(s) } => {
                *s += ms;
                if *s >= CLOSED_MS && *s - ms < CLOSED_MS {
                    new.push((What::Gift { gift: *gift, vx: if t.n % 2 == 0 { 46.0 } else { -46.0 }, vh: 250.0, ms: 0, runs: false, taken: None }, t.x, 18.0));
                }
            }
            What::Canopy { ms: m } => {
                *m += ms;
                t.h = (t.h - 40.0 * sec).max(0.0);
            }
            What::Gift { vx, vh, ms: m, runs, .. } => {
                *m += ms;
                if t.h > 0.0 || *vh > 0.0 {
                    *vh -= FALL * sec;
                    t.h += *vh * sec;
                    if t.h <= 0.0 {
                        t.h = 0.0;
                        *vh = if *vh < -120.0 { -*vh * 0.35 } else { 0.0 };
                    }
                } else if !*runs {
                    *vx -= *vx * (4.0 * sec).min(1.0);
                    if vx.abs() < 6.0 {
                        *vx = 0.0;
                    }
                }
                t.x += *vx * sec;
                if !*runs {
                    t.x = t.x.clamp(lo - 20.0, hi + 20.0);
                }
            }
            What::HeadBox { vh, .. } => {
                *vh -= FALL * 0.45 * sec;
                t.h += *vh * sec;
            }
            What::Carton { on_floor, used, .. } => {
                if let Some(u) = used {
                    *u += ms;
                }
                match on_floor {
                    Some(f) => *f += ms,
                    None => {
                        t.h -= SINK * 1.15 * sec;
                        if t.h <= 0.0 {
                            (t.h, *on_floor) = (0.0, Some(0));
                            new.push((What::Canopy { ms: 0 }, t.x + 30.0, 40.0));
                        }
                    }
                }
            }
            What::Loose { vx, vh, ms: m } => {
                *m += ms;
                if t.h > 0.0 || *vh > 0.0 {
                    *vh -= FALL * sec;
                    t.h = (t.h + *vh * sec).max(0.0);
                    t.x += *vx * sec;
                    if t.h <= 0.0 {
                        *vh = if *vh < -160.0 { -*vh * 0.3 } else { 0.0 };
                    }
                }
            }
        }
    }
    for (what, x, h) in new {
        p.add(what, x, h);
    }
    p.things.retain(|t| match &t.what {
        What::Parcel { since: Some(s), .. } => *s < CLOSED_MS + OPEN_MS + FADE_MS,
        What::Canopy { ms } => *ms < 900 + FADE_MS,
        What::Gift { ms, runs, .. } => *ms < LAST_MS && !(*runs && (t.x < lo - 110.0 || t.x > hi + 110.0)),
        What::Carton { used, .. } => used.is_none_or(|u| u < 2200 + FADE_MS),
        What::Loose { ms, .. } => *ms < 5200 + FADE_MS,
        _ => true,
    });

    head_box(cats, i, p, lo, hi);
    carton(cats, i, p, lo, hi);
    errands(cats, p, ms, lo, hi);

    // Jets first, then parcels, then the errands: it is over when nothing is left to do.
    let busy = !cats[i].sky.jets.is_empty() || !p.things.is_empty() || !p.errands.is_empty();
    p.over = p.ms > 3000 && !busy || p.ms > 180_000;
    cats[i].sky.props = if p.over { Vec::new() } else { p.things.iter().flat_map(|t| pictures(t, p.ms)).collect() };
}

fn fading(ms: i64, from: i64) -> u32 {
    (100 - ((ms - from).max(0) * 100 / FADE_MS).min(100)) as u32
}

fn pictures(t: &Thing, now: i64) -> Vec<Prop> {
    let one = |pic: Pic, x: f32, h: f32, shown: u32, front: bool| Prop { pic, x, h, flip: false, shown, front };
    match &t.what {
        What::Parcel { since: None, .. } => vec![one(Pic::Canopy, t.x, t.h + 21.0, 100, true), one(Pic::Parcel, t.x, t.h, 100, true)],
        What::Parcel { since: Some(s), .. } => {
            let flat = CLOSED_MS + OPEN_MS;
            let pic = if *s < CLOSED_MS { Pic::Parcel } else if *s < flat - 300 { Pic::ParcelOpen } else { Pic::ParcelFlat };
            // It trembles before it opens.
            let shake = if (CLOSED_MS - 420..CLOSED_MS).contains(s) { if s / 60 % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
            vec![one(pic, t.x + shake, 0.0, fading(*s, flat), false)]
        }
        What::Canopy { ms } => vec![one(if *ms < 320 { Pic::CanopySinks } else { Pic::CanopyLies }, t.x, t.h, fading(*ms, 900), false)],
        What::Gift { gift, ms, runs, vx, taken, .. } => {
            let hop = if *runs && now / 90 % 2 == 0 { 1.0 } else { 0.0 };
            let mut p = one(gift.pic(), t.x, t.h + hop, fading(*ms, LAST_MS - FADE_MS), taken.is_some() || *runs);
            p.flip = *runs && *vx > 0.0;
            vec![p]
        }
        What::Carton { on_floor: None, .. } => vec![one(Pic::Canopy, t.x, t.h + 44.0, 100, true), one(Pic::Carton, t.x, t.h, 100, true)],
        // While somebody slides in it the drawing of that pet shows the box.
        What::Carton { .. } if t.h < 0.0 => Vec::new(),
        What::Carton { used, .. } => match used {
            Some(u) if *u > 700 => vec![one(Pic::CartonFlat, t.x, 0.0, fading(*u, 2200), false)],
            _ => vec![one(Pic::Carton, t.x, 0.0, 100, false), one(Pic::CartonFront, t.x, 0.0, 100, true)],
        },
        What::HeadBox { .. } => vec![one(Pic::HeadBox, t.x, t.h, 100, true)],
        What::Loose { ms, .. } => {
            let pic = if *ms < 900 { Pic::HeadBox } else if *ms < 1500 { Pic::HeadBoxBent } else { Pic::HeadBoxFlat };
            vec![one(pic, t.x, t.h, fading(*ms, 5200), false)]
        }
    }
}

/// One box has no parachute, and somebody stands under it: "donk". It walks about blind, runs into the next one and shakes it off.
fn head_box(cats: &mut [Cat], i: usize, p: &mut Parcels, lo: f32, hi: f32) {
    if p.headbox && p.ms > 6000 {
        let ready = cats.iter().position(|c| c.active && c.free_guest() && c.floor.is_none() && c.pack.has("boxhead_right"));
        if let Some(j) = ready {
            p.headbox = false;
            let c = &mut cats[j];
            // It has to have room to walk.
            c.facing = c.resting_side().unwrap_or(c.facing);
            c.stop_and_wait();
            let x = c.x + 26.0 * c.size_ratio * if c.facing == Facing::Left { -1.0 } else { 1.0 };
            let name = c.name.clone();
            let top = cats[i].sky.high();
            p.add(What::HeadBox { on: name, vh: 0.0 }, x, top);
        } else if p.ms > 40_000 {
            p.headbox = false;
        }
    }
    let mut landed = None;
    for t in &mut p.things {
        let What::HeadBox { on, .. } = &t.what else { continue };
        let Some(c) = cats.iter_mut().find(|c| c.name == *on && c.active) else {
            t.what = What::Loose { vx: 0.0, vh: 0.0, ms: 0 };
            continue;
        };
        let here = matches!(c.state, State::Sit { .. }) && !c.is_airborne();
        if here {
            c.stay_seated(c.x);
        }
        let k = c.size_ratio.max(0.1);
        if t.h <= 76.0 * k {
            if here && (t.x - c.x).abs() < 60.0 * k {
                landed = Some((t.n, c.name.clone()));
            } else {
                t.what = What::Loose { vx: 0.0, vh: 40.0, ms: 0 };
            }
        }
    }
    if let Some((n, name)) = landed {
        p.things.retain(|t| t.n != n);
        if let Some(c) = cats.iter_mut().find(|c| c.name == name) {
            // It walks to where there is room.
            let room = |f: Facing| if f == Facing::Left { c.x - lo } else { hi - c.x };
            let f = c.resting_side().unwrap_or(c.facing);
            let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{}", side(f)), reverse, hold: false };
            let mut steps = vec![play("boxhead", false)];
            if room(f) > 320.0 * c.size_ratio {
                steps.push(play("boxhead", false));
            }
            steps.push(Step::Unbox);
            steps.push(play("tail", false));
            if c.pack.has("honk_right") {
                steps.push(play("honk", false));
            }
            c.settle(Some(f), steps);
            c.get_going();
            c.sign(Kind::Dizzy);
            c.dust(3, 0.0);
        }
    }
    for c in cats.iter_mut().filter(|c| c.unboxed) {
        c.unboxed = false;
        let d = if c.facing == Facing::Left { -1.0 } else { 1.0 };
        let k = c.size_ratio.max(0.1);
        p.next += 1;
        p.things.push(Thing { what: What::Loose { vx: d * 70.0, vh: 150.0, ms: 0 }, x: c.x + 24.0 * d * k, h: 72.0 * k, n: p.next });
        c.sign(Kind::Anger);
    }
}

/// The big box: a cat leaps into it, slides over the floor and leaps out; after that it is worth nothing any more.
fn carton(cats: &mut [Cat], i: usize, p: &mut Parcels, lo: f32, hi: f32) {
    if p.carton && p.ms > 12_000 {
        let able = |c: &Cat| c.active && c.pack.has("boxslide_right") && c.pack.has("pounce_right");
        let Some(k) = cats.iter().find(|c| able(c)).map(|c| c.size_ratio.max(0.1)) else {
            p.carton = false;
            return;
        };
        // A place with a long free way on one side.
        let x = if hi - lo < 560.0 * k { (lo + hi) / 2.0 } else { lo + (hi - lo) * if p.next % 2 == 0 { 0.3 } else { 0.7 } };
        p.carton = false;
        if hi - lo > 420.0 * k {
            let top = cats[i].sky.high();
            p.add(What::Carton { on_floor: None, who: None, used: None }, x, top);
        }
    }
    let errands: Vec<String> = p.errands.iter().map(|e| e.pet.clone()).collect();
    for t in &mut p.things {
        let What::Carton { on_floor: Some(f), who, used } = &mut t.what else { continue };
        if used.is_some() {
            continue;
        }
        match who {
            None if *f > 1200 => {
                let near = |a: &&usize, b: &&usize| (cats[**a].x - t.x).abs().total_cmp(&(cats[**b].x - t.x).abs());
                let free: Vec<usize> = (0..cats.len())
                    .filter(|j| cats[*j].at_leisure() && !errands.contains(&cats[*j].name) && cats[*j].pack.has("boxslide_right") && cats[*j].pack.has("pounce_right"))
                    .collect();
                if let Some(j) = free.iter().min_by(near) {
                    if cats[*j].into_carton(t.x, lo, hi) {
                        *who = Some(cats[*j].name.clone());
                    }
                }
                if *f > 45_000 {
                    *used = Some(0);
                }
            }
            Some(name) => {
                let Some(c) = cats.iter().find(|c| c.active && c.name == *name) else {
                    t.h = 0.0;
                    *used = Some(0);
                    continue;
                };
                let slides = c.clip.starts_with("boxslide");
                t.h = if slides { -1.0 } else { 0.0 };
                if slides {
                    t.x = c.x;
                }
                if c.queue.iter().all(|s| !matches!(s, Step::Leap { .. })) && !matches!(c.state, State::Leap(_)) && c.perch.is_none() {
                    *used = Some(0);
                }
            }
            _ => {}
        }
    }
}

impl Cat {
    /// Beside the box, in with a leap, the slide, and out again on the far side.
    fn into_carton(&mut self, x: f32, lo: f32, hi: f32) -> bool {
        let k = self.size_ratio.max(0.1);
        let d = if hi - x > x - lo { 1.0 } else { -1.0 };
        let f = if d > 0.0 { Facing::Right } else { Facing::Left };
        let s = side(f);
        let from = x - d * 96.0 * k;
        if !(lo..=hi).contains(&from) || !self.pack.has(&format!("boxslide_{s}")) {
            return false;
        }
        let play = |c: &str, f: Facing, reverse: bool| Step::Play { clip: format!("{c}_{}", side(f)), reverse, hold: false };
        let way = if from >= self.x { Facing::Right } else { Facing::Left };
        let mut steps = vec![play("stand", way, false), Step::WalkTo { target: from, run: (from - self.x).abs() > 110.0 }];
        if way != f {
            steps.extend([play("stand", way, true), play("turn", way, true), Step::Face(f), play("turn", f, false), play("stand", f, false)]);
        }
        let seat = crate::objeler::def("kutu").and_then(|d| d.seat).unwrap_or(20) as f32 * k;
        steps.extend(self.leap_steps(f, x, seat, Some("carton".into())));
        steps.push(play("stand", f, true));
        steps.push(play("turn", f, true));
        steps.push(Step::Lift { up: 0.0 });
        steps.push(play("boxslide", f, false));
        steps.push(Step::Lift { up: seat });
        steps.push(Step::Out { ahead: 104.0 * d * k });
        steps.push(play("stand", f, true));
        self.settle(Some(way), steps);
        self.get_going();
        true
    }
}

fn errands(cats: &mut [Cat], p: &mut Parcels, ms: i64, lo: f32, hi: f32) {
    let mut kick: Vec<(u32, f32)> = Vec::new();
    let mut gone: Vec<u32> = Vec::new();
    for e in &mut p.errands {
        e.ms += ms;
        let thing = p.things.iter().find(|t| t.n == e.thing);
        let (Some(c), Some(t)) = (cats.iter_mut().find(|c| c.active && c.name == e.pet), thing) else {
            e.ms = i64::MAX / 2;
            continue;
        };
        let What::Gift { gift, .. } = &t.what else { continue };
        let eats = c.clip.starts_with("eat");
        if eats && !e.at {
            e.at = true;
            e.turns = 0;
        }
        if e.at && eats && c.player.frame() >= 4 && e.turns == 0 {
            e.turns = 1;
            if gift.eaten() {
                let bits = if *gift == Gift::Fish { Kind::Drop } else { Kind::Crumb };
                for v in [-22.0, 4.0, 26.0] {
                    c.emit(bits, c.pack.get("eat_right").and_then(|k| k.bite).map_or(40.0, |b| b[0]), 6.0, (v, 34.0));
                }
            }
        }
        // It is down to the last bite in the second round.
        let last = e.at && !eats;
        if last {
            let d = if c.facing == Facing::Left { -1.0 } else { 1.0 };
            match gift {
                Gift::Mouse => kick.push((e.thing, d)),
                _ => gone.push(e.thing),
            }
            let likes = c.likes(*gift);
            c.sign(if likes { Kind::Heart } else { Kind::Proud });
            if *gift == Gift::Chili {
                if c.can_fire() {
                    c.request_action("fire");
                } else {
                    // Hot!
                    c.sign(Kind::Alarm);
                    c.start_shock(2500);
                }
            }
            e.ms = i64::MAX / 2;
        } else if e.ms > 26_000 {
            e.ms = i64::MAX / 2;
        }
    }
    p.errands.retain(|e| e.ms < i64::MAX / 4);
    p.things.retain(|t| !gone.contains(&t.n));
    let busy: Vec<u32> = p.errands.iter().map(|e| e.thing).collect();
    let mut chase = None;
    for t in &mut p.things {
        let What::Gift { runs, vx, taken, .. } = &mut t.what else { continue };
        if let Some(k) = kick.iter().find(|k| k.0 == t.n) {
            // Wound up again: it drives off, and whoever let it go runs after it.
            (*runs, *vx) = (true, k.1 * 150.0);
            chase = taken.clone().map(|n| (n, k.1));
        }
        if !busy.contains(&t.n) {
            *taken = None;
        }
    }
    if let Some((name, d)) = chase {
        if let Some(c) = cats.iter_mut().find(|c| c.name == name) {
            c.sign(Kind::Exclaim);
            let to = (c.x + d * 330.0 * c.size_ratio).clamp(lo, hi);
            let f = if d > 0.0 { Facing::Right } else { Facing::Left };
            let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{}", side(f)), reverse, hold: false };
            if (to - c.x).abs() > 40.0 && c.pack.has(&format!("run_{}", side(f))) {
                c.settle(Some(f), vec![play("stand", false), Step::WalkTo { target: to, run: true }, play("stand", true)]);
                c.get_going();
            }
        }
    }
    // New errands: the one who likes it goes, sometimes somebody who sits nearer is quicker.
    let open: Vec<(u32, f32, Gift, i64)> = p
        .things
        .iter()
        .filter_map(|t| match &t.what {
            What::Gift { gift, vx, vh, ms, runs: false, taken: None } if t.h <= 0.0 && *vx == 0.0 && *vh <= 0.0 && *ms > 500 => Some((t.n, t.x, *gift, *ms)),
            _ => None,
        })
        .collect();
    for (n, x, gift, age) in open {
        let taken: Vec<String> = p.errands.iter().map(|e| e.pet.clone()).collect();
        let near = |a: &&usize, b: &&usize| (cats[**a].x - x).abs().total_cmp(&(cats[**b].x - x).abs());
        let free: Vec<usize> = (0..cats.len()).filter(|j| cats[*j].at_leisure() && !taken.contains(&cats[*j].name)).collect();
        let owner = free.iter().filter(|j| cats[**j].likes(gift)).min_by(near).copied();
        let anybody = free.iter().filter(|j| gift != Gift::Chili || cats[**j].can_fire() || age > 2 * FREE_MS).min_by(near).copied();
        let thief = n.wrapping_mul(2_654_435_761) % 1000 < (THIEF * 1000.0) as u32;
        let who = if age > FREE_MS || thief && gift.eaten() { anybody.or(owner) } else { owner };
        let Some(j) = who else { continue };
        if !cats[j].go_and_eat(x, lo, hi) {
            continue;
        }
        cats[j].sign(Kind::Exclaim);
        if !cats[j].likes(gift) {
            // Whoever it was meant for sees it go.
            if let Some(o) = cats.iter_mut().find(|c| c.active && c.likes(gift) && c.free_guest()) {
                o.sign(Kind::Anger);
            }
        }
        p.errands.push(Errand { pet: cats[j].name.clone(), thing: n, at: false, ms: 0, turns: 0 });
        if let Some(What::Gift { taken, .. }) = p.things.iter_mut().find(|t| t.n == n).map(|t| &mut t.what) {
            *taken = Some(cats[j].name.clone());
        }
    }
}
