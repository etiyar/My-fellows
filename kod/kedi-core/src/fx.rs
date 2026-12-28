//! Small effects drawn by code, in the pixels of the pet: dust, speed lines, mood signs, smoke.
//! A pet owns its particles (`Cat::fx`); `behavior/moods.rs` decides when something happens.
//! They move in steps of `STEP_MS`, so a still scene costs nothing and the look stays pixel art.
use crate::rng::Rng;

pub const STEP_MS: u64 = 70;
const MOST: usize = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Dust,
    Speed,
    Smoke,
    /// Sparks of claws on the floor.
    Spark,
    /// A tuft of fur.
    Tuft,
    Flame,
    Ember,
    Ash,
    /// A smoke ring, grows while it rises.
    Ring,
    /// Bits that fall: of food, water, or the scratching post.
    Crumb,
    Drop,
    /// A big drop that flies in a high curve.
    Splat,
    Chip,
    /// A clean spot sparkles.
    Shine,
    Exclaim,
    Question,
    Heart,
    Anger,
    Sweat,
    Sleep,
    /// Little stars that circle over the head.
    Dizzy,
    /// Two exclamation marks that shake: real danger.
    Alarm,
    Note,
    /// Three dots, one after the other: it thinks, or it is bored.
    Dots,
    Idea,
    /// A scribble: it was disturbed.
    Grumble,
    Proud,
    /// What it dreams of, in a bubble. The number is a picture of `DREAMS`.
    Dream(u8),
}

impl Kind {
    pub fn is_mood(self) -> bool {
        matches!(self, Kind::Exclaim | Kind::Question | Kind::Heart | Kind::Anger | Kind::Sweat | Kind::Sleep | Kind::Dizzy | Kind::Alarm | Kind::Note | Kind::Dots | Kind::Idea | Kind::Grumble | Kind::Proud | Kind::Dream(_))
    }

