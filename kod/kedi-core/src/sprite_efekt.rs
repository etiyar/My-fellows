//! Çizilmiş efekt animasyonları (sprite sayfaları): büyü halkası, havai fişek, çiçek.
//! Sayfalar sol üstten satır satır dizili, kareler eşit boyda. Platform kabukları kareyi `frame` ile alıp çizer.
use std::sync::OnceLock;

pub const RING: u8 = 0;
pub const FIREWORK: u8 = 1;
pub const FLOWER: u8 = 2;

pub struct Def {
    pub id: &'static str,
    png: &'static [u8],
    pub frame_w: u32,
    pub frame_h: u32,
    /// Dolu kare sayısı (sayfanın son satırı boş kalabilir).
    pub frames: u32,
    pub frame_ms: u32,
    /// Kare içinde yere basan nokta (oyun pikseli): kabuk bunu hedef noktaya oturtur.
    pub anchor: (u32, u32),
}

const DEFS: [Def; 3] = [
    Def { id: "buyu", png: include_bytes!("../data/efektler/buyu.png"), frame_w: 132, frame_h: 114, frames: 40, frame_ms: 90, anchor: (66, 81) },
    Def { id: "havai", png: include_bytes!("../data/efektler/havai.png"), frame_w: 64, frame_h: 80, frames: 22, frame_ms: 75, anchor: (32, 78) },
    Def { id: "cicek", png: include_bytes!("../data/efektler/cicek.png"), frame_w: 56, frame_h: 64, frames: 21, frame_ms: 120, anchor: (30, 61) },
];

pub fn def(kind: u8) -> Option<&'static Def> {
    DEFS.get(kind as usize)
}

impl Def {
    /// Bütün animasyonun süresi (ms).
    pub fn duration_ms(&self) -> u32 {
        self.frames * self.frame_ms
    }
}

fn sheets() -> &'static Vec<Option<image::RgbaImage>> {
    static S: OnceLock<Vec<Option<image::RgbaImage>>> = OnceLock::new();
    S.get_or_init(|| DEFS.iter().map(|d| image::load_from_memory(d.png).ok().map(|i| i.to_rgba8())).collect())
}

/// Karenin RGBA pikselleri, `scale` kat büyütülmüş (en yakın komşu). Döner: (rgba, genişlik, yükseklik).
pub fn frame(kind: u8, idx: u32, scale: u32) -> Option<(Vec<u8>, u32, u32)> {
    let d = def(kind)?;
    let sheet = sheets().get(kind as usize)?.as_ref()?;
    if idx >= d.frames {
        return None;
    }
    let scale = scale.clamp(1, 8);
    let cols = (sheet.width() / d.frame_w).max(1);
    let (cx, cy) = ((idx % cols) * d.frame_w, (idx / cols) * d.frame_h);
    if cy + d.frame_h > sheet.height() {
        return None;
    }
    let (w, h) = (d.frame_w * scale, d.frame_h * scale);
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let p = sheet.get_pixel(cx + x / scale, cy + y / scale).0;
            let i = ((y * w + x) * 4) as usize;
            out[i..i + 4].copy_from_slice(&p);
        }
    }
    Some((out, w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_efektin_butun_kareleri_cozulur_ve_dolu() {
        for k in 0..3u8 {
            let d = def(k).unwrap();
            for i in 0..d.frames {
                let (px, w, h) = frame(k, i, 2).unwrap_or_else(|| panic!("{} kare {i}", d.id));
                assert_eq!((w, h), (d.frame_w * 2, d.frame_h * 2));
                assert!(px.chunks(4).any(|p| p[3] > 0), "{} kare {i} bos", d.id);
            }
            assert!(frame(k, d.frames, 2).is_none());
        }
    }

    #[test]
    fn capa_kare_icinde() {
        for k in 0..3u8 {
            let d = def(k).unwrap();
            assert!(d.anchor.0 < d.frame_w && d.anchor.1 < d.frame_h);
        }
    }
}
