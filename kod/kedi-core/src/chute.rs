//! The toy parachute: a pet without wings that falls from high up opens one. The physics is in `tasima.rs`, the
//! decision in `behavior/ride.rs`. The picture (data/efektler/parasut.png) is made by `scene_pack.py parachute`.
use std::sync::OnceLock;

const W: u32 = 160;
const FRAMES: u32 = 8;
/// Free fall before the bundle comes out, and one frame of the opening.
pub const FREE_MS: i64 = 90;
const OPEN_MS: i64 = 85;
/// On the floor: the canopy comes down, sinks in, and is gone.
const SINK: [i64; 4] = [200, 240, 320, 1400];
const FADE_MS: i64 = 500;
/// The lines end a little above the chest.
const NECK: f32 = 12.0;

/// `x`, `up`: where the lines meet (game px, height over the floor).
#[derive(Clone, Debug, PartialEq)]
pub struct Chute {
    since: u64,
    landed: Option<u64>,
    x: f32,
    up: f32,
    /// How far the canopy leans against the lines (tangent).
    lean: f32,
    size: f32,
}

/// One picture: frame, place of the end of the lines, lean, percent.
type View = (u32, f32, f32, f32, u32);

impl Chute {
    pub fn new(now: u64, size: f32) -> Chute {
        Chute { since: now, landed: None, x: 0.0, up: 0.0, lean: 0.0, size }
    }

    /// Follows the chest of the pet.
    pub fn follow(&mut self, x: f32, chest: f32, angle: f32) {
        (self.x, self.up, self.lean) = (x, chest + NECK * self.size, angle.tan() * 0.8);
    }

    pub fn shift_up(&mut self, d: f32) {
        self.up += d;
    }

    pub fn shift_x(&mut self, d: f32) {
        self.x += d;
    }

    /// The pet is out of it: the canopy comes down alone.
    pub fn cut_loose(&mut self, now: u64) {
        self.landed.get_or_insert(now);
    }

    pub fn is_loose(&self) -> bool {
        self.landed.is_some()
    }

    fn drop_ms(&self) -> i64 {
        (self.up / 0.28).clamp(120.0, 1200.0) as i64
    }

    pub fn is_over(&self, now: u64) -> bool {
        self.landed.is_some_and(|l| now.saturating_sub(l) as i64 > self.drop_ms() + SINK.iter().sum::<i64>() + FADE_MS)
    }

    /// Height the picture needs over the floor (game px), as long as it is high up.
    pub fn is_high(&self, now: u64) -> bool {
        self.landed.is_none_or(|l| (now.saturating_sub(l) as i64) < self.drop_ms())
    }

    pub fn view(&self, now: u64) -> Option<View> {
        let Some(landed) = self.landed else {
            let t = now.saturating_sub(self.since) as i64 - FREE_MS;
            return (t >= 0).then(|| (((t / OPEN_MS) as u32).min(3), self.x, self.up, (self.lean * 40.0).round() / 40.0, 100));
        };
        let t = now.saturating_sub(landed) as i64;
        let fall = self.drop_ms();
        // A breath of wind carries it aside.
        let aside = |t: i64| 26.0 * self.size * (t as f32 / 900.0).min(1.0) * if self.lean > 0.0 { -1.0 } else { 1.0 };
        if t < fall {
            let p = t as f32 / fall as f32;
            return Some((3, self.x + aside(t), self.up * (1.0 - p), self.lean * (1.0 - p), 100));
        }
        let mut rest = t - fall;
        for (i, ms) in SINK.iter().enumerate() {
            if rest < *ms {
                return Some((4 + i as u32, self.x + aside(t), 0.0, 0.0, 100));
            }
            rest -= ms;
        }
        (rest < FADE_MS).then(|| (FRAMES - 1, self.x + aside(t), 0.0, 0.0, (100 - rest * 100 / FADE_MS) as u32 / 10 * 10))
    }

    /// Changes exactly when the picture changes.
    pub fn key(&self, now: u64, world: f32) -> Option<(u32, i32, i32, i32, u32)> {
        self.view(now).map(|(f, x, up, lean, p)| (f, (x * world).round() as i32, (up * world).round() as i32, (lean * 200.0) as i32, p))
    }
}

fn sheet() -> Option<&'static image::RgbaImage> {
    static S: OnceLock<Option<image::RgbaImage>> = OnceLock::new();
    S.get_or_init(|| image::load_from_memory(include_bytes!("../data/efektler/parasut.png")).ok().map(|i| i.to_rgba8())).as_ref()
}

/// `world`: screen px per game px, `ground`: screen row of the floor. Premultiplied BGRA like the rest.
pub fn draw(out: &mut [u8], w: u32, h: u32, c: &Chute, now: u64, world: f32, ground: i32) {
    let (Some((frame, x, up, lean, percent)), Some(sheet)) = (c.view(now), sheet()) else { return };
    let s = (world * c.size).max(0.1);
    let fh = sheet.height();
    let (dw, dh) = ((W as f32 * s).round() as i32, (fh as f32 * s).round() as i32);
    let (x0, y0) = ((x * world - dw as f32 / 2.0).round() as i32, ground - (up * world).round() as i32 - dh);
    for dy in 0..dh {
        let py = y0 + dy;
        if py < 0 || py >= h as i32 {
            continue;
        }
        let sy = (((dy as f32 + 0.5) / s) as u32).min(fh - 1);
        // Whole rows move, in the pixels of the picture.
        let shift = (((fh - 1 - sy) as f32 * lean).round() * s) as i32;
        for dx in 0..dw {
            let px = x0 + dx + shift;
            if px < 0 || px >= w as i32 {
                continue;
            }
            let p = sheet.get_pixel(frame * W + (((dx as f32 + 0.5) / s) as u32).min(W - 1), sy).0;
            let a = p[3] as u32 * percent / 100;
            if a == 0 {
                continue;
            }
            let o = ((py as u32 * w + px as u32) * 4) as usize;
            for (i, v) in [p[2], p[1], p[0]].into_iter().enumerate() {
                out[o + i] = (v as u32 * a / 255 + out[o + i] as u32 * (255 - a) / 255) as u8;
            }
            out[o + 3] = (a + out[o + 3] as u32 * (255 - a) / 255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_sinks_and_goes_away() {
        assert_eq!(sheet().unwrap().width(), W * FRAMES);
        let mut c = Chute::new(1000, 1.0);
        c.follow(100.0, 150.0, 0.1);
        assert_eq!(c.view(1000 + FREE_MS as u64 - 1), None);
        assert_eq!(c.view(1000 + FREE_MS as u64).unwrap().0, 0);
        assert_eq!(c.view(3000).unwrap().0, 3);
        c.follow(100.0, 50.0, 0.0);
        c.cut_loose(4000);
        let mut last = (3, f32::MAX);
        let mut t = 4000;
        while let Some(v) = c.view(t) {
            assert!(v.0 >= last.0 && v.2 <= last.1);
            last = (v.0, v.2);
            t += 20;
        }
        assert_eq!(last.0, 7);
        assert!(c.is_over(t + 20) && !c.is_over(4100));
    }
}
