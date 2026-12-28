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

/// A drawn scene: how a pet gets into the first frame and what else the drawing needs.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Scene {
    /// The first `n` frames of this clip lead into the first frame of the scene, and back.
    pub from: (String, u32),
    /// The pose after the last frame, if it is not the first one.
    #[serde(default)]
    pub to: Option<(String, u32)>,
    #[serde(default)]
    pub weight: f32,
    #[serde(default = "once")]
    pub repeat: [u32; 2],
    /// Frames melt into each other over this many ms.
    #[serde(default)]
    pub fade: u32,
    #[serde(default)]
    pub guests: Vec<Guest>,
    #[serde(default)]
    pub object: Option<SceneObject>,
    /// In this frame a small flame comes out of the mouth.
    #[serde(default)]
    pub burst: Option<u32>,
    /// Where the ball is while the pet has it, for every frame: (px ahead, px up). None: it lies free.
    #[serde(default)]
    pub ball: Vec<Option<[f32; 2]>>,
    /// The same for every frame of the walk that carries the ball to this drawing.
    #[serde(default)]
    pub walk: Vec<[f32; 2]>,
    /// Where the mouth is while warm breath comes out of it, for every frame: (px ahead, px up).
    #[serde(default)]
    pub breath: Vec<Option<[f32; 2]>>,
    /// Where the drawn fire hits the floor, for every frame: (px ahead, half its width).
    #[serde(default)]
    pub burns: Vec<Option<[f32; 2]>>,
    /// Here the guest falls off after the last frame: (px ahead, px over the place of the owner).
    #[serde(default)]
    pub drop: Option<[f32; 2]>,
    /// What the clip is for when it is not simply played now and then: `tease` (annoys a pet that breathes fire),
    /// `ride` (takes the guest for a flight after it), `welcome` (greets a guest that came down on a parachute),
    /// `fetch` (picks the ball up and carries it away), `snatch` (catches a flying disc), `catch` (jumps at a butterfly),
    /// `rocket` (fires a toy rocket at a pet with a `sooty` clip), `raid` (pushes the red button), `warm` (warms the floor before sleep),
    /// `melt` (blows fire down at the snow in front of it), `carry` (walks with the guest on its back), `pawdip` (a paw into the
    /// pool), `boxslide` (slides over the floor in a box), `balloon` (heats the air of the hot air balloon).
    #[serde(default)]
    pub role: Option<String>,
    /// Glowing blades, for every frame: [px ahead, px up] of the hand, the same of the tip, and 0 or 1 for the colour.
    #[serde(default)]
    pub blades: Vec<Vec<[f32; 5]>>,
    /// Where they meet in this frame: sparks fly.
    #[serde(default)]
    pub clash: Vec<Option<[f32; 2]>>,
    /// The whole drawing moves over the floor this fast (px/s, the way it looks).
    #[serde(default)]
    pub speed: f32,
    /// For every frame where the mouth is while fire goes straight up out of it: (px ahead, px up), or null.
    #[serde(default)]
    pub flame: Vec<Option<[f32; 2]>>,
    /// Water splashes up here: (px ahead, px up).
    #[serde(default)]
    pub splash: Option<[f32; 2]>,
    /// The name of its button in the test menu (Turkish, `en.json` has the English). None: no button.
    #[serde(default)]
    pub label: Option<String>,
}

/// The second pet of a scene for two: it is part of the drawing and hidden while the clip plays.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Guest {
    pub pet: String,
    /// Its place, from the place of the pet that owns the clip (px, in the direction it looks).
    pub dx: f32,
    pub from: (String, u32),
    /// The pose after the drawing, if it is not the first one, and its place then.
    #[serde(default)]
    pub to: Option<(String, u32)>,
    #[serde(default)]
    pub to_dx: Option<f32>,
    /// It leaps up there before the drawing and down again after it: (px ahead of the owner, px up).
    #[serde(default)]
    pub perch: Option<[f32; 2]>,
    /// Looks at the owner instead of the same way.
    #[serde(default)]
    pub faces: bool,
}

