//! The festive mode for the turn of the year: a little snow and a string of lights along the floor, a tree with presents at
//! the end of the room, snowfall now and then, hats for pets that sit or sleep, and fireworks with the number of the new
//! year at midnight. One switch, off by default. Like `ambient.rs` everything is a function of the time, so a still room
//! costs one picture per twinkle. The behaviour of the pets does not depend on it.
//! The pictures (data/efektler/festive.png) are made by `scene_pack.py festive`; `hat` in `kedi.json` says where a head is.
use crate::behavior::Cat;
use crate::fx::block;
use crate::pack::Facing;
use crate::rng::Rng;
use std::sync::OnceLock;

const STEP_MS: u64 = 70;
const TWINKLE_MS: u64 = 1400;
/// Minutes between two snowfalls, and how long one lasts.
const GAP_MIN: (f32, f32) = (5.0, 11.0);
const SNOW_MS: u64 = 45_000;
const FALL_MS: u64 = 6_500;
/// The short show after the switch is turned on, and the long one at midnight.
const HELLO_MS: u64 = 9_000;
const NEW_YEAR_MS: u64 = 90_000;
/// The show that the person starts with the button.
const PARTY_MS: u64 = 30_000;
/// Between two rockets.
const ROCKET_MS: u64 = 420;
/// Whoever wakes the screen in the first hour of the year still gets the show.
const LATE_MIN: u16 = 60;
/// Room over the floor (game px): the tree, and the sky of the fireworks.
const TOP: f32 = 140.0;
const SKY: f32 = 214.0;
/// A pet has to stay for a moment before the hat drops onto its head.
const HAT_WAIT_MS: u64 = 450;
const HAT_DROP: [f32; 4] = [9.0, 5.0, 2.0, 0.0];

/// Fire melts the snow this fast; the floor stays bare for a while, then new snow falls on it.
const MELT_MS: f32 = 900.0;
const BARE_MS: u64 = 4_500;
const REFILL_MS: f32 = 13_000.0;
/// Half the width of a melted place: under a flame on the floor (px of the pet).
const FLAME_R: f32 = 17.0;
/// The place under a pet that has warmed the floor around itself.
const BED_R: f32 = 62.0;
const MOST_BARE: usize = 40;

const CELL_W: u32 = 96;
const CELL_H: u32 = 140;
const TREE: u32 = 0;
const HAT_SIT: u32 = 4;
const HAT_SLEEP: u32 = 5;
/// (cell, px from the tree). The last one stands in front.
const PRESENTS: [(u32, f32); 3] = [(2, -30.0), (1, -74.0), (3, 18.0)];
/// Lamps in the tree, in the pixels of its cell.
const LAMPS: [(f32, f32); 13] = [
    (41.0, 46.0), (55.0, 50.0), (35.0, 66.0), (52.0, 62.0), (63.0, 72.0), (28.0, 82.0), (45.0, 87.0),
    (59.0, 92.0), (72.0, 99.0), (19.0, 105.0), (35.0, 104.0), (52.0, 105.0), (68.0, 112.0),
];
type Rgb = (u8, u8, u8);
const COLOURS: [Rgb; 4] = [(255, 92, 84), (255, 214, 92), (108, 226, 128), (112, 186, 255)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Show {
    born: u64,
    len: u64,
    seed: u32,
    /// The number of the new year, only at midnight.
    year: Option<u16>,
}

/// A place where fire has melted the snow.
#[derive(Clone, Debug)]
struct Bare {
    x: f32,
    r: f32,
    /// 0: all snow, 1: none.
    gone: f32,
    hot_at: u64,
}

impl Bare {
    /// In steps, so that the picture changes only now and then.
    fn step(&self) -> f32 {
        (self.gone * 8.0).ceil() / 8.0
    }
}

#[derive(Clone, Debug)]
pub struct Festive {
    on: bool,
    now: u64,
    /// Where objects may stand; the tree is at the right end.
    range: (f32, f32),
    next_ms: i64,
    /// (began, lasts)
    snow: Option<(u64, u64)>,
    show: Option<Show>,
    hello: bool,
    celebrated: Option<u16>,
    /// Year and month, as the shell said last.
    today: Option<(u16, u8)>,
    /// Who sits or sleeps since when.
    heads: Vec<(String, u64)>,
    bare: Vec<Bare>,
    rng: Rng,
}

impl Default for Festive {
    fn default() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_millis() as u64);
        Festive { on: false, now: 0, range: (0.0, 0.0), next_ms: 20_000, snow: None, show: None, hello: false, celebrated: None, today: None, heads: Vec::new(), bare: Vec::new(), rng: Rng::new(seed | 1) }
    }
}