    fn life(self) -> u64 {
        match self {
            Kind::Dust => 420,
            Kind::Speed => 210,
            Kind::Smoke => 1100,
            Kind::Spark => 350,
            Kind::Tuft => 1500,
            Kind::Flame => 490,
            Kind::Ember => 1300,
            Kind::Ash => 1900,
            Kind::Ring => 1700,
            Kind::Splat => 1150,
            Kind::Crumb | Kind::Drop | Kind::Chip => 420,
            Kind::Shine => 560,
            Kind::Exclaim | Kind::Question => 1000,
            Kind::Heart => 1300,
            Kind::Anger => 1200,
            Kind::Sweat => 800,
            Kind::Sleep => 2100,
            Kind::Dizzy => 1300,
            Kind::Alarm => 900,
            Kind::Note => 1500,
            Kind::Dots => 1700,
            Kind::Idea => 1100,
            Kind::Grumble => 1200,
            Kind::Proud => 1000,
            Kind::Dream(_) => 3600,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    pub kind: Kind,
    /// Start: world x (game px) and height over the ground (px of the pet).
    pub x: f32,
    pub up: f32,
    /// Drift in px of the pet per second; x is signed.
    pub vx: f32,
    pub vy: f32,
    pub born: u64,
    /// 0..=255, makes two of the same kind look different.
    pub seed: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Fx {
    pub list: Vec<Particle>,
}

impl Fx {
    pub fn add(&mut self, kind: Kind, x: f32, up: f32, (vx, vy): (f32, f32), now: u64, rng: &mut Rng) {
        if self.list.len() >= MOST {
            self.list.remove(0);
        }
        self.list.push(Particle { kind, x, up, vx, vy, born: now, seed: rng.range_u32(0, 255) as u8 });
    }

    pub fn has(&self, kind: Kind) -> bool {
        self.list.iter().any(|p| p.kind == kind)
    }

    pub fn tidy(&mut self, now: u64) {
        self.list.retain(|p| now.saturating_sub(p.born) < p.kind.life());
    }

    /// Changes exactly when the picture changes. None: nothing to draw.
    pub fn key(&self, now: u64) -> Option<u64> {
        (!self.list.is_empty()).then(|| self.list.iter().fold(now / 10_000_000, |k, p| k.wrapping_mul(31).wrapping_add(p.born ^ (now.saturating_sub(p.born) / STEP_MS) << 20)))
    }
}

const EXCLAIM: &[&str] = &[".ooo.", "o###o", "o###o", "o###o", "o###o", ".o#o.", ".ooo.", "o###o", ".ooo."];
const QUESTION: &[&str] = &[".oooo.", "o####o", "o#oo##", ".oo##o", ".o##o.", ".oooo.", ".o##o.", "..oo.."];
const HEART: &[&str] = &[".oo.oo.", "o##o##o", "o#+###o", "o#####o", ".o###o.", "..o#o..", "...o..."];
const ANGER: &[&str] = &[".#...#.", ".##.##.", "##...##", ".......", "##...##", ".##.##.", ".#...#."];
const SWEAT: &[&str] = &["..o..", ".o#o.", ".o#o.", "o#+#o", "o###o", ".ooo."];
const ZED: &[&str] = &["ooooo", "o###o", "oo#oo", "o#ooo", "o###o", "ooooo"];
const NOTE: [&[&str]; 2] = [
    &["..ooo.", "..o#oo", "..o#o#", "..o#.o", ".oo#..", "o###..", "o##o..", ".oo..."],
    &["..oooooo", "..o####o", "..o#oo#o", "..o#..#o", ".oo#oo#.", "o##o##o.", ".oo..oo."],
];
const BULB: &[&str] = &["..ooo..", ".o###o.", "o#++##o", "o#+###o", ".o###o.", "..o#o..", "..ooo..", "..o.o.."];
const SCRIBBLE: &[&str] = &[".oo...oo.", "o..o.o..o", "o.oooo.o.", ".oo.o.oo.", "o..oo.o.o", ".oo..o.o."];
/// The bubble grows out of two small ones.
const CLOUD: [&[&str]; 3] = [
    &[".oo.", "o##o", ".oo."],
    &[".ooo.", "o###o", "o###o", ".ooo."],
    &["...ooooooo...", ".oo#######oo.", "o###########o", "o###########o", "o###########o", "o###########o", "o###########o", ".oo#######oo.", "...ooooooo..."],
];
/// What there is to dream of: a fish, a ball of yarn, a bone, a flame, a butterfly. Letters are colours of `ink`.
pub const DREAMS: [&[&str]; 5] = [
    &["......b", ".bbb.bb", "bkbbbb.", ".bbb.bb", "......b"],
    &[".rrr.", "rprpr", "rrprr", "rprpr", ".rrr."],
    &["w.....w", "wwwwwww", "wwwwwww", "w.....w"],
    &["..y..", ".yo..", ".ooy.", "oyyoo", ".oyo."],
    &["v.k.v", "vvkvv", ".vkv.", "vvkvv"],
];
fn ink(c: u8) -> Option<Rgb> {
    Some(match c {
        b'b' => (94, 156, 214),
        b'k' => (54, 48, 60),
        b'r' => (226, 92, 110),
        b'p' => (250, 170, 180),
        b'w' => (196, 176, 146),
        b'y' => (255, 206, 80),
        b'o' => (240, 110, 44),
        b'v' => (160, 116, 214),
        _ => return None,
    })
}
const STAR: &[&str] = &["..o..", ".o#o.", "o###o", ".o#o.", "..o.."];
const TUFT: &[&str] = &["o#..", ".##o", "..o."];
const FIRE: [&[&str]; 3] = [
    &["..oo..", ".o##o.", "o#++#o", "o#++#o", ".o##o."],
    &[".oo.", "o##o", "o#+#", ".oo."],
    &[".o.", "o#o", ".o."],
];
const RING: [&[&str]; 4] = [
    &[".#.", "#.#", ".#."],
    &[".oo.", "o..#", "o..#", ".##."],
    &["..oo..", ".o..#.", "o....#", "o....#", ".o..#.", "..##.."],
    &["..ooo..", ".o...o.", "o.....#", "o.....#", "o.....#", ".#...#.", "..###.."],
];
const PUFF: [&[&str]; 3] = [
    &[".oo.", "o##o", "o##o", ".oo."],
    &[".ooo..", "o###o.", "o#+##o", "o####o", ".oooo."],
    &["..o.o..", ".o.#.o.", "o.#..#.", ".#..o..", "..o..o."],
];

type Rgb = (u8, u8, u8);

/// (fill, outline, light) of a sign.
fn colours(kind: Kind) -> (Rgb, Rgb, Rgb) {
    match kind {
        Kind::Dust => ((226, 216, 202), (176, 160, 142), (246, 240, 230)),
        Kind::Crumb => ((150, 96, 54), (118, 72, 40), (188, 130, 80)),
        Kind::Drop | Kind::Splat => ((120, 176, 226), (96, 150, 206), (206, 232, 250)),
        Kind::Chip => ((206, 178, 136), (160, 130, 92), (230, 208, 172)),
        Kind::Shine => ((255, 255, 255), (170, 206, 240), (255, 255, 255)),
        Kind::Ring => ((176, 174, 184), (128, 126, 138), (200, 198, 206)),
        Kind::Smoke => ((120, 118, 126), (84, 82, 92), (158, 156, 164)),
        Kind::Spark | Kind::Ember | Kind::Flame => ((255, 176, 60), (232, 84, 36), (255, 238, 150)),
        Kind::Tuft => ((214, 210, 206), (140, 134, 134), (240, 238, 234)),
        Kind::Ash => ((92, 88, 94), (92, 88, 94), (92, 88, 94)),
        Kind::Speed => ((255, 255, 255), (170, 186, 206), (255, 255, 255)),
        Kind::Exclaim => ((255, 206, 64), (70, 48, 40), (255, 236, 160)),
        Kind::Question => ((120, 190, 255), (44, 58, 96), (200, 230, 255)),
        Kind::Heart => ((242, 92, 124), (120, 34, 62), (255, 190, 206)),
        Kind::Anger => ((224, 62, 58), (224, 62, 58), (255, 150, 140)),
        Kind::Sweat => ((132, 204, 250), (48, 96, 150), (226, 244, 255)),
        Kind::Sleep => ((250, 250, 255), (86, 92, 140), (250, 250, 255)),
        Kind::Dizzy | Kind::Proud => ((255, 220, 90), (150, 96, 30), (255, 244, 190)),
        Kind::Alarm => ((240, 74, 62), (84, 26, 30), (255, 176, 160)),
        Kind::Note => ((126, 104, 214), (52, 40, 104), (200, 190, 250)),
        Kind::Dots => ((255, 255, 255), (86, 92, 120), (255, 255, 255)),
        Kind::Idea => ((255, 222, 92), (110, 78, 30), (255, 250, 214)),
        Kind::Grumble => ((74, 68, 84), (74, 68, 84), (120, 112, 130)),
        Kind::Dream(_) => ((250, 250, 255), (120, 126, 168), (255, 255, 255)),
    }
}

/// Premultiplied BGRA, like the rest of the scene.
#[allow(clippy::too_many_arguments)]
pub(crate) fn block(out: &mut [u8], w: u32, h: u32, x: f32, y: f32, size: f32, (r, g, b): Rgb, a: u32) {
    let (x0, y0) = (x.round() as i32, y.round() as i32);
    // Smaller than a pixel of the screen it still is one: small things do not flicker.
    let (x1, y1) = (((x + size).round() as i32).max(x0 + 1), ((y + size).round() as i32).max(y0 + 1));
    for py in y0.max(0)..y1.min(h as i32) {
        for px in x0.max(0)..x1.min(w as i32) {
            let o = ((py as u32 * w + px as u32) * 4) as usize;
            for (i, c) in [b, g, r].into_iter().enumerate() {
                out[o + i] = (c as u32 * a / 255 + out[o + i] as u32 * (255 - a) / 255) as u8;
            }
            out[o + 3] = (a + out[o + 3] as u32 * (255 - a) / 255) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn art(out: &mut [u8], w: u32, h: u32, rows: &[&str], (cx, cy): (f32, f32), s: f32, kind: Kind, a: u32) {
    let (fill, line, light) = colours(kind);
    let (x0, y0) = (cx - rows[0].len() as f32 * s / 2.0, cy - rows.len() as f32 * s / 2.0);
    for (j, row) in rows.iter().enumerate() {
        for (i, c) in row.bytes().enumerate() {
            let col = match c {
                b'#' => fill,
                b'o' => line,
                b'+' => light,
                _ => continue,
            };
            block(out, w, h, x0 + i as f32 * s, y0 + j as f32 * s, s, col, a);
        }
    }
}

/// `world`: screen px per game px, `s`: drawing scale of the pet, `ground`: screen row of the floor.
#[allow(clippy::too_many_arguments)]
pub fn draw(out: &mut [u8], w: u32, h: u32, fx: &Fx, now: u64, world: f32, s: f32, ground: i32) {
    for p in &fx.list {
        let t = now.saturating_sub(p.born) / STEP_MS * STEP_MS;
        let life = p.kind.life();
        let (sec, left) = (t as f32 / 1000.0, 1.0 - t as f32 / life as f32);
        let x = p.x * world + p.vx * sec * s;
        let y = ground as f32 - (p.up + p.vy * sec) * s;
        let fade = |from: f32| ((left / from).min(1.0) * 255.0) as u32;
        // Signs pop up a little too high and settle.
        let hop = if t < 2 * STEP_MS { 3.0 - t as f32 / STEP_MS as f32 * 1.5 } else { 0.0 };
        match p.kind {
            Kind::Dust => art(out, w, h, PUFF[1 + ((1.0 - left) * 1.99) as usize], (x, y), s, p.kind, fade(0.6)),
            Kind::Smoke => {
                let wave = ((t as f32 / 240.0) + p.seed as f32).sin() * 2.0 * s;
                art(out, w, h, PUFF[((1.0 - left) * 2.99) as usize], (x + wave, y), s, p.kind, fade(0.7) * 2 / 3);
            }
            Kind::Ring => art(out, w, h, RING[((1.0 - left) * 5.0).min(3.0) as usize], (x, y), s, p.kind, fade(0.4)),
            Kind::Crumb | Kind::Drop | Kind::Chip => {
                let drop = 0.5 * 300.0 * sec * sec * s;
                let (fill, line, light) = colours(p.kind);
                block(out, w, h, x, (y + drop).min(ground as f32 - s), s, [fill, line, light][p.seed as usize % 3], 255);
            }
            Kind::Splat => {
                let foot = ground as f32 - 2.0 * s;
                let y = y + 0.5 * 900.0 * sec * sec * s;
                let (fill, line, light) = colours(p.kind);
                if y >= foot {
                    // It has burst on the floor: two small spots, gone at once.
                    if y < foot + 34.0 * s {
                        block(out, w, h, x - 2.0 * s, foot, s, light, 220);
                        block(out, w, h, x + 2.0 * s, foot, s, light, 220);
                    }
                    continue;
                }
                let big = p.seed % 3 != 0;
                for j in 0..(3 + big as i32) {
                    block(out, w, h, x, y + j as f32 * s, s, if j == 0 { light } else { fill }, 255);
                    if big && j > 0 {
                        block(out, w, h, x - s, y + j as f32 * s, s, fill, 255);
                        block(out, w, h, x + s, y + j as f32 * s, s, if j == 3 { line } else { fill }, 255);
                    }
                }
            }
            Kind::Shine => {
                let arm = if (0.25..0.75).contains(&left) { 2 } else { 1 };
                let (fill, line, _) = colours(p.kind);
                block(out, w, h, x, y, s, fill, 255);
                for i in 1..=arm {
                    let d = i as f32 * s;
                    for (dx, dy) in [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)] {
                        block(out, w, h, x + dx, y + dy, s, if i == arm { line } else { fill }, 235);
                    }
                }
            }
            Kind::Spark => {
                // Falls back: gravity in px of the pet.
                let drop = 0.5 * 420.0 * sec * sec * s;
                let (_, line, light) = colours(p.kind);
                block(out, w, h, x, (y + drop).min(ground as f32 - s), s, if left > 0.5 { light } else { line }, 255);
            }
            Kind::Tuft => {
                // Rises, then sways down like a feather.
                let (up, wave) = (24.0 * (1.0 - (1.0 - sec.min(1.0)).powi(2)) - 26.0 * sec, ((t as f32 / 200.0) + p.seed as f32).sin() * 4.0);
                let slow = p.x * world + p.vx * sec.min(0.5) * s;
                art(out, w, h, TUFT, (slow + wave * s, ground as f32 - (p.up + up).max(2.0) * s), s, p.kind, fade(0.4));
            }
            Kind::Flame => art(out, w, h, FIRE[((1.0 - left) * 2.99) as usize], (x, y), s, p.kind, 255),
            Kind::Ember | Kind::Ash => {
                let wave = ((t as f32 / 230.0) + p.seed as f32).sin() * 3.0 * s;
                let c = if p.kind == Kind::Ash { (92, 88, 94) } else if (t / STEP_MS + p.seed as u64) % 4 == 0 { (255, 238, 150) } else { (255, 140, 48) };
                block(out, w, h, x + wave, y, s, c, fade(0.5));
            }
            Kind::Speed => {
                let long = 9 + p.seed as u32 % 9;
                for i in 0..long {
                    let end = i == 0 || i + 1 == long;
                    block(out, w, h, x + (i as f32 - long as f32 / 2.0) * s, y, s, if end { (170, 186, 206) } else { (255, 255, 255) }, fade(1.0) * 4 / 5);
                }
            }
            Kind::Exclaim => art(out, w, h, EXCLAIM, (x, y - hop * s), s, p.kind, fade(0.25)),
            Kind::Question => art(out, w, h, QUESTION, (x, y - hop * s), s, p.kind, fade(0.25)),
            Kind::Heart => {
                let wave = ((t as f32 / 260.0) + p.seed as f32).sin() * 2.5 * s;
                art(out, w, h, HEART, (x + wave, y), s, p.kind, fade(0.35));
            }
            // Pulses: every third step a size larger is not pixel art, so it blinks instead.
            Kind::Anger => art(out, w, h, ANGER, (x, y - ((t / 210) % 2) as f32 * s), s, p.kind, fade(0.25)),
            Kind::Sweat => art(out, w, h, SWEAT, (x, y), s, p.kind, fade(0.3)),
            Kind::Sleep => {
                let wave = ((t as f32 / 420.0) + p.seed as f32).sin() * 2.0 * s;
                art(out, w, h, ZED, (x + wave, y), s, p.kind, fade(0.4));
            }
            Kind::Alarm => {
                let shake = if (t / STEP_MS) % 2 == 0 { s } else { 0.0 };
                for d in [-4.0, 4.0] {
                    art(out, w, h, EXCLAIM, (x + d * s + shake, y - hop * s), s, p.kind, fade(0.25));
                }
            }
            Kind::Note => {
                let wave = ((t as f32 / 220.0) + p.seed as f32).sin() * 3.0 * s;
                art(out, w, h, NOTE[p.seed as usize % 2], (x + wave, y), s, p.kind, fade(0.4));
            }
            Kind::Dots => {
                for i in 0..(1 + t / 320).min(3) {
                    art(out, w, h, &["oooo", "o##o", "o##o", "oooo"], (x + (i as f32 * 5.0 - 5.0) * s, y), s, p.kind, fade(0.25));
                }
            }
            Kind::Idea => {
                art(out, w, h, BULB, (x, y - hop * s), s, p.kind, fade(0.25));
                let (_, _, light) = colours(p.kind);
                for (dx, dy) in [(-6.5, -3.0), (6.0, -3.0), (0.0, -7.0)] {
                    if (t / 210) % 2 == 0 {
                        block(out, w, h, x + dx * s, y + dy * s, s, light, fade(0.25));
                    }
                }
            }
            Kind::Grumble => art(out, w, h, SCRIBBLE, (x + if (t / 140) % 2 == 0 { s } else { 0.0 }, y), s, p.kind, fade(0.25)),
            Kind::Proud => {
                for i in 0..3 {
                    let a = (i as f32 - 1.0) * 0.9 - std::f32::consts::FRAC_PI_2;
                    let far = 5.0 + 9.0 * sec.min(0.6);
                    art(out, w, h, STAR, (x + a.cos() * far * s, y + (4.0 + a.sin() * far) * s), s, p.kind, fade(0.4));
                }
            }
            Kind::Dream(n) => {
                art(out, w, h, CLOUD[0], (x, y), s, p.kind, fade(0.15));
                if t >= 280 {
                    art(out, w, h, CLOUD[1], (x + 4.0 * s, y - 5.0 * s), s, p.kind, fade(0.15));
                }
                if t >= 560 {
                    let (cx, cy) = (x + 9.0 * s, y - 13.0 * s - ((t / 700) % 2) as f32 * s);
                    art(out, w, h, CLOUD[2], (cx, cy), s, p.kind, fade(0.15));
                    let rows = DREAMS[n as usize % DREAMS.len()];
                    let (x0, y0) = (cx - rows[0].len() as f32 * s / 2.0, cy - rows.len() as f32 * s / 2.0);
                    for (j, row) in rows.iter().enumerate() {
                        for (i, c) in row.bytes().enumerate().filter_map(|(i, c)| Some((i, ink(c)?))) {
                            block(out, w, h, x0 + i as f32 * s, y0 + j as f32 * s, s, c, fade(0.15));
                        }
                    }
                }
            }
            Kind::Dizzy => {
                for i in 0..3 {
                    let a = t as f32 / 300.0 + i as f32 * std::f32::consts::TAU / 3.0;
                    art(out, w, h, STAR, (x + a.cos() * 15.0 * s, y - (8.0 + a.sin() * 4.0) * s), s, p.kind, fade(0.3));
                }
            }
        }
    }
}
