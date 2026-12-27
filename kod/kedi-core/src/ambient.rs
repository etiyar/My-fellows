//! Weather and night: a small cloud that rains or snows over a pet, a puddle, wet paw prints, falling leaves, fireflies
//! and a shooting star. The window on the desktop is a low strip, so the weather brings its own little cloud.
//! One thing at a time, seldom and short. Everything is a function of the time since it began (steps of `STEP_MS`), so
//! nothing is simulated and a still scene costs nothing. The behaviour of the pets does not depend on it.
use crate::behavior::Cat;
use crate::fx::block;
use crate::rng::Rng;

const STEP_MS: u64 = 70;
/// Minutes until the first show and between two of them.
const FIRST_MIN: (f32, f32) = (4.0, 9.0);
const GAP_MIN: (f32, f32) = (12.0, 28.0);
/// Lower edge of the cloud over the floor (game px), and the room everything needs.
const CLOUD_UP: f32 = 176.0;
const TOP: f32 = 214.0;
const DRY_MS: u64 = 45_000;
const PRINT_MS: u64 = 7_000;
const MOST_PRINTS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Show {
    Rain,
    Snow,
    Leaves,
    Fireflies,
    Star,
}

impl Show {
    pub const ALL: [Show; 5] = [Show::Rain, Show::Snow, Show::Leaves, Show::Fireflies, Show::Star];

    fn len_ms(self) -> u64 {
        match self {
            Show::Rain => 34_000,
            Show::Snow => 42_000,
            Show::Leaves => 38_000,
            Show::Fireflies => 55_000,
            Show::Star => 1_500,
        }
    }

    /// How likely it is at this hour of the day and month of the year (1 to 12).
    fn weight(self, hour: Option<u8>, month: u8) -> f32 {
        let night = hour.is_some_and(|h| !(6..21).contains(&h));
        match self {
            Show::Rain => 1.0,
            Show::Snow => if matches!(month, 12 | 1 | 2) { 2.5 } else { 0.0 },
            Show::Leaves => if night { 0.0 } else if (9..=11).contains(&month) { 3.0 } else { 0.4 },
            Show::Fireflies => if !night { 0.0 } else if (5..=9).contains(&month) { 3.0 } else { 0.8 },
            Show::Star => if night { 2.0 } else { 0.0 },
        }
    }
}

#[derive(Clone, Debug)]
struct Run {
    show: Show,
    born: u64,
    seed: u32,
    /// Middle of the cloud or the swarm.
    x: f32,
    right: bool,
}

/// What rain or snow leaves on the floor.
#[derive(Clone, Debug)]
struct Patch {
    snow: bool,
    x: f32,
    /// 0 to 1, grows under the cloud.
    full: f32,
    /// Since when nothing falls on it any more.
    dry_from: Option<u64>,
}

#[derive(Clone, Debug)]
struct Print {
    x: f32,
    born: u64,
    near: bool,
    snow: bool,
    right: bool,
}

/// What a pet has under its feet: (name, last print at, wet until, wet with snow).
type Wet = (String, f32, u64, bool);

#[derive(Clone, Debug)]
pub struct Ambient {
    on: bool,
    now: u64,
    next_ms: i64,
    run: Option<Run>,
    patch: Option<Patch>,
    prints: Vec<Print>,
    wet: Vec<Wet>,
    rng: Rng,
}

impl Default for Ambient {
    fn default() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64);
        let mut rng = Rng::new(seed | 1);
        let next_ms = minutes(FIRST_MIN, &mut rng);
        Ambient { on: true, now: 0, next_ms, run: None, patch: None, prints: Vec::new(), wet: Vec::new(), rng }
    }
}

fn minutes((a, b): (f32, f32), rng: &mut Rng) -> i64 {
    ((a + (b - a) * rng.next_f32()) * 60_000.0) as i64
}

/// Month of the year from the clock of the computer (civil date from days, UTC is close enough).
fn month_now() -> u8 {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64;
    let doe = (days + 719_468).rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mp = (5 * (doe - (365 * yoe + yoe / 4 - yoe / 100)) + 2) / 153;
    (if mp < 10 { mp + 3 } else { mp - 9 }) as u8
}

/// A number from 0 to 1 that belongs to particle `i`.
fn noise(seed: u32, i: u32) -> f32 {
    let mut h = seed ^ i.wrapping_mul(0x9E37_79B9);
    h = (h ^ (h >> 16)).wrapping_mul(0x45D9_F3B);
    h = (h ^ (h >> 16)).wrapping_mul(0x45D9_F3B);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65_536.0
}

