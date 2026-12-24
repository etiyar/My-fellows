use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    Right,
    Left,
    #[default]
    None,
}

#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub frame_w: u32,
    pub frame_h: u32,
    pub frame_count: u32,
    pub ground_y: u32,
    pub frame_ms: u32,
    pub looped: bool,
    pub facing: Facing,
    /// Yürüyüş kliplerinde ölçülen gerçek zemin hızı (oyun pikseli/sn). Ayak kaymasın diye kullanılır.
    pub ground_speed: Option<f32>,
    /// Elde tutulan noktanın (göğüs) karenin ortasından sağa uzaklığı ve `ground_y` üstündeki yüksekliği.
    /// Yoksa motor boydan tahmin eder.
    pub grip: Option<[f32; 2]>,
    /// Kare başına ağız (ya da akışın ağza bağlanan ucu): karenin ortasından sağa uzaklık ve `ground_y` üstü yükseklik.
    pub mouth: Vec<[f32; 2]>,
    /// Clips that touch an object: distance from the middle of the frame to the edge the paws press on.
    pub contact: Option<f32>,
    /// Kare başına süre (ms). Boşsa her kare `frame_ms` sürer. Doluysa uzunluğu `frame_count` kadardır.
    pub frame_durations: Vec<u32>,
    /// Tüm kareler yan yana, RGBA8, genişlik = frame_w * frame_count.
    pub rgba: Vec<u8>,
}

impl Clip {
    /// Klibin bir kez oynama süresi (ms).
    pub fn total_ms(&self) -> u32 {
        if self.frame_durations.is_empty() {
            self.frame_count * self.frame_ms
        } else {
            self.frame_durations.iter().sum()
        }
    }

    /// Time of the first `frames` frames (ms).
    pub fn first_ms(&self, frames: u32) -> u32 {
        if self.frame_durations.is_empty() {
            frames * self.frame_ms
        } else {
            self.frame_durations.iter().take(frames as usize).sum()
        }
    }

    /// Karenin en üst dolu satırı (boşsa zemin): asılı tutma noktası ve kanat ucu için.
    pub fn top_row(&self, frame: u32) -> u32 {
        (0..self.frame_h)
            .find(|y| (0..self.frame_w).any(|x| self.pixel(frame, x, *y)[3] > 30))
            .unwrap_or(self.ground_y)
    }

    /// Kare `i` içindeki (x, y) pikselinin RGBA değeri.
    pub fn pixel(&self, frame: u32, x: u32, y: u32) -> [u8; 4] {
        let stride = self.frame_w * self.frame_count;
        let idx = ((y * stride + frame * self.frame_w + x) * 4) as usize;
        [
            self.rgba[idx],
            self.rgba[idx + 1],
            self.rgba[idx + 2],
            self.rgba[idx + 3],
        ]
    }
}

#[derive(Default, Clone, Debug)]
pub struct Pack {
    pub clips: HashMap<String, Clip>,
}

#[derive(Deserialize)]
struct RawClip {
    sheet: String,
    frame_w: u32,
    frame_h: u32,
    frame_count: u32,
    ground_y: u32,
    frame_ms: u32,
    #[serde(rename = "loop", default)]
    looped: bool,
    #[serde(default)]
    facing: Facing,
    #[serde(default, rename = "ground_speed_px_s")]
    ground_speed: Option<f32>,
    #[serde(default, rename = "grip_px")]
    grip: Option<[f32; 2]>,
    #[serde(default, rename = "mouth_px")]
    mouth: Vec<[f32; 2]>,
    #[serde(default, rename = "contact_px")]
    contact: Option<f32>,
    #[serde(default)]
    frame_durations: Vec<u32>,
}

#[derive(Deserialize)]
struct RawPack {
    clips: HashMap<String, RawClip>,
}

impl Pack {
    /// Paketi okur. Bozuk ya da eksik klipler atlanır, uyarı listesine yazılır. Asla çökmez.
    pub fn load(dir: &Path) -> (Pack, Vec<String>) {
        let mut warnings = Vec::new();
        let mut pack = Pack::default();
        let text = match std::fs::read_to_string(dir.join("runtime.json")) {
            Ok(t) => t,
            Err(e) => {
                warnings.push(format!("runtime.json okunamadı: {e}"));
                return (pack, warnings);
            }
        };
        let raw: RawPack = match serde_json::from_str(&text) {
            Ok(r) => r,
            Err(e) => {
                warnings.push(format!("runtime.json bozuk: {e}"));
                return (pack, warnings);
            }
        };
        for (name, rc) in raw.clips {
            match Self::load_clip(dir, &name, &rc) {
                Ok(c) => {
                    pack.clips.insert(name, c);
                }
                Err(e) => warnings.push(format!("klip '{name}' atlandı: {e}")),
            }
        }
        (pack, warnings)
    }

    fn load_clip(dir: &Path, name: &str, rc: &RawClip) -> Result<Clip, String> {
        if rc.frame_count == 0 || rc.frame_w == 0 || rc.frame_h == 0 {
            return Err("sıfır boyut".into());
        }
        if rc.ground_y >= rc.frame_h {
            return Err("ground_y tuval dışında".into());
        }
        if !rc.frame_durations.is_empty()
            && (rc.frame_durations.len() != rc.frame_count as usize || rc.frame_durations.iter().any(|d| !(1..=60_000).contains(d)))
        {
            return Err("frame_durations kare sayısına uymuyor".into());
        }
        let img = image::open(dir.join(&rc.sheet))
            .map_err(|e| format!("{}: {e}", rc.sheet))?
            .to_rgba8();
        if img.width() != rc.frame_w * rc.frame_count || img.height() != rc.frame_h {
            return Err(format!(
                "boyut uyuşmuyor: png {}x{}, beklenen {}x{}",
                img.width(),
                img.height(),
                rc.frame_w * rc.frame_count,
                rc.frame_h
            ));
        }
        Ok(Clip {
            name: name.to_string(),
            frame_w: rc.frame_w,
            frame_h: rc.frame_h,
            frame_count: rc.frame_count,
            ground_y: rc.ground_y,
            frame_ms: rc.frame_ms.max(1),
            looped: rc.looped,
            facing: rc.facing,
            ground_speed: rc.ground_speed,
            grip: rc.grip.filter(|[x, h]| x.abs() < rc.frame_w as f32 / 2.0 && *h >= 1.0 && *h < rc.frame_h as f32),
            frame_durations: rc.frame_durations.clone(),
            mouth: rc.mouth.clone(),
            contact: rc.contact.filter(|c| *c > 0.0 && *c < rc.frame_w as f32 / 2.0),
            rgba: img.into_raw(),
        })
    }

    pub fn has(&self, name: &str) -> bool {
        self.clips.contains_key(name)
    }

    pub fn get(&self, name: &str) -> Option<&Clip> {
        self.clips.get(name)
    }
}
