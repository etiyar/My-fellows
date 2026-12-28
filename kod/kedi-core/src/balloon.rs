//! The hot air balloon. Everything is a drawn picture (data/efektler); the envelope swells from the half full drawing to the
//! full one row by row. It exists in five sizes, cut one by one, so that it fits on every screen without being scaled. Who
//! rides in it is in `behavior/voyage.rs`.
use crate::fx::block;
use std::sync::OnceLock;

/// The drawn basket: size, height of the rim over its lower edge, where the feet of a passenger are.
pub const BASKET: (f32, f32) = (182.0, 79.0);
pub const RIM: f32 = 60.0;
pub const SEAT: f32 = 12.0;
/// The pennant over the envelope.
pub const PENNANT: f32 = 26.0;
/// The envelopes in the picture, the widest first: width of the cell, height, length of the ropes below it.
pub const SIZES: [(u32, u32, f32); 5] = [(254, 258, 66.0), (222, 225, 62.0), (190, 191, 58.0), (162, 162, 54.0), (124, 123, 50.0)];
/// Where the ropes begin: (px from the middle, over the lower edge of the basket).
const ROPES: [(f32, f32, f32); 4] = [(-86.0, 75.0, -1.0), (-66.0, 71.0, -0.45), (66.0, 71.0, 0.45), (86.0, 75.0, 1.0)];

#[derive(Clone, Debug, PartialEq)]
pub struct Balloon {
    /// The middle of the lower edge of the basket (game px).
    pub x: f32,
    pub h: f32,
    /// Leans against the wind (tangent of the angle).
    pub lean: f32,
    /// Which of the envelopes (`SIZES`), and how full it is, 0 to 1.
    pub size: usize,
    pub full: f32,
    /// The flame lights it up from below, 0 to 1.
    pub glow: f32,
    /// The size of the pet that began it.
    pub k: f32,
}

type Picture = (Vec<u8>, u32, u32);

fn picture(which: usize) -> &'static Picture {
    static P: OnceLock<[Picture; 3]> = OnceLock::new();
    &P.get_or_init(|| {
        let read = |b: &[u8]| {
            let i = image::load_from_memory(b).expect("our own picture").to_rgba8();
            let (w, h) = i.dimensions();
            (i.into_raw(), w, h)
        };
        [read(include_bytes!("../data/efektler/basket.png")), read(include_bytes!("../data/efektler/pennant.png")), read(include_bytes!("../data/efektler/envelope.png"))]
    })[which]
}

