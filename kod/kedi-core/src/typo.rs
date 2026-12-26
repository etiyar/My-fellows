//! Text and shapes for the windows of the app (settings, tray menu): smooth at any scale. The pets keep their pixels.
use crate::pet::Thumb;
use fontdue::{Font, FontSettings, Metrics};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Regular,
    Bold,
}

/// Inter (SIL Open Font License, `data/font/OFL.txt`), cut down to the letters of the languages of the app.
fn font(f: Face) -> &'static Font {
    static FONTS: OnceLock<[Font; 2]> = OnceLock::new();
    let load = |b: &[u8]| Font::from_bytes(b, FontSettings { scale: 32.0, ..FontSettings::default() }).expect("built-in font");
    let all = FONTS.get_or_init(|| [load(include_bytes!("../data/font/Inter-Regular.ttf")), load(include_bytes!("../data/font/Inter-SemiBold.ttf"))]);
    &all[(f == Face::Bold) as usize]
}

/// Is there a drawing for this letter?
pub fn has(c: char) -> bool {
    font(Face::Regular).lookup_glyph_index(c) != 0 && font(Face::Bold).lookup_glyph_index(c) != 0
}

pub fn width(s: &str, size: f32, face: Face) -> f32 {
    s.chars().map(|c| font(face).metrics(c, size).advance_width).sum()
}

/// Cuts the text so that it fits, with three dots at the end.
pub fn fit(s: &str, size: f32, face: Face, most: f32) -> String {
    if width(s, size, face) <= most {
        return s.to_string();
    }
    let mut out = s.to_string();
    while out.pop().is_some() {
        let short = format!("{}…", out.trim_end());
        if width(&short, size, face) <= most {
            return short;
        }
    }
    String::new()
}