/// The object of a scene and how far in front of the pet its middle is (px at size 100).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SceneObject {
    pub role: String,
    pub dx: f32,
}

fn once() -> [u32; 2] {
    [1, 1]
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
    /// Eating and drinking: where the mouth is when the head is lowest, like `mouth`. Measured in the drawing (`find_bite`).
    pub bite: Option<[f32; 2]>,
    /// Clips that touch an object: distance from the middle of the frame to the edge the paws press on.
    pub contact: Option<f32>,
    /// Kare başına süre (ms). Boşsa her kare `frame_ms` sürer. Doluysa uzunluğu `frame_count` kadardır.
    pub frame_durations: Vec<u32>,
    /// Which picture of the sheet each frame shows. Empty: frame n shows picture n.
    pub order: Vec<u32>,
    pub scene: Option<Scene>,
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

    /// How much of the pet rests on the ground in this frame (columns that reach it).
    pub fn footing(&self, frame: u32) -> usize {
        let rows = self.ground_y.saturating_sub(2)..=self.ground_y.min(self.frame_h - 1);
        (0..self.frame_w).filter(|x| rows.clone().any(|y| self.pixel(frame, *x, y)[3] > 30)).count()
    }

    /// First and last column with something close to the ground in this frame.
    pub fn on_ground(&self, frame: u32) -> Option<(u32, u32)> {
        let rows = self.ground_y.saturating_sub(5)..=self.ground_y.min(self.frame_h - 1);
        let mut on = (0..self.frame_w).filter(|x| rows.clone().any(|y| self.pixel(frame, *x, y)[3] > 30));
        let first = on.next()?;
        Some((first, on.next_back().unwrap_or(first)))
    }

    /// The lowest point of the muzzle over all frames. Seen from the nose backwards the lower edge of the drawing goes down
    /// to the mouth, or to the tongue, and up again to the throat: the front paws come only after that.
    fn find_bite(&self) -> Option<[f32; 2]> {
        let left = self.facing == Facing::Left;
        // Thin hairs are not the nose.
        let lower_edge = |frame: u32, x: u32| {
            let on = |y: u32| self.pixel(frame, x, y)[3] > 30;
            let (first, last) = ((0..self.frame_h).find(|y| on(*y))?, (0..self.frame_h).rev().find(|y| on(*y))?);
            (last >= first + 3).then_some(last)
        };
        let rise = (self.frame_h / 30).max(3);
        let mut best: Option<(u32, f32)> = None;
        for frame in 0..self.frame_count {
            let edge: Vec<(u32, u32)> = (0..self.frame_w).map(|i| if left { i } else { self.frame_w - 1 - i }).filter_map(|x| Some((x, lower_edge(frame, x)?))).collect();
            let mut low = edge.first()?.1;
            let Some(end) = edge.iter().position(|(_, y)| {
                low = low.max(*y);
                y + rise <= low
            }) else { continue };
            let at: Vec<u32> = edge[..end].iter().filter(|e| e.1 + 1 >= low).map(|e| e.0).collect();
            let middle = at.iter().sum::<u32>() as f32 / at.len().max(1) as f32 + 0.5;
            if best.is_none_or(|b| low > b.0) {
                best = Some((low, middle));
            }
        }
        best.map(|(y, x)| [x - self.frame_w as f32 / 2.0, self.ground_y as f32 - y as f32])
    }

    /// Kare `i` içindeki (x, y) pikselinin RGBA değeri.
    pub fn pixel(&self, frame: u32, x: u32, y: u32) -> [u8; 4] {
        let (stride, picture) = if self.order.is_empty() {
            (self.frame_w * self.frame_count, frame)
        } else {
            (self.rgba.len() as u32 / 4 / self.frame_h, self.order[frame as usize])
        };
        let idx = ((y * stride + picture * self.frame_w + x) * 4) as usize;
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
    /// Where a hat sits (`hat` in `kedi.json`). None: this pet wears none.
    pub hat: Option<Hat>,
    pub card: Card,
}

/// What a pet says about itself (`card` in `kedi.json`), so that a new kind of pet fits in without new code.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Card {
    /// What a movement is for: meaning to clips (without their side), the first one that exists counts. Meanings: `angry`,
    /// `greet`, `swim` (the way into the floating pose), `peck`, `flinch`.
    pub roles: HashMap<String, Vec<String>>,
    /// Actions it never does.
    pub avoids: Vec<String>,
    /// What it wants most of what comes out of a parcel: `fish`, `mouse`, `bone`, `stick`, `corn`, `chili`.
    pub likes: Vec<String>,
    /// Beside these pets it is quiet.
    pub fond: Vec<String>,
    /// `bird`: the menu names some movements for what a bird does in them (`panel::BIRD_WORDS`).
    pub kind: String,
}

