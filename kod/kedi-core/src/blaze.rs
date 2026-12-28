//! The scratching post can catch fire: flames climb up, it turns black, breaks down and is ash in the end, unless somebody
//! brings water or it rains. Some minutes later a new post comes down on a parachute. Nothing of it is kept: after a start
//! the post is new, and its place and size stay as the user set them.
use crate::fx::block;

/// The pictures of the post: whole, singed, half burnt, broken down, ash. It looks so from this time on (ms).
const STAGES: [i64; 4] = [4_500, 13_000, 24_000, 33_000];
const CATCH_MS: i64 = 1_800;
/// Smoke after the fire is out, and the new post comes after so long.
const SMOKE_MS: i64 = 22_000;
const NEW_MS: (i64, i64) = (100_000, 150_000);
const SHORT_SMOKE_MS: i64 = 1_400;
/// From here it comes when somebody waits for it (px).
const NEAR: f32 = 320.0;
/// The new one hangs on its parachute (px/s).
const SINK: f32 = 70.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blaze {
    ms: i64,
    /// Out since: by water, or because nothing was left.
    out: Option<i64>,
    stage: u8,
    /// The new post is so high up.
    pub coming: Option<f32>,
}

impl Blaze {
    pub fn burning(&self) -> bool {
        self.out.is_none() && self.coming.is_none()
    }

    pub fn stage(&self) -> u8 {
        if self.coming.is_some() { 0 } else { self.stage }
    }

    /// Water has come. True: there was something to put out.
    pub fn douse(&mut self) -> bool {
        let burns = self.burning();
        if burns {
            self.out = Some(0);
        }
        burns
    }

    /// The new post does not wait its time, and comes from not so high. What still burns goes out first and smokes a moment.
    pub fn renew(&mut self) {
        self.douse();
        if self.coming.is_none() && self.out.is_some_and(|o| o < SHORT_SMOKE_MS) {
            return;
        }
        self.coming = Some(self.coming.map_or(NEAR, |h| h.min(NEAR)));
    }

    /// How long it has burnt.
    pub fn age(&self) -> i64 {
        self.ms
    }

    /// One tick. True: a new post stands there and all is forgotten.
    pub fn tick(&mut self, dt: i64) -> bool {
        if let Some(h) = &mut self.coming {
            *h -= SINK * dt as f32 / 1000.0;
            return *h <= 0.0;
        }
        self.ms += dt;
        match &mut self.out {
            None => {
                self.stage = STAGES.iter().filter(|t| self.ms >= **t).count() as u8;
                if self.ms > STAGES[3] + 2_500 {
                    self.out = Some(0);
                }
            }
            Some(o) => {
                *o += dt;
                if *o > if self.stage >= 3 { NEW_MS.1 } else { NEW_MS.0 } {
                    self.coming = Some(900.0);
                }
            }
        }
        false
    }

    /// Changes when the picture does. None: nothing moves.
    pub fn key(&self) -> Option<u64> {
        if let Some(h) = self.coming {
            return Some(h.round() as u64 + 7);
        }
        let smokes = self.out.is_none_or(|o| o < SMOKE_MS);
        smokes.then_some((self.ms + self.out.unwrap_or(0)) as u64 / 80 * 16 + self.stage as u64)
    }

    /// Flames and smoke. (`x`, `ground`): the foot of the post on the screen, `s`: screen px per px, `high`: height of the post.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, out: &mut [u8], w: u32, h: u32, x: f32, ground: f32, s: f32, high: f32) {
        if self.coming.is_some() {
            return;
        }
        let t = (self.ms + self.out.unwrap_or(0)) / 80;
        let noise = |a: i64, b: i64| {
            let mut v = (a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B)) as u64 & 0xFFFF_FFFF;
            v = (v ^ (v >> 15)).wrapping_mul(0x2C1B_3C6D) & 0xFFFF_FFFF;
            ((v ^ (v >> 13)) & 1023) as f32 / 1023.0
        };
        // From where to where it burns: at first only the top, then lower and lower.
        let p = (self.ms as f32 / STAGES[3] as f32).min(1.0);
        let top = match self.stage {
            0 | 1 => high,
            2 => high * 0.94,
            3 => high * 0.3,
            _ => high * 0.1,
        };
        if self.burning() && self.ms > CATCH_MS {
            let grow = ((self.ms - CATCH_MS) as f32 / 5_000.0).min(1.0);
            let low = (top - high * (0.16 + 0.8 * p)).max(0.0);
            let tongues = (6.0 + 9.0 * grow) as i64;
            for i in 0..tongues {
                let side = noise(i, 3) * 2.0 - 1.0;
                let half = if self.stage >= 3 { 17.0 } else { 10.0 };
                let foot = low + (top - low) * noise(i, 9);
                let long = (12.0 + 24.0 * grow * noise(i, t / 2) + 8.0 * (t as f32 * 0.9 + i as f32 * 2.1).sin()).max(5.0);
                let wide = 3.0 + 4.0 * noise(i, 5);
                let lean = 3.0 * (t as f32 * 0.35 + i as f32).sin();
                for y in 0..long as i32 {
                    let q = y as f32 / long;
                    // A tongue: round at the foot, pointed at the top.
                    let r = wide * (1.0 - q).powf(0.8) * (0.55 + 1.6 * q.min(0.3));
                    let cx = side * half + lean * q * q * 2.0;
                    for dx in -(r.ceil() as i32)..=r.ceil() as i32 {
                        let d = (dx as f32).abs() / r.max(0.6);
                        if d > 1.0 {
                            continue;
                        }
                        let c = if d < 0.4 && q < 0.45 { (255, 244, 170) } else if d < 0.75 && q < 0.75 { (255, 186, 62) } else if q < 0.9 { (242, 112, 40) } else { (206, 62, 40) };
                        block(out, w, h, x + ((cx + dx as f32).round()) * s, ground - (foot + y as f32 + 1.0).round() * s, s, c, 235);
                    }
                }
            }
        }
        // The drawn smoke stands on the flames and sways; it is thin at first, and white when the water hits.
        let left = self.out.map_or(1.0, |o| 1.0 - o as f32 / SMOKE_MS as f32).min(self.ms as f32 / 2_500.0).min(1.0);
        if left <= 0.0 {
            return;
        }
        static P: std::sync::OnceLock<image::RgbaImage> = std::sync::OnceLock::new();
        let pic = P.get_or_init(|| image::load_from_memory(include_bytes!("../data/efektler/smoke.png")).expect("our own picture").to_rgba8());
        let (fw, fh) = (pic.width() / 6, pic.height());
        let frame = (t / 2 % 6) as u32;
        let steam = if self.out.is_some_and(|o| o < 2500) { 60 } else { 0 };
        let shown = ((fh as f32 * (0.3 + 0.7 * left)) as u32).max(1);
        let at = ((x - fw as f32 / 2.0 * s).round() as i32, (ground - (top - 2.0 + shown as f32) * s).round() as i32);
        crate::scene::blit(out, w, h, at, s, (fw, shown), (0, shown), (35.0 + 45.0 * left) as u32, &|px, py| {
            let c = pic.get_pixel(frame * fw + px, py).0;
            let light = |v: u8| (v as u32 + (255 - v as u32) * steam / 100) as u8;
            [light(c[0]), light(c[1]), light(c[2]), c[3]]
        });
    }
}
