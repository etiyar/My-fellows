//! The hot air balloon. The envelope is computed, so that it can swell and sag; basket and pennant are drawn pictures
//! (data/efektler). Who rides in it is in `behavior/voyage.rs`.
use crate::fx::block;
use std::sync::OnceLock;

/// The drawn basket: size, height of the rim over its lower edge, where the feet of a passenger are, where the lines begin.
pub const BASKET: (f32, f32) = (228.0, 69.0);
pub const RIM: f32 = 59.0;
pub const SEAT: f32 = 12.0;
const RINGS: f32 = 101.0;
/// From the rim to the mouth of the envelope.
pub const LINES: f32 = 66.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Balloon {
    /// The middle of the lower edge of the basket (game px).
    pub x: f32,
    pub h: f32,
    /// Leans against the wind (tangent of the angle).
    pub lean: f32,
    /// Height of the envelope (px of the pet that began it), and how full it is, 0 to 1.
    pub high: f32,
    pub full: f32,
    /// The flame lights it up from below, 0 to 1.
    pub glow: f32,
    /// The size of the pet that began it.
    pub k: f32,
}

type Picture = (Vec<u8>, u32, u32);

fn picture(which: usize) -> &'static Picture {
    static P: OnceLock<[Picture; 2]> = OnceLock::new();
    &P.get_or_init(|| {
        let read = |b: &[u8]| {
            let i = image::load_from_memory(b).expect("our own picture").to_rgba8();
            let (w, h) = i.dimensions();
            (i.into_raw(), w, h)
        };
        [read(include_bytes!("../data/efektler/basket.png")), read(include_bytes!("../data/efektler/pennant.png"))]
    })[which]
}