impl Card {
    /// Read line by line: what cannot be read is left out, the pet comes all the same.
    fn load(dir: &Path) -> Card {
        let text = dir.parent().and_then(Path::parent).and_then(|d| std::fs::read_to_string(d.join("kedi.json")).ok());
        let raw: Option<serde_json::Value> = text.and_then(|t| serde_json::from_str(&t).ok());
        let Some(card) = raw.as_ref().and_then(|v| v.get("card")) else { return Card::default() };
        let words = |v: &serde_json::Value| v.as_array().map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
        Card {
            roles: card.get("roles").and_then(|r| r.as_object()).map(|r| r.iter().map(|(k, v)| (k.clone(), words(v))).collect()).unwrap_or_default(),
            avoids: card.get("avoids").map(words).unwrap_or_default(),
            likes: card.get("likes").map(words).unwrap_or_default(),
            kind: card.get("kind").and_then(|k| k.as_str()).unwrap_or_default().to_string(),
            fond: card.get("fond").map(words).unwrap_or_default(),
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Card::default()
    }
}

/// The place of a hat on the head, for the clips in which the pet wears it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Hat {
    /// Size of the drawn hat in px of the pet (1: as big as on a cat).
    #[serde(default = "one")]
    pub size: f32,
    /// Clip: for every frame (px right of the middle of the frame, px over the ground) of the lowest row of the hat.
    pub clips: HashMap<String, Vec<[f32; 2]>>,
    /// Clips in which the point of the hat falls to the other side.
    #[serde(default)]
    pub mirror: Vec<String>,
}

fn one() -> f32 {
    1.0
}

impl Hat {
    /// `dir`: the folder of the pack, two levels below the folder of the pet.
    fn load(dir: &Path) -> Option<Hat> {
        #[derive(Deserialize)]
        struct Raw {
            hat: Option<Hat>,
        }
        let text = std::fs::read_to_string(dir.parent()?.parent()?.join("kedi.json")).ok()?;
        serde_json::from_str::<Raw>(&text).ok()?.hat.filter(|h| (0.2..=6.0).contains(&h.size))
    }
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
    /// Where the mouth is over the bowl, for a pet whose mouth is no muzzle (a bill).
    #[serde(default, rename = "bite_px")]
    bite: Option<[f32; 2]>,
    #[serde(default, rename = "mouth_px")]
    mouth: Vec<[f32; 2]>,
    #[serde(default, rename = "contact_px")]
    contact: Option<f32>,
    #[serde(default)]
    frame_durations: Vec<u32>,
    #[serde(default)]
    order: Vec<u32>,
    #[serde(default)]
    scene: Option<Scene>,
}

#[derive(Deserialize)]
struct RawPack {
    clips: HashMap<String, serde_json::Value>,
}

impl RawClip {
    /// One clip that cannot be read must not take the others with it.
    fn read(v: serde_json::Value) -> Result<RawClip, String> {
        let rc: RawClip = serde_json::from_value(v).map_err(|e| e.to_string())?;
        if !crate::karakter::safe_path(&rc.sheet) {
            return Err(crate::dil::tf("izin verilmeyen dosya: {}", &[&rc.sheet]));
        }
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
        if !rc.order.is_empty() && rc.order.len() != rc.frame_count as usize {
            return Err("order kare sayısına uymuyor".into());
        }
        Ok(rc)
    }