impl Ambient {
    pub fn set_on(&mut self, on: bool) {
        if !on && self.on {
            (self.run, self.patch) = (None, None);
            self.prints.clear();
            self.wet.clear();
        }
        self.on = on;
    }

    /// Starts one now (test menu, films).
    pub fn request(&mut self, show: Show, x: f32) {
        if !self.on {
            return;
        }
        self.patch = None;
        self.run = Some(Run { show, born: self.now, seed: self.rng.range_u32(1, u32::MAX - 1), x, right: self.rng.next_f32() < 0.5 });
    }

    pub fn showing(&self) -> Option<Show> {
        self.run.as_ref().map(|r| r.show)
    }

    pub fn is_quiet(&self) -> bool {
        self.run.is_none() && self.patch.is_none() && self.prints.is_empty()
    }

    /// Room it needs over the floor (game px).
    pub fn top(&self) -> f32 {
        match self.showing() {
            None => 0.0,
            Some(Show::Fireflies) => 120.0,
            Some(_) => TOP,
        }
    }

    pub fn update(&mut self, dt_ms: u32, lo: f32, hi: f32, cats: &[Cat]) {
        if !self.on {
            return;
        }
        self.now += dt_ms as u64;
        let now = self.now;
        let pets: Vec<&Cat> = cats.iter().filter(|c| c.is_active() && c.ledge().is_none()).collect();
        self.next_ms -= dt_ms as i64;
        if self.next_ms <= 0 {
            self.next_ms = minutes(GAP_MIN, &mut self.rng);
            if self.run.is_none() && hi - lo > 100.0 {
                self.start_any(&pets, lo, hi);
            }
        }
        if let Some(r) = &mut self.run {
            // The cloud keeps after the nearest pet, slowly.
            if matches!(r.show, Show::Rain | Show::Snow) {
                let to = pets.iter().map(|c| c.x).min_by(|a, b| (a - r.x).abs().total_cmp(&(b - r.x).abs())).unwrap_or(r.x);
                let step = 20.0 * dt_ms as f32 / 1000.0;
                r.x += (to - r.x).clamp(-step, step);
                let (snow, age) = (r.show == Show::Snow, now - r.born);
                if age > 2500 && age + 1500 < r.show.len_ms() {
                    let p = self.patch.get_or_insert(Patch { snow, x: r.x, full: 0.0, dry_from: None });
                    if (p.x - r.x).abs() < 40.0 {
                        p.full = (p.full + dt_ms as f32 / 22_000.0).min(1.0);
                    }
                }
            }
            if now - r.born >= r.show.len_ms() {
                self.run = None;
                if let Some(p) = &mut self.patch {
                    p.dry_from = Some(now);
                }
            }
        }
        if self.patch.as_ref().is_some_and(|p| p.dry_from.is_some_and(|d| now - d > DRY_MS)) {
            self.patch = None;
        }
        self.walk_through(&pets);
        self.prints.retain(|p| now - p.born < PRINT_MS);
    }

    fn start_any(&mut self, pets: &[&Cat], lo: f32, hi: f32) {
        let (hour, month) = (pets.first().and_then(|c| c.environment().hour), month_now());
        let all: f32 = Show::ALL.iter().map(|s| s.weight(hour, month)).sum();
        let mut pick = self.rng.next_f32() * all;
        let show = Show::ALL.into_iter().find(|s| {
            pick -= s.weight(hour, month);
            pick <= 0.0 && s.weight(hour, month) > 0.0
        });
        let x = if pets.is_empty() { lo + (hi - lo) * self.rng.next_f32() } else { pets[self.rng.range_u32(0, pets.len() as u32 - 1) as usize].x };
        if let Some(show) = show {
            self.request(show, x);
        }
    }

    /// Paw prints of whoever has walked through the puddle or the snow.
    fn walk_through(&mut self, pets: &[&Cat]) {
        let now = self.now;
        for c in pets {
            if c.is_airborne() || c.is_carried() || c.is_hidden() || c.inside().is_some() {
                continue;
            }
            let i = match self.wet.iter().position(|w| w.0 == c.name) {
                Some(i) => i,
                None => {
                    self.wet.push((c.name.clone(), c.x, 0, false));
                    self.wet.len() - 1
                }
            };
            if let Some(p) = self.patch.as_ref().filter(|p| p.full > 0.25 && (p.x - c.x).abs() < half(p)) {
                (self.wet[i].2, self.wet[i].3) = (now + 6000, p.snow);
            }
            let step = c.x - self.wet[i].1;
            if step.abs() < 13.0 {
                continue;
            }
            self.wet[i].1 = c.x;
            let dry = self.patch.as_ref().is_none_or(|p| (p.x - c.x).abs() > half(p));
            if step.abs() < 40.0 && now < self.wet[i].2 && dry {
                if self.prints.len() >= MOST_PRINTS {
                    self.prints.remove(0);
                }
                let near = self.prints.len() % 2 == 0;
                self.prints.push(Print { x: c.x - step.signum() * 18.0, born: now, near, snow: self.wet[i].3, right: step > 0.0 });
            }
        }
    }