fn blit(out: &mut [u8], w: u32, h: u32, which: usize, foot: (f32, f32), s: f32, shift: &dyn Fn(u32) -> i32) {
    let (px, pw, ph) = picture(which);
    let at = ((foot.0 - *pw as f32 / 2.0 * s).round() as i32, (foot.1 - *ph as f32 * s).round() as i32);
    crate::scene::blit(out, w, h, at, s, (*pw, *ph), (0, *ph), 100, &|x, y| {
        let y = y as i32 - shift(x);
        if y < 0 || y >= *ph as i32 {
            return [0; 4];
        }
        let i = ((y as u32 * pw + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    });
}

/// Half the width of the envelope at `v` (0 the mouth, 1 the top), 1 where it is widest.
fn profile(v: f32) -> f32 {
    if v > 0.44 {
        let q = (v - 0.44) / 0.56;
        (1.0 - q * q).max(0.0).sqrt()
    } else {
        1.0 - 0.8 * ((0.44 - v) / 0.44).powf(1.75)
    }
}

const RED: (u32, u32, u32) = (222, 70, 58);
const CREAM: (u32, u32, u32) = (248, 240, 222);
const GOLD: (u32, u32, u32) = (244, 178, 66);
const TEAL: (u32, u32, u32) = (58, 146, 144);
const INK: (u8, u8, u8) = (52, 28, 40);

impl Balloon {
    /// The top of the pennant over the floor (px).
    pub fn top(&self) -> f32 {
        self.h + (RIM + LINES + self.high + 34.0) * self.k
    }

    /// Lines and envelope, behind everybody. `s`: screen px per px of the picture.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_back(&self, out: &mut [u8], w: u32, h: u32, now: u64, world: f32, s: f32, ground: i32) {
        let foot = (self.x * world, ground as f32 - self.h * world);
        let mouth_up = RIM + LINES;
        // Everything over the basket leans, in whole pixels.
        let lean = |up: f32| (self.lean * (up - RIM).max(0.0)).round();
        let put = |out: &mut [u8], x: f32, up: f32, c: (u8, u8, u8), a: u32| block(out, w, h, foot.0 + (x + lean(up)) * s, foot.1 - (up + 1.0) * s, s, c, a);
        let wide = self.high * 0.43 * (0.9 + 0.1 * self.full);
        let mouth = wide * profile(0.0);
        for (from, to) in [(-RINGS, -mouth), (-RINGS + 4.0, -mouth * 0.4), (RINGS - 4.0, mouth * 0.4), (RINGS, mouth)] {
            for i in 0..=LINES as i32 {
                let p = i as f32 / LINES;
                put(out, (from + (to - from) * p).round(), RIM + i as f32, if i % 6 < 4 { (150, 108, 70) } else { (110, 74, 52) }, 255);
            }
        }
        let rows = self.high.round() as i32;
        let half = |j: i32| {
            let v = (j as f32 + 0.5) / rows as f32;
            // Half empty it is wrinkled below.
            let sag = (1.0 - self.full) * (0.5 - v).max(0.0) * 0.22 * (1.0 + (v * 40.0 + now as f32 / 500.0).sin());
            (wide * profile(v) * (1.0 - sag)).round() as i32
        };
        for j in 0..rows {
            let v = (j as f32 + 0.5) / rows as f32;
            let (r, over, under) = (half(j), half((j + 1).min(rows - 1)), half((j - 1).max(0)));
            for i in -r..=r {
                let edge = i == -r || i == r || j == 0 || j == rows - 1 || i.abs() > over && v > 0.44 || i.abs() > under && v < 0.44;
                let u = (i as f32 + 0.5) / (r as f32 + 0.5);
                let turn = u.clamp(-1.0, 1.0).asin() / std::f32::consts::PI + 0.5;
                let gore = turn * 8.0;
                let seam = (gore - gore.round()).abs() * r as f32 * 0.39 * (1.0 - u * u).sqrt() < 0.5 && r > 8;
                // A belt round the widest place with triangles over and under it.
                let belt = (v - 0.47).abs();
                let zig = 0.035 + 0.055 * (1.0 - ((gore * 1.0).fract() - 0.5).abs() * 2.0);
                let base = if belt < zig {
                    if belt < 0.02 { TEAL } else { CREAM }
                } else {
                    [RED, GOLD][gore as usize % 2]
                };
                let light = -0.62 * u + 0.55 * (v - 0.45) + 0.05;
                let warm = self.glow * (1.0 - v * 1.7).max(0.0);
                let f = if light > 0.42 { 116 } else if light > -0.12 { 100 } else if light > -0.42 { 84 } else { 68 } + (warm * 34.0) as u32;
                let f = if seam { f * 84 / 100 } else { f };
                let c = if edge { INK } else { ((base.0 * f / 100).min(255) as u8, (base.1 * f / 100).min(255) as u8, (base.2 * f / 100).min(255) as u8) };
                put(out, i as f32, mouth_up + j as f32, c, 255);
            }
        }
        // The pennant on the top flutters in the wind of the way.
        let top = mouth_up + rows as f32 - 1.0;
        let wave = |x: u32| if x < 4 { 0 } else { ((now as f32 / 130.0 - x as f32 / 5.0).sin() * (x as f32 / 14.0).min(1.6)).round() as i32 };
        blit(out, w, h, 1, (foot.0 + (14.0 + lean(top)) * s, foot.1 - top * s), s, &wave);
    }

    /// The front of the basket: it hides whoever sits in it up to the rim.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_front(&self, out: &mut [u8], w: u32, h: u32, world: f32, s: f32, ground: i32) {
        blit(out, w, h, 0, (self.x * world, ground as f32 - self.h * world), s, &|_| 0);
    }

    pub fn key(&self, now: u64, world: f32) -> u64 {
        let p = |v: f32| (v * world).round() as i64 as u64;
        p(self.x) ^ p(self.h) << 20 ^ ((self.lean * 200.0) as i64 as u64) << 40 ^ ((self.glow * 8.0) as u64) << 52 ^ now / 130
    }
}