    fn fits(&self, (w, h): (u32, u32)) -> Result<(), String> {
        let pictures = self.order.iter().max().map_or(self.frame_count, |m| m.saturating_add(1).min(10_000));
        let wide = self.frame_w as u64 * pictures as u64;
        if w as u64 != wide || h != self.frame_h {
            return Err(format!("{}: boyut uyuşmuyor: png {w}x{h}, beklenen {wide}x{}", self.sheet, self.frame_h));
        }
        Ok(())
    }
}

/// Looks through a pack that is not on the disk yet: the clips that would not load, by name, and why.
/// Only the sitting picture is opened in full, of the others the size is read.
pub(crate) fn check<'a>(runtime: &[u8], sheet: impl Fn(&str) -> Option<&'a [u8]>) -> Result<Vec<(String, String)>, String> {
    let raw: RawPack = serde_json::from_slice(runtime).map_err(|e| e.to_string())?;
    let mut bad: Vec<(String, String)> = Vec::new();
    for (name, v) in raw.clips {
        let look = || -> Result<(), String> {
            let rc = RawClip::read(v)?;
            let data = sheet(&rc.sheet).ok_or_else(|| crate::dil::tf("{} yok", &[&rc.sheet]))?;
            // Every whole PNG closes with this piece: a file that was cut short has lost it.
            if !data.windows(4).rev().take(64).any(|w| w == b"IEND") {
                return Err(crate::dil::tf("{} yarım kalmış", &[&rc.sheet]));
            }
            let size = image::ImageReader::with_format(std::io::Cursor::new(data), image::ImageFormat::Png).into_dimensions();
            rc.fits(size.map_err(|e| format!("{}: {e}", rc.sheet))?)?;
            if name == "sit_breath" {
                image::load_from_memory(data).map_err(|e| format!("{}: {e}", rc.sheet))?;
            }
            Ok(())
        };
        if let Err(why) = look() {
            bad.push((name, why));
        }
    }
    bad.sort();
    Ok(bad)
}

impl Pack {
    /// Paketi okur. Bozuk ya da eksik klipler atlanır, uyarı listesine yazılır. Asla çökmez.
    /// The clip that has this meaning for the pet, on this side (`Card::roles`).
    pub fn role(&self, meaning: &str, side: &str) -> Option<String> {
        self.card.roles.get(meaning)?.iter().map(|c| format!("{c}_{side}")).find(|c| self.has(c))
    }

    pub fn load(dir: &Path) -> (Pack, Vec<String>) {
        let mut warnings = Vec::new();
        let mut pack = Pack { hat: Hat::load(dir), card: Card::load(dir), ..Pack::default() };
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
        for (name, v) in raw.clips {
            match RawClip::read(v).and_then(|rc| Self::load_clip(dir, &name, &rc)) {
                Ok(c) => {
                    pack.clips.insert(name, c);
                }
                Err(e) => warnings.push(format!("klip '{name}' atlandı: {e}")),
            }
        }
        (pack, warnings)
    }

    fn load_clip(dir: &Path, name: &str, rc: &RawClip) -> Result<Clip, String> {
        let img = image::open(dir.join(&rc.sheet))
            .map_err(|e| format!("{}: {e}", rc.sheet))?
            .to_rgba8();
        rc.fits(img.dimensions())?;
        let mut clip = Clip {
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
            order: rc.order.clone(),
            scene: rc.scene.clone(),
            mouth: rc.mouth.clone(),
            contact: rc.contact.filter(|c| *c > 0.0 && *c < rc.frame_w as f32 / 2.0),
            bite: None,
            rgba: img.into_raw(),
        };
        if name.starts_with("eat_") || name.starts_with("drink_") {
            // What the pack says about the mouth comes first.
            let lowest = clip.mouth.iter().copied().min_by(|a, b| a[1].total_cmp(&b[1]));
            clip.bite = rc.bite.or(lowest).or_else(|| clip.find_bite());
        }
        Ok(clip)
    }

    pub fn has(&self, name: &str) -> bool {
        self.clips.contains_key(name)
    }

    pub fn get(&self, name: &str) -> Option<&Clip> {
        self.clips.get(name)
    }
}