fn noise(seed: u32, i: u32) -> f32 {
    let mut h = seed ^ i.wrapping_mul(0x9E37_79B9);
    h = (h ^ (h >> 16)).wrapping_mul(0x45D9_F3B);
    h = (h ^ (h >> 16)).wrapping_mul(0x45D9_F3B);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65_536.0
}

fn sheet() -> Option<&'static image::RgbaImage> {
    static S: OnceLock<Option<image::RgbaImage>> = OnceLock::new();
    S.get_or_init(|| image::load_from_memory(include_bytes!("../data/efektler/festive.png")).ok().map(|i| i.to_rgba8())).as_ref()
}

/// The frames of one rocket, each once decoded.
fn rocket(i: u32) -> Option<&'static (Vec<u8>, u32, u32)> {
    static S: OnceLock<Vec<(Vec<u8>, u32, u32)>> = OnceLock::new();
    let kind = crate::sprite_efekt::FIREWORK;
    S.get_or_init(|| (0..crate::sprite_efekt::def(kind).map_or(0, |d| d.frames)).filter_map(|i| crate::sprite_efekt::frame(kind, i, 1)).collect()).get(i as usize)
}

/// One cell of the sheet with its bottom middle at (cx, bottom), `s` screen px per picture px.
#[allow(clippy::too_many_arguments)]
fn cell(out: &mut [u8], w: u32, h: u32, index: u32, cx: f32, bottom: f32, s: f32, mirror: bool, percent: u32) {
    let Some(sheet) = sheet() else { return };
    let (dw, dh) = ((CELL_W as f32 * s).round() as i32, (CELL_H as f32 * s).round() as i32);
    let (x0, y0) = ((cx - dw as f32 / 2.0).round() as i32, bottom.round() as i32 - dh);
    for dy in (-y0).max(0)..dh.min(h as i32 - y0) {
        let sy = (((dy as f32 + 0.5) / s) as u32).min(CELL_H - 1);
        for dx in (-x0).max(0)..dw.min(w as i32 - x0) {
            let sx = (((dx as f32 + 0.5) / s) as u32).min(CELL_W - 1);
            let p = sheet.get_pixel(index * CELL_W + if mirror { CELL_W - 1 - sx } else { sx }, sy).0;
            let a = p[3] as u32 * percent / 100;
            if a > 0 {
                put(out, ((y0 + dy) as u32 * w + (x0 + dx) as u32) as usize, (p[0], p[1], p[2]), a);
            }
        }
    }
}

fn put(out: &mut [u8], pixel: usize, (r, g, b): Rgb, a: u32) {
    let o = pixel * 4;
    for (i, v) in [b, g, r].into_iter().enumerate() {
        out[o + i] = (v as u32 * a / 255 + out[o + i] as u32 * (255 - a) / 255) as u8;
    }
    out[o + 3] = (a + out[o + 3] as u32 * (255 - a) / 255) as u8;
}