    pub fn scale_x(&mut self, k: f32) {
        self.run.iter_mut().for_each(|r| r.x *= k);
        self.patch.iter_mut().for_each(|p| p.x *= k);
        self.prints.iter_mut().for_each(|p| p.x *= k);
        self.wet.iter_mut().for_each(|w| w.1 *= k);
    }

    pub fn shift_x(&mut self, d: f32) {
        self.run.iter_mut().for_each(|r| r.x += d);
        self.patch.iter_mut().for_each(|p| p.x += d);
        self.prints.iter_mut().for_each(|p| p.x += d);
        self.wet.iter_mut().for_each(|w| w.1 += d);
    }

    /// Changes exactly when the picture may change. None: nothing to draw.
    pub fn key(&self) -> Option<u64> {
        if self.run.is_some() {
            return Some(self.now / STEP_MS);
        }
        // What lies on the floor changes slowly.
        (!self.is_quiet()).then(|| self.now / 700 * 1000 + self.prints.len() as u64)
    }

    /// Behind the pets: floor, cloud, stars.
    pub fn draw_back(&self, out: &mut [u8], w: u32, h: u32, s: f32, ground: i32) {
        let g = ground as f32;
        if let Some(p) = &self.patch {
            let left = p.dry_from.map_or(1.0, |d| 1.0 - (self.now - d) as f32 / DRY_MS as f32);
            let r = (half(p) * left.sqrt()).round();
            let rows: [(f32, f32); 3] = if p.snow { [(1.0, 0.0), (0.86, 1.0), (0.5, 2.0)] } else { [(0.9, 0.0), (1.0, 1.0), (0.7, 2.0)] };
            for (k, up) in rows {
                if p.snow && up >= 2.0 && p.full * left < 0.6 {
                    continue;
                }
                let n = (r * k) as i32;
                for i in -n..=n {
                    let col = match (p.snow, i == -n || i == n) {
                        (true, true) => (196, 212, 232),
                        (true, false) => (240, 246, 252),
                        (false, true) => (86, 130, 178),
                        (false, false) => if (i + up as i32 * 7).rem_euclid(17) < 4 && up > 0.0 { (206, 230, 248) } else { (124, 172, 214) },
                    };
                    block(out, w, h, (p.x.round() + i as f32) * s, g - (up + 1.0) * s, s, col, if p.snow { 240 } else { 190 });
                }
            }
        }
        for p in &self.prints {
            let a = ((1.0 - (self.now - p.born) as f32 / PRINT_MS as f32) * 170.0) as u32;
            let col = if p.snow { (226, 236, 246) } else { (104, 146, 188) };
            let (up, d) = (if p.near { 0.0 } else { 2.0 }, if p.right { 1.0 } else { -1.0 });
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (3.0, 0.0), (3.0, 1.0)] {
                block(out, w, h, (p.x.round() + d * dx) * s, g - (up + dy + 1.0) * s, s, col, a);
            }
        }
        let Some(r) = &self.run else { return };
        let t = (self.now - r.born) / STEP_MS * STEP_MS;
        let len = r.show.len_ms();
        // Comes and goes softly.
        let soft = (t as f32 / 1800.0).min((len.saturating_sub(t)) as f32 / 1800.0).clamp(0.0, 1.0);
        match r.show {
            Show::Rain | Show::Snow => cloud(out, w, h, r.x.round() * s, g - CLOUD_UP * s, s, r.show == Show::Rain, (soft * 235.0) as u32),
            Show::Star => star(out, w, h, r, t, s, g),
            _ => {}
        }
    }

    /// In front of the pets: what falls and flies.
    pub fn draw_front(&self, out: &mut [u8], w: u32, h: u32, s: f32, ground: i32) {
        let Some(r) = &self.run else { return };
        let g = ground as f32;
        let t = (self.now - r.born) / STEP_MS * STEP_MS;
        let len = r.show.len_ms();
        match r.show {
            Show::Rain => {
                for i in 0..24 {
                    let trip = 560 + (noise(r.seed, i) * 160.0) as u64;
                    let at = t + (noise(r.seed, i + 50) * trip as f32) as u64;
                    let n = (at / trip) as u32;
                    let began = t.saturating_sub(at % trip);
                    if began < 1500 || began + 1500 > len {
                        continue;
                    }
                    let p = (at % trip) as f32 / trip as f32;
                    let x = (r.x + (noise(r.seed ^ n, i) - 0.5) * 50.0).round() * s;
                    if p < 0.9 {
                        let up = CLOUD_UP * (1.0 - (p / 0.9).powf(1.3));
                        for (k, col) in [(1.0, (206, 232, 250)), (2.0, (120, 172, 222)), (3.0, (104, 156, 212)), (4.0, (120, 172, 222)), (5.0, (156, 200, 238))] {
                            block(out, w, h, x, g - (up + k) * s, s, col, 235);
                        }
                    } else {
                        for d in [-2.0, 2.0] {
                            block(out, w, h, x + d * s, g - 2.0 * s, s, (190, 222, 246), 210);
                        }
                    }
                }
            }
            Show::Snow => {
                for i in 0..20 {
                    let trip = 5200 + (noise(r.seed, i) * 2600.0) as u64;
                    let at = t + (noise(r.seed, i + 50) * trip as f32) as u64;
                    let n = (at / trip) as u32;
                    let began = t.saturating_sub(at % trip);
                    if began < 1500 || began + 2000 > len {
                        continue;
                    }
                    let p = (at % trip) as f32 / trip as f32;
                    let sway = ((at as f32 / 700.0) + i as f32).sin() * 5.0;
                    let x = (r.x + (noise(r.seed ^ n, i) - 0.5) * 66.0 + sway).round() * s;
                    let y = g - (CLOUD_UP * (1.0 - p)).round().max(1.0) * s;
                    block(out, w, h, x, y, s, (250, 252, 255), 240);
                    if i % 3 == 0 {
                        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                            block(out, w, h, x + dx * s, y + dy * s, s, (206, 222, 240), 220);
                        }
                    }
                }
            }
            Show::Leaves => {
                let wide = w as f32 / s;
                let many = ((wide / 55.0) as u32).clamp(8, 90);
                for i in 0..many {
                    let start = (noise(r.seed, i) * (len as f32 - 15_000.0)) as u64;
                    let fall = 6000 + (noise(r.seed, i + 40) * 2500.0) as u64;
                    if t < start || t > start + fall + 6500 {
                        continue;
                    }
                    let p = ((t - start) as f32 / fall as f32).min(1.0);
                    let a = (((t - start) as f32 / 700.0).min((start + fall + 6500 - t) as f32 / 1500.0).min(1.0) * 255.0) as u32;
                    let swing = (p * 9.0 + i as f32).sin();
                    let x = (noise(r.seed, i + 80) * wide + swing * 12.0 + p * if r.right { 40.0 } else { -40.0 }).round();
                    let up = ((TOP - 14.0) * (1.0 - p) - swing.abs() * 3.0 * (1.0 - p)).round().max(0.0);
                    leaf(out, w, h, x * s, g - (up + 1.0) * s, s, i, if p >= 1.0 { 0 } else if swing > 0.3 { 1 } else if swing < -0.3 { 2 } else { 3 }, a);
                }
            }
            Show::Fireflies => {
                for i in 0..9 {
                    let f = |k: u32| 0.5 + noise(r.seed, i * 7 + k);
                    let sec = t as f32 / 1000.0;
                    let x = r.x + (sec * 0.31 * f(1) + f(2) * 9.0).sin() * 95.0 + (sec * 0.9 * f(3)).sin() * 14.0;
                    let up = 58.0 + (sec * 0.42 * f(4) + f(5) * 9.0).sin() * 34.0 + (sec * 1.3 * f(6)).cos() * 6.0;
                    let ends = (t as f32 / 3000.0).min((len - t.min(len)) as f32 / 3000.0).min(1.0);
                    let glow = ((sec * 1.6 * f(0) + f(1) * 6.0).sin() * 1.4).clamp(0.0, 1.0) * ends;
                    if glow < 0.08 {
                        continue;
                    }
                    let (px, py) = (x.round() * s, g - up.round() * s);
                    for (dx, dy, k) in (-3i32..=4).flat_map(|dx| (-3i32..=4).map(move |dy| (dx, dy, (2 * dx - 1).pow(2) + (2 * dy - 1).pow(2)))).filter(|p| p.2 <= 50).map(|(dx, dy, d)| (dx, dy, if d <= 2 { 255.0 } else if d <= 10 { 130.0 } else if d <= 26 { 60.0 } else { 26.0 })) {
                        let col = if (0..=1).contains(&dx) && (0..=1).contains(&dy) { (250, 255, 170) } else { (214, 236, 90) };
                        block(out, w, h, px + dx as f32 * s, py + dy as f32 * s, s, col, (k * glow) as u32);
                    }
                }
            }
            Show::Star => {}
        }
    }
}