fn pixel(which: usize, x: u32, y: u32) -> [u8; 4] {
    let (px, pw, _) = picture(which);
    let i = ((y * pw + x) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

/// For each envelope, half full and full: first and last drawn px of every row.
fn edges(size: usize, full: bool) -> &'static [(f32, f32)] {
    static E: OnceLock<Vec<Vec<(f32, f32)>>> = OnceLock::new();
    &E.get_or_init(|| {
        (0..SIZES.len() * 2)
            .map(|n| {
                let ((w, h, _), x0) = (SIZES[n / 2], cell(n / 2, n % 2 == 1));
                let top = picture(2).2 - h;
                let row = |y: u32| {
                    let mut on = (0..w).filter(|x| pixel(2, x0 + x, top + y)[3] > 0);
                    on.next().map_or((1.0, 0.0), |a| (a as f32, on.next_back().unwrap_or(a) as f32))
                };
                (0..h).map(row).collect()
            })
            .collect()
    })[size * 2 + full as usize]
}

/// Where its cell begins in the picture: all the full ones, then all the half full ones.
fn cell(size: usize, full: bool) -> u32 {
    let before = |n: usize| SIZES[..n].iter().map(|s| s.0).sum::<u32>();
    before(size) + if full { 0 } else { before(SIZES.len()) }
}

impl Balloon {
    /// From the ground to the top of the pennant (px of the pet).
    pub fn tall(size: usize) -> f32 {
        RIM + SIZES[size].2 + SIZES[size].1 as f32 + PENNANT
    }

    /// The top of the pennant over the floor (px).
    pub fn top(&self) -> f32 {
        self.h + Self::tall(self.size) * self.k
    }

    /// Ropes, envelope and the inside of the basket, behind everybody. `s`: screen px per px of the picture.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_back(&self, out: &mut [u8], w: u32, h: u32, now: u64, world: f32, s: f32, ground: i32) {
        let foot = (self.x * world, ground as f32 - self.h * world);
        let (wide, high, ropes) = SIZES[self.size];
        let mouth = RIM + ropes;
        // Everything over the basket leans, in whole pixels.
        let lean = |up: f32| (self.lean * (up - RIM).max(0.0)).round();
        for (x, up, to) in ROPES {
            let to = to * (wide as f32 * 0.09).round();
            let long = (mouth - up) as i32;
            for i in 0..=long {
                let at = up + i as f32;
                let x = (x + (to - x) * i as f32 / long as f32).round() + lean(at);
                block(out, w, h, foot.0 + x * s, foot.1 - (at + 1.0) * s, s, if i % 6 < 4 { (150, 108, 70) } else { (110, 74, 52) }, 255);
            }
        }
        // Slack cloth breathes in the wind; full it stands still.
        let slack = ((1.0 - self.full) / 0.45).clamp(0.0, 1.0);
        let p = 1.0 - slack * (0.88 + 0.12 * (now as f32 / 620.0).sin());
        let (x0, top) = (cell(self.size, p >= 0.5), picture(2).2 - high);
        let (from, to, own) = (edges(self.size, false), edges(self.size, true), edges(self.size, p >= 0.5));
        let side = (self.lean.abs() * (mouth + high as f32)).ceil() as u32 + 1;
        let warm = (self.glow * 3.0).round() / 3.0;
        let size = (wide + 2 * side, high);
        let at = ((foot.0 - size.0 as f32 / 2.0 * s).round() as i32, (foot.1 - (mouth + high as f32) * s).round() as i32);
        crate::scene::blit(out, w, h, at, s, size, (0, high), 100, &|x, y| {
            let row = y as usize;
            let ((mut a, mut b), (l, r)) = ((from[row], to[row]), own[row]);
            // The half full one is a little lower: over it there is nothing to swell from.
            (a, b) = if a.0 > a.1 { (b, b) } else if b.0 > b.1 { (a, a) } else { (a, b) };
            let (a, b) = ((a.0 + (b.0 - a.0) * p).round(), (a.1 + (b.1 - a.1) * p).round());
            let x = x as f32 - side as f32 - lean(mouth + (high - y) as f32);
            if l > r || a > b || x < a || x > b {
                return [0; 4];
            }
            let c = pixel(2, x0 + (l + (x - a) * (r - l) / (b - a).max(1.0)).round() as u32, top + y);
            // The flame shines through the cloth from below, in steps.
            let light = 100 + (warm * (1.0 - ((high - y) as f32 / high as f32 * 10.0).floor() * 0.17).max(0.0) * 26.0) as u32;
            let lit = |v: u8| (v as u32 * light / 100).min(255) as u8;
            [lit(c[0]), lit(c[1]), lit(c[2]), c[3]]
        });
        // The pennant on the top flutters in the wind of the way.
        let (pw, ph) = (picture(1).1, picture(1).2);
        let tip = mouth + high as f32 - 3.0 - slack * 3.0;
        let at = ((foot.0 + (14.0 + lean(tip) - pw as f32 / 2.0) * s).round() as i32, (foot.1 - (tip + ph as f32) * s).round() as i32);
        crate::scene::blit(out, w, h, at, s, (pw, ph), (0, ph), 100, &|x, y| {
            let wave = if x < 4 { 0 } else { ((now as f32 / 130.0 - x as f32 / 5.0).sin() * (x as f32 / 14.0).min(1.6)).round() as i32 };
            let y = y as i32 - wave;
            if y < 0 || y >= ph as i32 { [0; 4] } else { pixel(1, x, y as u32) }
        });
        self.basket(out, w, h, world, s, ground, 0);
    }

    /// The front of the basket: it hides whoever sits in it up to the rim.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_front(&self, out: &mut [u8], w: u32, h: u32, world: f32, s: f32, ground: i32) {
        self.basket(out, w, h, world, s, ground, 1);
    }

    /// The picture holds the whole basket and, beside it, its front alone.
    #[allow(clippy::too_many_arguments)]
    fn basket(&self, out: &mut [u8], w: u32, h: u32, world: f32, s: f32, ground: i32, half: u32) {
        let (bw, bh) = (BASKET.0 as u32, BASKET.1 as u32);
        let at = ((self.x * world - BASKET.0 / 2.0 * s).round() as i32, (ground as f32 - self.h * world - BASKET.1 * s).round() as i32);
        crate::scene::blit(out, w, h, at, s, (bw, bh), (0, bh), 100, &|x, y| pixel(0, x + half * bw, y));
    }

    pub fn key(&self, now: u64, world: f32) -> u64 {
        let p = |v: f32| (v * world).round() as i64 as u64;
        p(self.x) ^ p(self.h) << 20 ^ ((self.lean * 200.0) as i64 as u64) << 40 ^ ((self.glow * 8.0) as u64) << 52 ^ now / 130 ^ ((self.full * 40.0) as u64) << 58
    }
}