/// A lamp of 2 by 2 pixels, light in one corner, with a soft glow while it is lit. (x, y): its upper left pixel.
#[allow(clippy::too_many_arguments)]
fn lamp(out: &mut [u8], w: u32, h: u32, x: f32, y: f32, s: f32, col: Rgb, lit: bool) {
    if lit {
        for (dx, dy) in (-2i32..=3).flat_map(|dx| (-2i32..=3).map(move |dy| (dx, dy))) {
            let far = (2 * dx - 1).pow(2) + (2 * dy - 1).pow(2);
            if far > 2 && far <= 26 {
                block(out, w, h, x + dx as f32 * s, y + dy as f32 * s, s, col, if far <= 10 { 110 } else { 48 });
            }
        }
    }
    let body = if lit { col } else { (col.0 / 2, col.1 / 2, col.2 / 2) };
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let light = lit && (dx, dy) == (0, 0);
        block(out, w, h, x + dx as f32 * s, y + dy as f32 * s, s, if light { (255, 253, 232) } else { body }, 255);
    }
}

impl Festive {
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// `lo`, `hi`: where objects may stand (game px).
    pub fn set_on(&mut self, on: bool, lo: f32, hi: f32) {
        self.range = (lo, hi);
        if !on {
            (self.snow, self.show) = (None, None);
            self.heads.clear();
            self.bare.clear();
        }
        self.on = on;
        if on && std::mem::take(&mut self.hello) {
            self.start(HELLO_MS, None);
        }
    }

    /// The person has just turned it on: a short show, so that something happens at once.
    pub fn greet(&mut self) {
        self.hello = true;
    }

    fn start(&mut self, len: u64, year: Option<u16>) {
        self.show = Some(Show { born: self.now, len, seed: self.rng.range_u32(1, u32::MAX - 1), year });
        self.snow = Some((self.now, len.max(SNOW_MS / 2)));
    }

    /// Local date and minute of the day, from the shell. The first minutes of a year start the show once.
    pub fn set_date(&mut self, year: u16, month: u8, day: u8, minute: u16) {
        self.today = Some((year, month));
        if self.on && (month, day) == (1, 1) && minute < LATE_MIN && self.celebrated != Some(year) {
            self.celebrated = Some(year);
            self.start(NEW_YEAR_MS, Some(year));
        }
    }

    /// "Celebrate now": the midnight show, shorter and on any day. The number is the new year that comes, or that has just begun.
    pub fn celebrate(&mut self) {
        if self.on {
            self.start(PARTY_MS, self.today.map(|(y, m)| if m >= 7 { y + 1 } else { y }));
        }
    }

    pub fn celebrating(&self) -> bool {
        self.show.is_some()
    }

    /// The number over the room, while a show with one is on.
    pub fn year_shown(&self) -> Option<u16> {
        self.show?.year
    }

    /// Room it needs over the floor (game px).
    pub fn top(&self) -> f32 {
        match (self.on, self.show) {
            (false, _) => 0.0,
            (_, None) => TOP,
            _ => SKY,
        }
    }

    /// The tallest it ever gets, for a window that is made once.
    pub fn tallest() -> f32 {
        SKY
    }

    pub fn update(&mut self, dt_ms: u32, cats: &[Cat]) {
        if !self.on {
            return;
        }
        self.now += dt_ms as u64;
        let now = self.now;
        self.next_ms -= dt_ms as i64;
        if self.next_ms <= 0 {
            self.next_ms = ((GAP_MIN.0 + (GAP_MIN.1 - GAP_MIN.0) * self.rng.next_f32()) * 60_000.0) as i64;
            self.snow.get_or_insert((now, SNOW_MS));
        }
        if self.snow.is_some_and(|(born, len)| now - born >= len) {
            self.snow = None;
        }
        if self.show.is_some_and(|s| now - s.born >= s.len) {
            self.show = None;
        }
        self.thaw(dt_ms, cats);
        self.heads.retain(|(name, _)| cats.iter().any(|c| c.name == *name && wears(c).is_some()));
        for c in cats.iter().filter(|c| wears(c).is_some()) {
            if !self.heads.iter().any(|h| h.0 == c.name) {
                self.heads.push((c.name.clone(), now));
            }
        }
    }

