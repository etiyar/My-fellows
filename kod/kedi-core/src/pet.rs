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
use crate::pack::Pack;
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
    /// `size` in `kedi.json`: how big the drawing is shown beside the others (30: as drawn, 25: 25/30 of it).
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

impl PetInfo {
    /// `default_size` as a factor.
    pub fn proportion(&self) -> f32 {
        self.default_size.map_or(1.0, |s| s as f32 / 30.0)
    }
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
            default_size: raw_size.map(|s| s.clamp(5, 60) as u8),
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

/// A picture without empty edges (RGBA, straight alpha).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumb {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// The portrait of a pet: its sitting picture, whole and without empty edges. A pet without it shows its first clip by name.
/// The window scales it so that every portrait fills the same box and stands on the same line.
pub fn portrait(pack: &Pack) -> Option<Thumb> {
    let clip = pack.get("sit_breath").or_else(|| pack.clips.iter().min_by_key(|(name, _)| name.as_str()).map(|(_, c)| c))?;
    let seen: Vec<(u32, u32)> =
        (0..clip.frame_h).flat_map(|y| (0..clip.frame_w).map(move |x| (x, y))).filter(|(x, y)| clip.pixel(0, *x, *y)[3] > 0).collect();
    let (x0, x1) = (seen.iter().map(|p| p.0).min()?, seen.iter().map(|p| p.0).max()?);
    let (y0, y1) = (seen.first()?.1, seen.last()?.1);
    let rgba = (y0..=y1).flat_map(|y| (x0..=x1).flat_map(move |x| clip.pixel(0, x, y))).collect();
    Some(Thumb { w: x1 - x0 + 1, h: y1 - y0 + 1, rgba })
}

impl Thumb {
    /// In the middle of a square, for icons.
    pub fn square(&self) -> Thumb {
        let n = self.w.max(self.h);
        let (dx, dy) = ((n - self.w) / 2, (n - self.h) / 2);
        let mut rgba = vec![0u8; (n * n * 4) as usize];
        for (i, p) in self.rgba.chunks(4).enumerate() {
            let (x, y) = (i as u32 % self.w + dx, i as u32 / self.w + dy);
            let o = ((y * n + x) * 4) as usize;
            rgba[o..o + 4].copy_from_slice(p);
        }
        Thumb { w: n, h: n, rgba }
    }
}