fn half(p: &Patch) -> f32 {
    if p.snow { 12.0 + 38.0 * p.full } else { 6.0 + 30.0 * p.full }
}

/// The cloud: five balls with a flat bottom, one light from above.
#[allow(clippy::too_many_arguments)]
fn cloud(out: &mut [u8], w: u32, h: u32, cx: f32, bottom: f32, s: f32, dark: bool, a: u32) {
    const BALLS: [(f32, f32, f32); 5] = [(-22.0, 7.0, 8.0), (-10.0, 12.0, 11.0), (4.0, 15.0, 13.0), (17.0, 10.0, 10.0), (27.0, 6.0, 7.0)];
    let inside = |x: f32, y: f32| y >= 0.0 && BALLS.iter().any(|(bx, by, r)| (x - bx).powi(2) + (y - by).powi(2) <= r * r);
    let (line, body, light) = if dark { ((86, 96, 122), (142, 152, 176), (182, 190, 210)) } else { ((150, 166, 194), (218, 226, 240), (246, 249, 254)) };
    for y in 0..30 {
        for x in -32..=36 {
            let (fx, fy) = (x as f32, y as f32);
            if !inside(fx, fy) {
                continue;
            }
            let edge = !inside(fx - 1.0, fy) || !inside(fx + 1.0, fy) || !inside(fx, fy + 1.0) || !inside(fx, fy - 1.0);
            let col = if edge { line } else if inside(fx - 2.0, fy + 5.0) && fy < 14.0 || fy < 4.0 { body } else { light };
            block(out, w, h, cx + fx * s, bottom - (fy + 1.0) * s, s, col, a);
        }
    }
}