    /// Fire on the floor melts the snow; later new snow covers the place again.
    fn thaw(&mut self, dt_ms: u32, cats: &[Cat]) {
        let now = self.now;
        for c in cats.iter().filter(|c| c.is_active() && c.ledge().is_none()) {
            let k = c.size_ratio().max(0.1);
            for y in c.yangin().yamalar.iter().filter(|y| c.now_ms() < y.dogum + y.omur) {
                self.heat(y.x, FLAME_R * k);
            }
            if let Some((x, half)) = c.burning_floor() {
                self.heat(x, half);
            }
        }
        // A place that somebody has warmed for the night stays free, without steam, until the sleeper gets up.
        for c in cats.iter().filter(|c| c.keeps_warm() && c.ledge().is_none()) {
            let k = c.size_ratio().max(0.1);
            if c.clip_name().starts_with("sleep") {
                let near = |b: &&mut Bare| (b.x - c.x).abs() < BED_R * k && now - b.hot_at > 1600;
                self.bare.iter_mut().filter(near).for_each(|b| b.hot_at = now - 1600);
            } else if self.bare.iter().any(|b| (b.x - c.x).abs() < 110.0 * k) {
                self.heat(c.x, BED_R * k);
            }
        }
        for b in &mut self.bare {
            if now - b.hot_at < 1000 {
                b.gone = (b.gone + dt_ms as f32 / MELT_MS).min(1.0);
            } else if now - b.hot_at > BARE_MS {
                b.gone -= dt_ms as f32 / REFILL_MS;
            }
        }
        self.bare.retain(|b| b.gone > 0.0);
    }

    fn heat(&mut self, x: f32, r: f32) {
        let now = self.now;
        if let Some(b) = self.bare.iter_mut().find(|b| (b.x - x).abs() < 8.0) {
            b.hot_at = now;
            b.r = b.r.max(r);
        } else {
            if self.bare.len() >= MOST_BARE {
                self.bare.remove(0);
            }
            self.bare.push(Bare { x, r, gone: 0.01, hot_at: now });
        }
    }

    /// How much of the snow at `x` is gone, 0 to 1.
    fn gone_at(&self, x: f32) -> f32 {
        self.bare.iter().map(|b| ((b.r - (x - b.x).abs()) / 6.0).clamp(0.0, 1.0) * b.step()).fold(0.0, f32::max)
    }

    pub fn scale_x(&mut self, k: f32) {
        self.bare.iter_mut().for_each(|b| b.x *= k);
        self.range = (self.range.0 * k, self.range.1 * k);
    }

    pub fn shift_x(&mut self, d: f32) {
        self.bare.iter_mut().for_each(|b| b.x += d);
        self.range = (self.range.0 + d, self.range.1 + d);
    }

    /// Changes exactly when the picture may change.
    pub fn key(&self) -> Option<(u64, u64)> {
        self.on.then(|| {
            // New snow falls on a melted place, and steam rises from a hot one.
            let busy = |b: &Bare| self.now - b.hot_at < 1500 || self.now - b.hot_at > BARE_MS;
            let moving = self.snow.is_some() || self.show.is_some() || self.bare.iter().any(busy);
            let hats = self.heads.iter().fold(0u64, |k, h| k * 7 + self.drop_step(h.1).map_or(0, |d| d as u64 + 1));
            (if moving { self.now / STEP_MS } else { u64::MAX - self.now / TWINKLE_MS }, hats)
        })
    }

    fn drop_step(&self, since: u64) -> Option<usize> {
        let t = (self.now - since).checked_sub(HAT_WAIT_MS)?;
        Some(((t / STEP_MS) as usize).min(HAT_DROP.len() - 1))
    }

    fn tree_x(&self) -> f32 {
        // Close to the edge, but whole.
        self.range.1 + 6.0
    }

