//! What flies and bursts in the slapstick scenes: a toy rocket and its bang, jets, and the things of the big scenes. Positions are
//! game px over the floor. Who fires and who gets hit is decided in `behavior/prank.rs`. Drawn by code, no sheet.
use crate::fx::block;
use crate::props::Prop;

#[derive(Clone, Debug, PartialEq)]
pub struct Rocket {
    pub x: f32,
    pub h: f32,
    pub vx: f32,
    pub vh: f32,
    pub ms: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Jet {
    pub x: f32,
    pub h: f32,
    pub dir: f32,
    /// Where it lets its parcels go.
    pub drops: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bang {
    pub x: f32,
    pub h: f32,
    pub born: u64,
}

/// It comes up through the floor and goes down there again.
#[derive(Clone, Debug, PartialEq)]
pub struct Tube {
    pub x: f32,
    /// 0 under the floor, 1 all of it over the floor.
    pub up: f32,
    pub wanted: bool,
    /// The pet has it in its paws: the clip shows it.
    pub held: bool,
}

const TUBE_MS: f32 = 420.0;

#[derive(Clone, Debug, Default)]
pub struct Sky {
    pub rocket: Option<Rocket>,
    pub jets: Vec<Jet>,
    pub bangs: Vec<Bang>,
    /// Things of a big scene (`props.rs`).
    pub props: Vec<Prop>,
    pub balloon: Option<crate::balloon::Balloon>,
    /// The toy tube that stands beside the pet while it has no use for it.
    pub tube: Option<Tube>,
    /// How high the jets fly.
    pub ceiling: f32,
}

pub const BANG_MS: u64 = 760;
const JET_PX_S: f32 = 330.0;

/// The highest a jet or a rocket gets, with its picture (game px).
pub const TOP: f32 = 270.0;

impl Sky {
    /// Room it needs over the floor (game px).
    pub fn top(&self) -> f32 {
        if let Some(b) = &self.balloon {
            return b.top().max(TOP);
        }
        if self.is_empty() { 0.0 } else if self.jets.is_empty() && self.props.is_empty() { TOP } else { TOP.max(self.ceiling + 30.0) }
    }

    pub fn is_empty(&self) -> bool {
        self.balloon.is_none() && self.tube.is_none() && self.rocket.is_none() && self.jets.is_empty() && self.props.is_empty() && self.bangs.is_empty()
    }

    pub fn bang(&mut self, x: f32, h: f32, now: u64) {
        self.bangs.push(Bang { x, h, born: now });
    }

    pub fn shift_x(&mut self, d: f32) {
        self.rocket.iter_mut().for_each(|r| r.x += d);
        self.jets.iter_mut().for_each(|j| {
            j.x += d;
            j.drops.iter_mut().for_each(|x| *x += d);
        });
        self.props.iter_mut().for_each(|p| p.x += d);
        self.balloon.iter_mut().for_each(|b| b.x += d);
        self.tube.iter_mut().for_each(|t| t.x += d);
        self.bangs.iter_mut().for_each(|b| b.x += d);
    }

    /// Where a thing begins to fall.
    pub fn high(&self) -> f32 {
        self.ceiling.max(200.0) + 40.0
    }

    /// One tick. Returns where a jet has let a parcel go.
    pub fn tick(&mut self, dt: u32, now: u64, lo: f32, hi: f32) -> Vec<(f32, f32)> {
        let s = dt as f32 / 1000.0;
        let mut gone = Vec::new();
        self.bangs.retain(|b| now.saturating_sub(b.born) < BANG_MS);
        for j in &mut self.jets {
            let from = j.x;
            j.x += j.dir * JET_PX_S * s;
            let (a, b) = (from.min(j.x), from.max(j.x));
            for x in j.drops.iter().filter(|x| **x > a && **x <= b) {
                gone.push((*x, j.h - 60.0));
            }
        }
        if let Some(t) = &mut self.tube {
            t.up = if t.held { 1.0 } else { (t.up + if t.wanted { 1.0 } else { -1.0 } * dt as f32 / TUBE_MS).min(1.0) };
        }
        self.tube = self.tube.take().filter(|t| t.up > 0.0);
        self.jets.retain(|j| if j.dir > 0.0 { j.x < hi + 160.0 } else { j.x > lo - 160.0 });
        gone
    }

    /// Changes when the picture changes.
    pub fn key(&self, now: u64, world: f32) -> u64 {
        let p = |v: f32| (v * world).round() as i64 as u64;
        let mut k = 17u64;
        let mut add = |v: u64| k = k.wrapping_mul(1_000_003).wrapping_add(v);
        for (x, h) in self.rocket.iter().map(|r| (r.x, r.h)).chain(self.jets.iter().map(|j| (j.x, j.h))) {
            add(p(x));
            add(p(h));
        }
        if let Some(b) = &self.balloon {
            add(b.key(now, world));
        }
        if let Some(t) = self.tube.as_ref().filter(|t| !t.held) {
            add(p(t.x));
            add((t.up * 80.0) as u64);
        }
        for t in &self.props {
            add(p(t.x));
            add(p(t.h) * 31 + t.pic as u64 * 7 + t.shown as u64 * 1009 + t.flip as u64);
        }
        for b in &self.bangs {
            add(now.saturating_sub(b.born) / 40 + 1);
        }
        k
    }
}

type Rgb = (u8, u8, u8);

/// Pictures look to the right. Letters are colours of `paint`.
const ROCKET: &[&str] = &[
    "kkk...............",
    "krrk..............",
    ".krrkkkkkkkkkk....",
    "..kwwwwwwwwkrrkk..",
    "..kwwwwbbwwkrrrrk.",
    "..kwwwwbbwwkrrrrk.",
    "..kggggggggkrrkk..",
    ".krrkkkkkkkkkk....",
    "krrk..............",
    "kkk...............",
];
const JET: &[&str] = &[
    "..kkkk................................",
    "..kmmmk...............................",
    "..kmmmmk..............................",
    "...kmmmmk..............kkkkkk.........",
    "...krrmmmkkkkkkkkkkkkkkcccccckk.......",
    ".kkkmmmmmmmmmmmmmmmmmmmccccccmmkkk....",
    "yfkmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmkkk.",
    "fykmmmmmmmmmkkkkkkkkkmmmmmmmmmmmmmmmmk",
    ".kkkggggggkgmmmmmmmkkggggggggggggkkkk.",
    "...kkkkkkkgmmmmmmkkkkkkkkkkkkkkkk.....",
    ".........kkkkkkkk.....................",
];

fn paint(c: u8) -> Option<Rgb> {
    Some(match c {
        b'k' => (34, 34, 42),
        b'r' => (214, 62, 54),
        b'w' => (236, 236, 230),
        b'g' => (150, 156, 166),
        b'b' => (96, 176, 226),
        b'd' => (52, 52, 62),
        b'L' => (146, 148, 160),
        b'm' => (122, 138, 126),
        b'c' => (150, 214, 236),
        b'y' => (255, 238, 150),
        b'f' => (255, 150, 52),
        _ => return None,
    })
}

/// One picture around (cx, cy), turned by `angle` (0: as it is, counted upwards).
#[allow(clippy::too_many_arguments)]
fn sprite(out: &mut [u8], w: u32, h: u32, rows: &[&str], (cx, cy): (f32, f32), s: f32, angle: f32, flip: bool) {
    let (rw, rh) = (rows[0].len() as f32, rows.len() as f32);
    // Sixteen directions: pixel art that turns smoothly swims.
    let step = std::f32::consts::TAU / 16.0;
    let (sin, cos) = ((angle / step).round() * step).sin_cos();
    let r = (rw.hypot(rh) / 2.0).ceil() as i32;
    for j in -r..=r {
        for i in -r..=r {
            let (x, y) = (i as f32, j as f32);
            let (mut u, v) = (x * cos - y * sin, x * sin + y * cos);
            if flip {
                u = -u;
            }
            let (u, v) = ((u + rw / 2.0).floor(), (v + rh / 2.0).floor());
            if u < 0.0 || v < 0.0 || u >= rw || v >= rh {
                continue;
            }
            if let Some(c) = paint(rows[v as usize].as_bytes()[u as usize]) {
                block(out, w, h, cx + x * s, cy + y * s, s, c, 255);
            }
        }
    }
}

/// The tube stands behind the pets, so it hides nobody's face.
#[allow(clippy::too_many_arguments)]
pub fn draw_tube(out: &mut [u8], w: u32, h: u32, sky: &Sky, world: f32, s: f32, ground: i32) {
    let s = s.max(1.0);
    if let Some(t) = sky.tube.as_ref().filter(|t| !t.held) {
        static P: std::sync::OnceLock<image::RgbaImage> = std::sync::OnceLock::new();
        let pic = P.get_or_init(|| image::load_from_memory(include_bytes!("../data/efektler/tube.png")).expect("our own picture").to_rgba8());
        let (tw, th) = pic.dimensions();
        let shown = (th as f32 * t.up).round() as u32;
        let foot = (t.x * world, ground as f32);
        let from = ((foot.0 - tw as f32 / 2.0 * s).round() as i32, (foot.1 - (shown as f32 - 1.0) * s).round() as i32);
        crate::scene::blit(out, w, h, from, s, (tw, shown), (0, shown), 100, &|x, y| pic.get_pixel(x, y).0);
    }
}

/// `world`: screen px per game px, `s`: px of the pet that began it.
#[allow(clippy::too_many_arguments)]
pub fn draw(out: &mut [u8], w: u32, h: u32, sky: &Sky, now: u64, world: f32, s: f32, ground: i32) {
    let at = |x: f32, up: f32| (x * world, ground as f32 - up * world);
    let s = s.max(1.0);
    for j in &sky.jets {
        sprite(out, w, h, JET, at(j.x, j.h), s * 1.5, 0.0, j.dir < 0.0);
    }
    if let Some(r) = &sky.rocket {
        sprite(out, w, h, ROCKET, at(r.x, r.h), s, r.vh.atan2(r.vx), false);
    }
    for b in &sky.bangs {
        let t = now.saturating_sub(b.born) / 40 * 40;
        let p = t as f32 / BANG_MS as f32;
        let (cx, cy) = at(b.x, b.h);
        // A ball of fire that opens to a ring of smoke, with a ragged edge.
        let big = 30.0 * (1.0 - (1.0 - p.min(0.45) / 0.45).powi(3)) + 6.0 * p;
        let hole = if p > 0.4 { big * (p - 0.4) * 1.5 } else { 0.0 };
        let n = big.ceil() as i32 + 4;
        for j in -n..=n {
            for i in -n..=n {
                let a = (j as f32).atan2(i as f32);
                let rag = 1.0 + 0.13 * (a * 7.0 + b.x).sin() + 0.07 * (a * 13.0).cos();
                let d = (i as f32).hypot(j as f32) / rag;
                if d > big || d < hole {
                    continue;
                }
                let q = d / big.max(1.0);
                let c = if p < 0.12 {
                    (255, 255, 240)
                } else if p < 0.5 {
                    if q < 0.45 { (255, 244, 180) } else if q < 0.72 { (255, 190, 70) } else if q < 0.9 { (238, 110, 44) } else { (92, 60, 58) }
                } else if q < 0.7 {
                    (112, 108, 114)
                } else {
                    (74, 72, 80)
                };
                let alpha = if p < 0.6 { 255 } else { (255.0 * (1.0 - (p - 0.6) / 0.4)) as u32 };
                block(out, w, h, cx + i as f32 * s, cy + j as f32 * s, s, c, alpha);
            }
        }
    }
}

/// The things of a big scene, those behind the pets or those in front of them.
#[allow(clippy::too_many_arguments)]
pub fn draw_props(out: &mut [u8], w: u32, h: u32, sky: &Sky, front: bool, world: f32, s: f32, ground: i32) {
    use crate::props::{dims, pixel};
    for t in sky.props.iter().filter(|t| t.front == front && t.shown > 0) {
        let (pw, ph) = dims(t.pic);
        let at = ((t.x * world - pw as f32 / 2.0 * s).round() as i32, (ground as f32 - t.h * world - ph as f32 * s).round() as i32);
        crate::scene::blit(out, w, h, at, s, (pw, ph), (0, ph), t.shown, &|x, y| pixel(t.pic, if t.flip { pw - 1 - x } else { x }, y));
    }
}

/// A glowing blade from (x0, y0) to (x1, y1) on the screen: a white core in a halo of one of two colours.
#[allow(clippy::too_many_arguments)]
pub fn blade(out: &mut [u8], w: u32, h: u32, (x0, y0): (f32, f32), (x1, y1): (f32, f32), s: f32, second: bool, now: u64) {
    let (deep, bright): (Rgb, Rgb) = if second { ((236, 120, 24), (255, 196, 96)) } else { ((150, 70, 226), (214, 164, 255)) };
    let long = (x1 - x0).hypot(y1 - y0);
    let steps = (long / s).ceil().max(1.0) as i32;
    // It hums: the halo breathes a little.
    let halo = if now / 90 % 2 == 0 { 70 } else { 96 };
    for (r, c, a) in [(4, deep, halo / 2), (2, deep, 190), (1, bright, 255), (0, (255, 255, 255), 255)] {
        // Every pixel once per layer, or the light would add up.
        let mut done = std::collections::HashSet::new();
        for i in 0..=steps {
            let p = i as f32 / steps as f32;
            let (cx, cy) = (((x0 + (x1 - x0) * p) / s).round() as i32, ((y0 + (y1 - y0) * p) / s).round() as i32);
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r + 1 && done.insert((cx + dx, cy + dy)) {
                        block(out, w, h, (cx + dx) as f32 * s, (cy + dy) as f32 * s, s, c, a);
                    }
                }
            }
        }
    }
}