const LEAF: [&[&str]; 4] = [
    &["...ooo.", ".oo###o", "o##ooo.", "ooo...."],
    &["...oo.", "..o##o", ".o##oo", "o##oo.", "ooo...", "o....."],
    &[".oo...", "o##o..", "oo##o.", ".oo##o", "...ooo", ".....o"],
    &["..o..", ".o#o.", "o##oo", "o#o#o", ".o#o.", "..o.."],
];

#[allow(clippy::too_many_arguments)]
fn leaf(out: &mut [u8], w: u32, h: u32, x: f32, y: f32, s: f32, i: u32, turn: usize, a: u32) {
    let (fill, line) = [((226, 126, 48), (150, 74, 30)), ((206, 74, 46), (128, 40, 32)), ((232, 184, 70), (158, 112, 36)), ((178, 122, 62), (108, 70, 38))][i as usize % 4];
    let rows = LEAF[turn];
    for (j, row) in rows.iter().enumerate() {
        for (k, c) in row.bytes().enumerate() {
            if c != b'.' {
                block(out, w, h, x + k as f32 * s, y - (rows.len() - 1 - j) as f32 * s, s, if c == b'#' { fill } else { line }, a);
            }
        }
    }
}

/// Crosses the sky once and leaves a tail that fades.
fn star(out: &mut [u8], w: u32, h: u32, r: &Run, t: u64, s: f32, g: f32) {
    let d = if r.right { 1.0 } else { -1.0 };
    let sec = t as f32 / 1000.0;
    let (len, flight) = (46.0, 0.9);
    let head = 260.0 * sec.min(flight);
    let dying = ((sec - flight) / 0.5).clamp(0.0, 1.0);
    for i in 0..len as i32 {
        let at = head - i as f32;
        let a = (1.0 - i as f32 / len) * (1.0 - dying) * if at < 0.0 { 0.0 } else { 1.0 };
        let (x, up) = (r.x - d * 120.0 + d * at, TOP - 12.0 - at * 0.36);
        let col = if i < 3 { (255, 255, 240) } else { (196, 216, 255) };
        block(out, w, h, x.round() * s, g - up.round() * s, s, col, (a * 255.0) as u32);
        if i == 0 {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                block(out, w, h, (x.round() + dx) * s, g - (up.round() + dy) * s, s, (255, 250, 210), (a * 200.0) as u32);
            }
        }
    }
}