    /// Behind the pets: the floor, the tree and the fireworks.
    pub fn draw_back(&self, out: &mut [u8], w: u32, h: u32, s: f32, ground: i32) {
        if !self.on {
            return;
        }
        let g = ground as f32;
        self.fireworks(out, w, h, s, g);
        let beat = self.now / TWINKLE_MS;
        // Snow on the floor: an uneven edge, deeper towards the tree.
        let wide = (w as f32 / s).ceil() as u32;
        let tree = self.tree_x();
        let snow = |i: f32| {
            let wave = (i * 0.045).sin() + (i * 0.017 + 1.0).sin();
            (4.6 + wave * 1.1 + 3.0 * (1.0 - (i - tree).abs() / 70.0).max(0.0)).round().max(1.0)
        };
        let deep = |i: f32| (snow(i) * (1.0 - self.gone_at(i))).round();
        for i in 0..wide {
            let up = deep(i as f32);
            if up < 1.0 {
                // The wet floor under it.
                block(out, w, h, i as f32 * s, g - s, s, if i % 9 < 2 { (206, 230, 248) } else { (112, 158, 200) }, 170);
            }
            for k in 0..up as u32 {
                let top = k + 1 == up as u32;
                let col = if top { (252, 254, 255) } else { (224, 234, 246) };
                block(out, w, h, i as f32 * s, g - (k as f32 + 1.0) * s, s, col, if top { 245 } else { 235 });
            }
        }
        // The string of lights hangs loosely over the snow.
        let mut n = 0;
        for i in 0..wide {
            let p = (i % 28) as f32 / 28.0;
            let up = deep(i as f32) + 2.0 + (3.4 * (2.0 * p - 1.0).powi(2)).round();
            block(out, w, h, i as f32 * s, g - (up + 1.0) * s, s, (44, 74, 58), 220);
            if i % 14 == 7 {
                lamp(out, w, h, i as f32 * s, g - up * s, s, COLOURS[n % 4], (beat + n as u64) % 3 != 0);
                n += 1;
            }
        }
        let tx = tree * s;
        cell(out, w, h, TREE, tx, g, s, false, 100);
        let (x0, y0) = ((tx - CELL_W as f32 * s / 2.0).round(), g - CELL_H as f32 * s);
        for (i, (x, y)) in LAMPS.into_iter().enumerate() {
            if (beat + i as u64) % 3 != 0 {
                lamp(out, w, h, x0 + x * s, y0 + y * s, s, COLOURS[(i * 3 + 1) % 4], true);
            }
        }
        // The star shines every other beat.
        if beat % 2 == 0 {
            for (dx, dy) in [(0, -11), (-10, 0), (10, 0), (0, -12), (-11, 0), (11, 0), (-7, -7), (7, -7)] {
                block(out, w, h, x0 + (47 + dx) as f32 * s, y0 + (17 + dy) as f32 * s, s, (255, 240, 170), 190);
            }
        }
        for (index, dx) in PRESENTS {
            cell(out, w, h, index, tx + dx * s, g, s, false, 100);
        }
    }

