//! Evcil hayvan paketlerini bulma ve tanıtma: kabuklar sabit ad listesi yerine bunu kullanır.
//!
//! Her hayvan `kediler/<anahtar>/` klasöründedir. Klasörde `paketler/temel/runtime.json` bulunur,
//! isteğe bağlı olarak `kedi.json` ile ad, karakter profili ve ayar penceresi simgesi tanımlanır:
//!
//! ```json
//! { "name": "Hanım", "profile": "sakin_nazli",
//!   "icon": { "body": [252,248,240], "mark": [112,86,72], "marks": [[2,2],[3,2]] } }
//! ```
//! Hepsi isteğe bağlıdır; eksik ya da bozuk alanlar varsayılana düşer.
use crate::settings::Profile;
use serde::Deserialize;
use std::path::Path;

pub type Rgb = (u8, u8, u8);

/// Ayar penceresindeki küçük kafa simgesinin renkleri.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconStyle {
    /// Ana renk (yüz).
    pub body: Rgb,
    /// Leke rengi.
    pub mark: Rgb,
    /// Lekeli piksellerin (sütun, satır) konumları, 11x8 simge içinde.
    pub marks: Vec<(i32, i32)>,
}

impl Default for IconStyle {
    fn default() -> Self {
        IconStyle {
            body: (200, 196, 190),
            mark: (110, 106, 110),
            marks: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PetInfo {
    /// Klasör adı; ayar dosyasında anahtar olarak da kullanılır.
    pub key: String,
    /// Gösterilen ad.
    pub name: String,
    /// Başlangıç karakter profili (kullanıcı sonradan değiştirebilir).
    pub profile: Profile,
    pub icon: IconStyle,
    /// `kedi.json` içindeki önerilen boyut (onda bir birim, ör. 40 = 4x). Yoksa genel ölçek.
    pub default_size: Option<u8>,
    /// Yeni kurulumda kapalı gelir; kullanıcı isteyince açar.
    pub baslangicta_kapali: bool,
    /// Its `lick` drawing is really a sniff of the ground.
    pub sniffs: bool,
}

#[derive(Deserialize, Default)]
struct RawIcon {
    body: Option<Vec<i64>>,
    mark: Option<Vec<i64>>,
    marks: Option<Vec<Vec<i64>>>,
}

#[derive(Deserialize, Default)]
struct RawPet {
    name: Option<String>,
    profile: Option<String>,
    icon: Option<RawIcon>,
    size: Option<u32>,
    #[serde(default)]
    baslangicta_kapali: bool,
    #[serde(default)]
    koklama: bool,
}

fn rgb(v: &Option<Vec<i64>>) -> Option<Rgb> {
    match v.as_deref() {
        Some([r, g, b]) if [r, g, b].iter().all(|x| (0..=255).contains(*x)) => {
            Some((*r as u8, *g as u8, *b as u8))
        }
        _ => None,
    }
}

fn default_name(key: &str) -> String {
    let mut c = key.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

impl PetInfo {
    /// `root/key/kedi.json` dosyasından okur. Dosya yoksa ya da bozuksa varsayılanlarla döner.
    pub fn load(root: &Path, key: &str) -> PetInfo {
        let raw: RawPet = std::fs::read_to_string(root.join(key).join("kedi.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        // "ozel" burada anlamsız (sürgü değerleri yok), bilinmeyen adlar da dengeliye düşer.
        let profile = raw
            .profile
            .as_deref()
            .and_then(|p| serde_json::from_str::<Profile>(&format!("\"{p}\"")).ok())
            .filter(|p| *p != Profile::Ozel)
            .unwrap_or(Profile::Dengeli);
        let name = raw
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| default_name(key));
        let raw_size = raw.size;
        let mut icon = IconStyle::default();
        if let Some(i) = raw.icon {
            if let Some(c) = rgb(&i.body) {
                icon.body = c;
            }
            if let Some(c) = rgb(&i.mark) {
                icon.mark = c;
            }
            if let Some(m) = i.marks {
                icon.marks = m
                    .iter()
                    .filter_map(|p| match p.as_slice() {
                        [x, y] if (0..11).contains(x) && (0..8).contains(y) => {
                            Some((*x as i32, *y as i32))
                        }
                        _ => None,
                    })
                    .collect();
            }
        }
        PetInfo {
            baslangicta_kapali: raw.baslangicta_kapali,
            sniffs: raw.koklama,
            key: key.to_string(),
            name,
            profile,
            icon,
            default_size: raw_size.map(crate::settings::snap_size),
        }
    }

    /// `root` altındaki tüm hayvan paketleri, anahtara göre sıralı.
    pub fn discover(root: &Path) -> Vec<PetInfo> {
        let Ok(rd) = std::fs::read_dir(root) else {
            return Vec::new();
        };
        let mut keys: Vec<String> = rd
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .join("paketler")
                    .join("temel")
                    .join("runtime.json")
                    .is_file()
            })
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        keys.sort();
        keys.iter().map(|k| PetInfo::load(root, k)).collect()
    }
}

/// `i`. hayvanın başlangıç konumu (ekran genişliğinin oranı). İlk ikisi eski yerleşimle aynıdır.
pub fn start_fraction(i: usize) -> f32 {
    match i {
        0 => 0.30,
        1 => 0.62,
        _ => 0.10 + (0.15 + (i - 2) as f32 * 0.4944) % 0.8,
    }
}

/// `i`. hayvanın rastgelelik tohumu.
pub fn seed_for(i: usize) -> u64 {
    11 + 12 * i as u64
}

/// Küçük önizleme resmi (RGBA, düz alfa).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumb {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// Bir kareyi (RGBA) görünür piksellerine kırpar ve `max_w` x `max_h` kutusuna sığacak tam sayı
/// katıyla küçültür (kutu ortalaması, alfa ağırlıklı). Boş kare için `None`.
pub fn thumbnail(rgba: &[u8], w: u32, h: u32, max_w: u32, max_h: u32) -> Option<Thumb> {
    if w == 0 || h == 0 || rgba.len() < (w * h * 4) as usize || max_w == 0 || max_h == 0 {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0u32, 0u32);
    for y in 0..h {
        for x in 0..w {
            if rgba[((y * w + x) * 4 + 3) as usize] > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x1 < x0 {
        return None;
    }
    let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
    let f = bw.div_ceil(max_w).max(bh.div_ceil(max_h)).max(1);
    let (tw, th) = (bw.div_ceil(f), bh.div_ceil(f));
    let mut out = vec![0u8; (tw * th * 4) as usize];
    for ty in 0..th {
        for tx in 0..tw {
            let (mut r, mut g, mut b, mut a, mut n) = (0u32, 0u32, 0u32, 0u32, 0u32);
            for dy in 0..f {
                for dx in 0..f {
                    let (sx, sy) = (x0 + tx * f + dx, y0 + ty * f + dy);
                    if sx > x1 || sy > y1 {
                        continue;
                    }
                    let o = ((sy * w + sx) * 4) as usize;
                    let al = rgba[o + 3] as u32;
                    r += rgba[o] as u32 * al;
                    g += rgba[o + 1] as u32 * al;
                    b += rgba[o + 2] as u32 * al;
                    a += al;
                    n += 1;
                }
            }
            if a > 0 && n > 0 {
                let o = ((ty * tw + tx) * 4) as usize;
                out[o] = (r / a) as u8;
                out[o + 1] = (g / a) as u8;
                out[o + 2] = (b / a) as u8;
                // Yarıdan fazlası doluysa tam opak: piksel sanatında yarı saydam kenar istemiyoruz.
                out[o + 3] = if a * 2 >= n * 255 { 255 } else { 0 };
            }
        }
    }
    Some(Thumb { w: tw, h: th, rgba: out })
}