/// Lines no wider than `most`. A word that is too long is broken.
pub fn wrap(s: &str, size: f32, face: Face, most: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if width(&longer, size, face) <= most {
            line = longer;
            continue;
        }
        if !line.is_empty() {
            out.push(std::mem::take(&mut line));
        }
        for c in word.chars() {
            if width(&format!("{line}{c}"), size, face) > most && !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            line.push(c);
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

pub type Rgb = (u8, u8, u8);

type Glyph = (Metrics, Vec<u8>);
thread_local! {
    static GLYPHS: RefCell<HashMap<(char, u32, Face), Glyph>> = RefCell::new(HashMap::new());
}

/// An opaque BGRA picture. Everything is given in units and drawn `s` times as big.
#[derive(Clone, Default)]
pub struct Canvas {
    pub buf: Vec<u8>,
    pub w: i32,
    pub h: i32,
    s: f32,
    /// Rows (px) that may be drawn on.
    clip: (i32, i32),
}

impl Canvas {
    pub fn start(&mut self, w: f32, h: f32, s: f32, back: Rgb) {
        (self.w, self.h, self.s) = ((w * s).round() as i32, (h * s).round() as i32, s);
        self.buf.resize((self.w * self.h * 4) as usize, 255);
        self.clip = (0, self.h);
        for p in self.buf.chunks_exact_mut(4) {
            p.copy_from_slice(&[back.2, back.1, back.0, 255]);
        }
    }

    /// Only between these heights from now on.
    pub fn clip(&mut self, top: f32, bottom: f32) {
        self.clip = (((top * self.s).round() as i32).max(0), ((bottom * self.s).round() as i32).min(self.h));
    }

    fn put(&mut self, x: i32, y: i32, c: Rgb, a: u32) {
        if x < 0 || x >= self.w || y < self.clip.0 || y >= self.clip.1 || a == 0 {
            return;
        }
        let o = ((y * self.w + x) * 4) as usize;
        for (i, c) in [c.2, c.1, c.0].into_iter().enumerate() {
            let old = self.buf[o + i] as u32;
            self.buf[o + i] = ((c as u32 * a + old * (255 - a) + 127) / 255) as u8;
        }
    }

    /// A box with round corners and smooth edges.
    pub fn round(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgb) {
        let (x, y, w, h) = ((x * self.s).round(), (y * self.s).round(), (w * self.s).round(), (h * self.s).round());
        let r = (r * self.s).min(w / 2.0).min(h / 2.0).max(0.0);
        for py in (y as i32).max(self.clip.0)..((y + h) as i32).min(self.clip.1) {
            let fy = py as f32 + 0.5 - y;
            let dy = (r - fy).max(fy - (h - r)).max(0.0);
            // How far the straight part of this row is away from the side.
            let cut = if dy > 0.0 { (r - (r * r - dy * dy).max(0.0).sqrt()).ceil() as i32 + 1 } else { 0 };
            let (a, b) = (x as i32, (x + w) as i32);
            for px in a..b {
                if px - a >= cut && b - 1 - px >= cut {
                    self.put(px, py, c, 255);
                    continue;
                }
                let fx = px as f32 + 0.5 - x;
                let dx = (r - fx).max(fx - (w - r)).max(0.0);
                let inside = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
                self.put(px, py, c, (inside * 255.0) as u32);
            }
        }
    }

    /// The same with a thin line around it.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, line: Rgb, fill: Rgb, thick: f32) {
        self.round(x, y, w, h, r, line);
        let t = (thick * self.s).round().max(1.0) / self.s;
        self.round(x + t, y + t, w - 2.0 * t, h - 2.0 * t, (r - t).max(0.0), fill);
    }

    /// A thick line with round ends.
    pub fn stroke(&mut self, (x0, y0): (f32, f32), (x1, y1): (f32, f32), thick: f32, c: Rgb) {
        let s = self.s;
        let (x0, y0, x1, y1, r) = (x0 * s, y0 * s, x1 * s, y1 * s, thick * s / 2.0);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = (dx * dx + dy * dy).max(1e-6);
        for py in (y0.min(y1) - r - 1.0) as i32..=(y0.max(y1) + r + 1.0) as i32 {
            for px in (x0.min(x1) - r - 1.0) as i32..=(x0.max(x1) + r + 1.0) as i32 {
                let (fx, fy) = (px as f32 + 0.5 - x0, py as f32 + 0.5 - y0);
                let t = ((fx * dx + fy * dy) / len).clamp(0.0, 1.0);
                let d = ((fx - t * dx).powi(2) + (fy - t * dy).powi(2)).sqrt();
                self.put(px, py, c, ((r - d + 0.5).clamp(0.0, 1.0) * 255.0) as u32);
            }
        }
    }

    /// One pixel of a pet or an icon, `size` units big.
    pub fn pixel(&mut self, x: f32, y: f32, size: f32, c: Rgb) {
        let (x0, y0) = ((x * self.s).round() as i32, (y * self.s).round() as i32);
        let (x1, y1) = (((x + size) * self.s).round() as i32, ((y + size) * self.s).round() as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.put(px, py, c, 255);
            }
        }
    }

    /// A picture (RGBA) in the given box. Every pixel of the window takes the mean of what lies under it, so that pixel art
    /// stays even at any scale. `mix` may change the colours.
    pub fn image(&mut self, t: &Thumb, (x, y, w, h): (f32, f32, f32, f32), mix: impl Fn(Rgb) -> Rgb) {
        let (left, top) = ((x * self.s).round() as i32, (y * self.s).round() as i32);
        let (dw, dh) = (((w * self.s).round() as i32).max(1), ((h * self.s).round() as i32).max(1));
        let (kx, ky) = (t.w as f32 / dw as f32, t.h as f32 / dh as f32);
        // How much of source cell `i` lies between `a` and `b`.
        let part = |i: u32, a: f32, b: f32| (b.min(i as f32 + 1.0) - a.max(i as f32)).max(0.0);
        for py in 0..dh {
            let (y0, y1) = (py as f32 * ky, (py + 1) as f32 * ky);
            for px in 0..dw {
                let (x0, x1) = (px as f32 * kx, (px + 1) as f32 * kx);
                let (mut sum, mut a) = ([0f32; 3], 0f32);
                for sy in y0 as u32..(y1.ceil() as u32).min(t.h) {
                    for sx in x0 as u32..(x1.ceil() as u32).min(t.w) {
                        let o = ((sy * t.w + sx) * 4) as usize;
                        let k = part(sx, x0, x1) * part(sy, y0, y1) * t.rgba[o + 3] as f32;
                        a += k;
                        (0..3).for_each(|c| sum[c] += t.rgba[o + c] as f32 * k);
                    }
                }
                if a > 0.0 {
                    let col = sum.map(|v| (v / a).round() as u8);
                    self.put(left + px, top + py, mix((col[0], col[1], col[2])), (a / (kx * ky)).round() as u32);
                }
            }
        }
    }

    /// A pet in a box: whole, as big as the box allows, standing on its lower edge. `pale`: it is switched off, and this is
    /// the colour behind it.
    pub fn portrait(&mut self, t: &Thumb, (x, y, w, h): (f32, f32, f32, f32), pale: Option<Rgb>) {
        let k = (w / t.w as f32).min(h / t.h as f32);
        let (tw, th) = (t.w as f32 * k, t.h as f32 * k);
        let mix = |a: u8, b: u8| ((a as u32 * 40 + b as u32 * 60) / 100) as u8;
        self.image(t, (x + (w - tw) / 2.0, y + h - th, tw, th), |p| pale.map_or(p, |b| (mix(p.0, b.0), mix(p.1, b.1), mix(p.2, b.2))));
    }

    /// The switch of the settings: 38 by 20 units.
    pub fn switch(&mut self, x: f32, y: f32, on: bool, fill: Rgb, knob: Rgb) {
        self.round(x, y, 38.0, 20.0, 10.0, fill);
        self.round(if on { x + 21.0 } else { x + 3.0 }, y + 3.0, 14.0, 14.0, 7.0, knob);
    }

    /// `y`: the middle of the small letters' line box, so that text sits in the middle of a row.
    pub fn text(&mut self, s: &str, x: f32, mid: f32, size: f32, face: Face, c: Rgb) {
        let px = size * self.s;
        // Capital letters of Inter are 0.727 of the size high.
        let base = (mid * self.s + px * 0.727 / 2.0).round() as i32;
        let mut pen = x * self.s;
        for ch in s.chars() {
            GLYPHS.with(|g| {
                let mut g = g.borrow_mut();
                if g.len() > 4000 {
                    g.clear();
                }
                let (m, cover) = g.entry((ch, (px * 16.0) as u32, face)).or_insert_with(|| font(face).rasterize(ch, px));
                let left = pen.round() as i32 + m.xmin;
                let top = base - m.height as i32 - m.ymin;
                for (i, a) in cover.iter().enumerate() {
                    self.put(left + (i % m.width) as i32, top + (i / m.width) as i32, c, *a as u32);
                }
                pen += m.advance_width;
            });
        }
    }
}