    /// Steam over a hot place, and the snow that covers a melted one again.
    fn over_bare(&self, out: &mut [u8], w: u32, h: u32, s: f32, g: f32) {
        let t = self.now / STEP_MS * STEP_MS;
        for (n, b) in self.bare.iter().enumerate() {
            let since = t.saturating_sub(b.hot_at);
            let seed = b.x.round() as i32 as u32 ^ 77;
            for i in 0..9u32 {
                if since < 1500 {
                    let p = ((t + i as u64 * 260) % 1500) as f32 / 1500.0;
                    let x = b.x + (noise(seed, i) - 0.5) * b.r * 1.4 + (p * 6.0 + i as f32).sin() * 2.0;
                    let a = ((1.0 - p) * 110.0 * b.gone * (1.0 - since as f32 / 1500.0)) as u32;
                    for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        block(out, w, h, (x.round() + dx) * s, g - ((4.0 + p * 26.0).round() + dy) * s, s, (236, 242, 250), a);
                    }
                } else if since > BARE_MS {
                    let trip = 2400 + (noise(seed, i) * 900.0) as u64;
                    let at = since - BARE_MS + i as u64 * 410;
                    let p = (at % trip) as f32 / trip as f32;
                    let place = noise(seed ^ (at / trip) as u32, i + n as u32 * 9) - 0.5;
                    let x = b.x + place * b.r * 1.9 + (at as f32 / 600.0 + i as f32).sin() * 3.0;
                    let a = ((p * 6.0).min(1.0) * 240.0) as u32;
                    block(out, w, h, x.round() * s, g - (70.0 * (1.0 - p) + 2.0).round() * s, s, (252, 254, 255), a);
                    if i % 3 == 0 {
                        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                            block(out, w, h, (x.round() + dx) * s, g - ((70.0 * (1.0 - p) + 2.0).round() - dy) * s, s, (208, 224, 242), a * 9 / 10);
                        }
                    }
                }
            }
        }
    }

    /// In front of the pets: the falling snow.
    pub fn draw_front(&self, out: &mut [u8], w: u32, h: u32, s: f32, ground: i32) {
        if self.on {
            self.over_bare(out, w, h, s, ground as f32);
        }
        let Some((born, len)) = self.snow.filter(|_| self.on) else { return };
        let t = (self.now - born) / STEP_MS * STEP_MS;
        let wide = w as f32 / s;
        for i in 0..(wide / 11.0) as u32 {
            let trip = FALL_MS + (noise(5, i) * 3000.0) as u64;
            // Every flake starts at its own time, and none starts that would not land.
            let Some(at) = t.checked_sub((noise(9, i) * trip as f32) as u64) else { continue };
            let n = (at / trip) as u32;
            let began = t - at % trip;
            if began + trip > len {
                continue;
            }
            let p = (at % trip) as f32 / trip as f32;
            let sway = (at as f32 / 800.0 + i as f32).sin() * 5.0;
            let x = (noise(31 + n, i) * wide + sway).round() * s;
            let y = ground as f32 - ((TOP - 6.0) * (1.0 - p) + 3.0).round() * s;
            let a = ((p * 9.0).min(1.0) * 240.0) as u32;
            block(out, w, h, x, y, s, (252, 254, 255), a);
            if i % 3 == 0 {
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    block(out, w, h, x + dx * s, y + dy * s, s, (208, 224, 242), a * 9 / 10);
                }
            }
        }
    }

    fn fireworks(&self, out: &mut [u8], w: u32, h: u32, s: f32, g: f32) {
        let Some(show) = self.show else { return };
        let t = self.now - show.born;
        let Some(d) = crate::sprite_efekt::def(crate::sprite_efekt::FIREWORK) else { return };
        let (lo, hi) = self.range;
        let flight = d.duration_ms() as u64;
        for n in (t / ROCKET_MS).saturating_sub(flight / ROCKET_MS + 1)..=t / ROCKET_MS {
            let start = n * ROCKET_MS;
            if t < start || t - start >= flight || start + flight > show.len {
                continue;
            }
            let Some((px, fw, fh)) = rocket(((t - start) / d.frame_ms as u64) as u32) else { continue };
            let x = lo + (hi - lo) * noise(show.seed, n as u32 * 2);
            let up = (30.0 + noise(show.seed, n as u32 * 2 + 1) * (SKY - 30.0 - *fh as f32)).round();
            let (x0, y0) = ((x.round() - (*fw / 2) as f32) * s, g - (up + *fh as f32) * s);
            for (i, p) in px.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 0) {
                block(out, w, h, x0 + (i as u32 % fw) as f32 * s, y0 + (i as u32 / fw) as f32 * s, s, (p[0], p[1], p[2]), p[3] as u32);
            }
        }
        if let Some(year) = show.year {
            self.number(out, w, h, &year.to_string(), t, show.len, s, g);
        }
    }

    /// The new year in golden lamps over the middle of the room.
    #[allow(clippy::too_many_arguments)]
    fn number(&self, out: &mut [u8], w: u32, h: u32, text: &str, t: u64, len: u64, s: f32, g: f32) {
        const BIG: f32 = 4.0;
        let a = ((t as f32 / 900.0).min((len - t.min(len)) as f32 / 1500.0).min(1.0) * 255.0) as u32;
        let left = (self.range.0 + self.range.1) / 2.0 - text.len() as f32 * 6.0 * BIG / 2.0;
        let top = 172.0;
        let spots: Vec<(f32, f32, usize)> = text
            .chars()
            .enumerate()
            .flat_map(|(n, c)| {
                let rows = crate::font::glyph(c);
                (0..crate::font::CELL_H as usize).flat_map(move |j| (0..5usize).filter(move |i| rows[j] >> (4 - i) & 1 == 1).map(move |i| (n * 6 + i, j)))
            })
            .map(|(i, j)| ((left + i as f32 * BIG).round(), top - j as f32 * BIG, i * 5 + j * 3))
            .collect();
        for (x, up, _) in &spots {
            block(out, w, h, (x - 1.0) * s, g - (up + 1.0) * s, (BIG + 2.0) * s, (74, 38, 34), a);
        }
        let shine = (t / 210) as usize;
        for (x, up, i) in &spots {
            let col = if (i + 40 - shine % 40) % 40 < 4 { (255, 252, 224) } else { (252, 200, 78) };
            block(out, w, h, x * s, g - up * s, BIG * s, col, a);
            block(out, w, h, x * s, g - up * s, s, (255, 240, 176), a);
        }
    }

    /// The hat of `c`, right after the pet was drawn. (x0, y0): corner of its frame, `s`: screen px per px of the pet.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_hat(&self, out: &mut [u8], w: u32, h: u32, c: &Cat, (x0, y0): (i32, i32), s: f32) {
        if !self.on {
            return;
        }
        let Some(step) = self.heads.iter().find(|h| h.0 == c.name).and_then(|h| self.drop_step(h.1)) else { return };
        let (Some((dx, up, mirror)), Some(clip)) = (wears(c), c.current_clip()) else { return };
        let k = s * c.pack.hat.as_ref().map_or(1.0, |h| h.size);
        let x = x0 as f32 + (clip.frame_w as f32 / 2.0 + dx) * s;
        let y = y0 as f32 + (clip.ground_y as f32 - up) * s - HAT_DROP[step] * k;
        if up < 0.0 {
            return; // its head is out of sight
        }
        let asleep = curled(c, clip);
        cell(out, w, h, if asleep { HAT_SLEEP } else { HAT_SIT }, x, y, k, mirror, if step == 0 { 70 } else { 100 });
    }
}

/// The head lies down: the hat for sleepers. While it lies down that is the second half of the clip.
fn curled(c: &Cat, clip: &crate::pack::Clip) -> bool {
    let n = &clip.name;
    !n.contains("_head") && (n.starts_with("sleep_") || n.starts_with("sleepin") && c.frame_index() * 2 >= clip.frame_count)
}

/// Where the hat sits in the frame that is on the screen: (px right of the middle, px over the ground, mirrored).
fn wears(c: &Cat) -> Option<(f32, f32, bool)> {
    if !c.is_active() || c.is_hidden() || c.tilt().is_some() {
        return None;
    }
    let (hat, clip) = (c.pack.hat.as_ref()?, c.current_clip()?);
    let at = hat.clips.get(&clip.name)?;
    let [dx, up] = *at.get(c.frame_index() as usize).or(at.last())?;
    let asleep = curled(c, clip);
    let name = if asleep { clip.name.replacen("sleepin", "sleep", 1) } else { clip.name.clone() };
    let mirror = hat.mirror.contains(&name) || (clip.facing == Facing::Left && asleep);
    Some((dx, up, mirror))
}
