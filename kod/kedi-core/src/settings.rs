//! Kullanıcı ayarları: platformdan bağımsız, JSON olarak saklanır.
//! Kabuklar yalnızca arayüzü çizer; değerler burada tutulur ve doğrulanır.
use crate::temperament::Temperament;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Version of the settings file. 3: sizes in percent (`upgrade`).
pub const VERSION: u32 = 3;

/// Hazır karakter profilleri. `Ozel`: kedinin kendi `temperament` değerleri kullanılır.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    SakinNazli,
    EnerjikDeli,
    Dengeli,
    Tembel,
    Hareketli,
    Ozel,
}

impl Profile {
    /// Menüde gösterilen, seçilebilir hazır profiller (Özel hariç).
    pub const PRESETS: [Profile; 5] = [
        Profile::SakinNazli,
        Profile::EnerjikDeli,
        Profile::Dengeli,
        Profile::Tembel,
        Profile::Hareketli,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Profile::SakinNazli => "Sakin nazlı",
            Profile::EnerjikDeli => "Enerjik deli",
            Profile::Dengeli => "Dengeli",
            Profile::Tembel => "Tembel",
            Profile::Hareketli => "Hareketli",
            Profile::Ozel => "Özel",
        }
    }

    /// Hazır profilin mizacı. `Ozel` için None.
    pub fn preset(self) -> Option<Temperament> {
        Some(match self {
            Profile::SakinNazli => Temperament::sakin_nazli(),
            Profile::EnerjikDeli => Temperament::enerjik_deli(),
            Profile::Dengeli => Temperament::dengeli(),
            Profile::Tembel => Temperament::tembel(),
            Profile::Hareketli => Temperament::hareketli(),
            Profile::Ozel => return None,
        })
    }
}

/// Fare oyunlarının sıklığı. Şimdilik yalnızca saklanır, davranışlar sonra gelecek.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Off,
    Rare,
    Normal,
    Often,
}

/// Eylem bazında aç/kapa. Kapalı eylem kendiliğinden seçilmez (test isteği hariç).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Actions {
    pub walk: bool,
    pub run: bool,
    pub stretch: bool,
    pub yawn: bool,
    pub roll: bool,
    pub sleep: bool,
    /// Uçuş (havalanma, uçma, iniş), kanat çırpma ve ateş: yalnız bu klipleri olan karakterler.
    pub fly: bool,
    pub flap: bool,
    pub fire: bool,
    /// Masaüstü objeleriyle etkileşim: mama, su, tırmalama, yatak, kutu, güneş lekesi, kelebek.
    pub objects: bool,
}

impl Default for Actions {
    fn default() -> Self {
        Actions {
            walk: true,
            run: true,
            stretch: true,
            yawn: true,
            roll: true,
            sleep: true,
            fly: true,
            flap: true,
            fire: true,
            objects: true,
        }
    }
}

impl Actions {
    pub fn is_enabled(&self, action: &str) -> bool {
        match action {
            "walk" => self.walk,
            "run" => self.run,
            "stretch" => self.stretch,
            "yawn" => self.yawn,
            "roll" => self.roll,
            "sleep" => self.sleep,
            "fly" => self.fly,
            "flap" => self.flap,
            "fire" | "scorch" => self.fire,
            "strafe" => self.fire && self.fly,
            "eat" | "drink" | "scratch" | "bed" | "box" | "sun" | "pool" | "butterfly" => self.objects,
            _ => true,
        }
    }

    pub fn set(&mut self, action: &str, on: bool) {
        match action {
            "walk" => self.walk = on,
            "run" => self.run = on,
            "stretch" => self.stretch = on,
            "yawn" => self.yawn = on,
            "roll" => self.roll = on,
            "sleep" => self.sleep = on,
            "fly" => self.fly = on,
            "flap" => self.flap = on,
            "fire" => self.fire = on,
            "eat" | "drink" | "scratch" | "bed" | "box" | "sun" | "pool" | "butterfly" => self.objects = on,
            _ => {}
        }
    }
}

/// Uçabilen karakterin hareket alanı (yükseklik sınırı).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlightArea {
    /// Hiç uçmaz.
    Ground,
    /// Zeminden en çok iki boy.
    #[default]
    Low,
    /// Çalışma alanının yarı yüksekliği.
    Half,
    /// Çalışma alanının tamamı.
    Full,
}

impl FlightArea {
    pub const ALL: [FlightArea; 4] = [FlightArea::Ground, FlightArea::Low, FlightArea::Half, FlightArea::Full];

    pub fn label(self) -> &'static str {
        match self {
            FlightArea::Ground => "Yerde",
            FlightArea::Low => "Alçak",
            FlightArea::Half => "Yarım ekran",
            FlightArea::Full => "Tüm ekran",
        }
    }
}

/// The sizes to choose from, in percent. 100: one pixel of the drawing is one pixel of a screen at 100 %.
pub const SIZE_STEPS: [u16; 11] = [50, 75, 100, 125, 150, 200, 250, 300, 400, 500, 600];
pub const MIN_SIZE: u16 = SIZE_STEPS[0];
pub const MAX_SIZE: u16 = SIZE_STEPS[SIZE_STEPS.len() - 1];

/// The step next to this size.
pub fn snap_size(pct: u16) -> u16 {
    SIZE_STEPS.into_iter().min_by_key(|s| s.abs_diff(pct)).unwrap_or(100)
}

/// Bir kedinin ayarları.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CatSettings {
    pub profile: Profile,
    /// Yalnızca `profile == Ozel` iken kullanılır (ileride sürgüler).
    pub temperament: Temperament,
    pub actions: Actions,
    /// Masaüstünde görünsün mü? Kapalıysa hayvan hiç çıkmaz (ayarları saklanır).
    pub enabled: bool,
    /// Ileride: giyilen aksesuarlar.
    pub accessories: Vec<String>,
    /// A size of its own in percent. None: the general size.
    pub size_pct: Option<u16>,
    /// Uçabilen karakterlerin hareket alanı.
    pub area: FlightArea,
}

impl Default for CatSettings {
    fn default() -> Self {
        CatSettings::for_profile(Profile::Dengeli)
    }
}

impl CatSettings {
    /// Verilen başlangıç profiliyle varsayılan ayarlar (profil hayvanın `kedi.json` dosyasından gelir).
    pub fn for_profile(profile: Profile) -> CatSettings {
        CatSettings {
            profile,
            temperament: profile.preset().unwrap_or_else(Temperament::dengeli),
            actions: Actions::default(),
            enabled: true,
            accessories: Vec::new(),
            size_pct: None,
            area: FlightArea::default(),
        }
    }

    /// Motorun kullanacağı mizaç.
    pub fn effective_temperament(&self) -> Temperament {
        self.profile.preset().unwrap_or(self.temperament)
    }

    /// Tek bir sürgüyü ayarlar. Profil "Özel" olur; sürgü başlangıç değerleri o ana kadarki
    /// etkin mizaçtan gelir (hazır profil seçiliyken oynatılırsa diğer beş değer korunur).
    pub fn set_trait(&mut self, idx: usize, v: u8) {
        if idx >= Temperament::TRAIT_COUNT {
            return;
        }
        self.temperament = self.effective_temperament();
        self.temperament.set(idx, v);
        self.profile = Profile::Ozel;
    }

    /// Hazır profil seç; "Özel" için son değerler korunur.
    pub fn set_profile(&mut self, p: Profile) {
        if let Some(t) = p.preset() {
            self.temperament = t;
        }
        self.profile = p;
    }
}

/// What there is to play with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Toy {
    #[default]
    Yarn,
    Disc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(default)] // a file without it is an old one
    pub version: u32,
    /// The general size in percent: of everything that has no size of its own, and of the world they live in.
    pub size_pct: u16,
    /// How much the system enlarges everything on this screen (1.25 at 125 %). The shell says so, it is never saved.
    #[serde(skip, default = "one")]
    pub screen: f32,
    /// Fare oyunları (ileride).
    pub mouse_play: Frequency,
    /// Oyun topu: kapalıysa top hiç çıkmaz; diğerleri kedilerin topla oynama sıklığı.
    pub ball_play: Frequency,
    pub toy: Toy,
    /// Ateş geçişi (yalnız klibi olan karakterler).
    pub strafe: Frequency,
    /// Hayvan anahtarı (klasör adı) ile ayarları.
    pub cats: BTreeMap<String, CatSettings>,
    /// Ileride: bakım ve aksesuar envanteri.
    pub inventory: Vec<String>,
    /// Genel opaklık, yüzde (20 ile 100).
    pub opacity: u8,
    /// Zemin çizgisinin kayması, ekran pikseli (eksi: yukarı).
    pub ground_offset: i32,
    /// Adlandırılmış ayar paketleri. Boşsa hazır modlar kullanılır.
    pub modes: Vec<crate::modlar::Mode>,
    /// Saate ya da öndeki uygulamaya göre mod seçen kurallar (ilk eşleşen kazanır).
    pub rules: Vec<crate::modlar::Rule>,
    /// Elle seçilen mod (tepsiden ya da panelden). Yoksa kurallar ve "Normal" geçerli.
    pub mode: Option<String>,
    /// Masaüstü objeleri (yatak, kutu, kaplar...). Eksikler `ensure_objects` ile varsayılanla eklenir.
    pub objects: Vec<crate::objeler::ObjectSettings>,
    /// A size of its own for the toy, in percent. None: the general size.
    pub ball_size_pct: Option<u16>,
    /// Kelebek açıkken kaç tane uçar (1 ile 5).
    pub butterflies: u8,
    /// Zemin gölgesi: 0 kapalı, 100 en koyu.
    pub shadow_pct: u8,
    /// Şarj kablosu takılınca elektrik şoku.
    pub shock_effect: bool,
    /// Saate ve pile göre davranış.
    pub clock_behaviour: bool,
    /// Tıklama ritmi: iki tık oyun, üç tık koşuşturma, çok tık bıkma.
    pub gestures: bool,
    /// Kilit ya da uzun gizlemeden dönünce karşılama.
    pub greet: bool,
    /// Birlikte oynasınlar (selam, yalama, oyun, yan yana oturma).
    pub pair_play: bool,
    /// Characters also roam the screens beside the main one.
    pub side_screens: bool,
    /// Pets may stand on the top edge of windows.
    pub windows: bool,
    /// Kendi bakımları (yalanma, kuyruk, kulak).
    pub self_care: bool,
    /// Drawn scenes (loaf, box, sleeping together, arrivals).
    pub scenes: bool,
    /// Weather and night: rain and snow from a small cloud, leaves, fireflies, a shooting star.
    pub ambient: bool,
    /// Snow, lights, tree, hats and fireworks for the turn of the year.
    pub festive: bool,
    /// Dust and smoke effects drawn by code.
    pub effects: bool,
    /// Hearts, sleep signs and other mood signs.
    pub mood_signs: bool,
    /// Açılışta GitHub'da yeni sürüm var mı diye bak.
    pub update_check: bool,
    /// En son bildirimi yapılan sürüm (aynı sürüm için tekrar balon çıkmasın).
    pub update_notified: Option<String>,
    /// Last version for which the "updated" bubble was shown.
    pub update_announced: Option<String>,
    /// Arayüz dili.
    pub language: crate::dil::Language,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: VERSION,
            size_pct: 100,
            screen: 1.0,
            mouse_play: Frequency::Rare,
            ball_play: Frequency::Off,
            toy: Toy::Yarn,
            strafe: Frequency::Normal,
            cats: BTreeMap::new(),
            inventory: Vec::new(),
            opacity: 100,
            ground_offset: 0,
            modes: crate::modlar::Mode::defaults(),
            rules: Vec::new(),
            mode: None,
            objects: Vec::new(),
            ball_size_pct: None,
            butterflies: 1,
            shadow_pct: 0,
            shock_effect: true,
            clock_behaviour: true,
            gestures: true,
            greet: true,
            pair_play: true,
            side_screens: true,
            windows: true,
            self_care: true,
            scenes: true,
            ambient: true,
            festive: false,
            effects: true,
            mood_signs: true,
            update_check: true,
            update_notified: None,
            update_announced: None,
            language: crate::dil::Language::Auto,
        }
    }
}

fn one() -> f32 {
    1.0
}

/// Until version 2 a size counted for a world that was always drawn 3 (or 4) times as big, and pets, objects and the toy
/// had scales of their own. From version 3 on 100 percent is one pixel for all of them, and everybody starts there, once.
/// Later versions leave the sizes alone.
fn upgrade(raw: &mut serde_json::Value) {
    let version = raw.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
    let Some(file) = raw.as_object_mut().filter(|_| version < 3) else { return };
    let old = file.remove("scale").and_then(|v| v.as_f64()).unwrap_or(3.0).clamp(2.0, 4.0);
    file.remove("size_pct");
    file.remove("ball_size_pct");
    for o in file.get_mut("objects").and_then(|v| v.as_array_mut()).into_iter().flatten().filter_map(|o| o.as_object_mut()) {
        o.remove("size_pct");
        // What hangs in the air stays where it is on the screen.
        if let Some(up) = o.get("lift").and_then(|v| v.as_f64()) {
            o.insert("lift".into(), (up * old).into());
        }
    }
    for c in file.get_mut("cats").and_then(|v| v.as_object_mut()).into_iter().flat_map(|m| m.values_mut()).filter_map(|c| c.as_object_mut()) {
        c.remove("size");
        c.remove("size_pct");
    }
}

impl Settings {
    /// Kedinin ayarları; yoksa varsayılanla oluşturulur.
    pub fn cat_mut(&mut self, name: &str) -> &mut CatSettings {
        self.cats
            .entry(name.to_string())
            .or_default()
    }

    /// Kedinin ayarlarının kopyası (yoksa varsayılan).
    pub fn cat(&self, name: &str) -> CatSettings {
        self.cats
            .get(name)
            .cloned()
            .unwrap_or_default()
    }

    /// Ayar dosyasında olmayan hayvanları kendi başlangıç profilleriyle ekler; var olanlara dokunmaz.
    pub fn ensure_pets(&mut self, pets: &[crate::pet::PetInfo]) {
        for p in pets {
            self.cats
                .entry(p.key.clone())
                .or_insert_with(|| CatSettings { enabled: !p.baslangicta_kapali, ..CatSettings::for_profile(p.profile) });
        }
    }

    /// Screen pixels per game pixel. Everything of the general size is drawn with it.
    pub fn world_scale(&self) -> f32 {
        self.screen * self.size_pct as f32 / 100.0
    }

    /// How big something with this size of its own is beside the world.
    pub fn ratio(&self, own: Option<u16>) -> f32 {
        own.map_or(1.0, |p| p as f32 / self.size_pct.max(1) as f32)
    }

    pub fn has_own_sizes(&self) -> bool {
        self.ball_size_pct.is_some() || self.cats.values().any(|c| c.size_pct.is_some()) || self.objects.iter().any(|o| o.size_pct.is_some())
    }

    /// Everything follows the general size again.
    pub fn follow_general_size(&mut self) {
        self.cats.values_mut().for_each(|c| c.size_pct = None);
        self.objects.iter_mut().for_each(|o| o.size_pct = None);
        self.ball_size_pct = None;
    }

    /// Takes over the sizes of another copy (the settings window has its own).
    pub fn take_sizes(&mut self, from: &Settings) {
        self.size_pct = from.size_pct;
        for (key, c) in self.cats.iter_mut() {
            c.size_pct = from.cat(key).size_pct;
        }
        for o in self.objects.iter_mut() {
            o.size_pct = from.objects.iter().find(|f| f.id == o.id).and_then(|f| f.size_pct);
        }
        self.ball_size_pct = from.ball_size_pct;
    }

    /// Reads the text of a settings file of any version.
    pub fn parse(text: &str) -> serde_json::Result<Settings> {
        let mut raw: serde_json::Value = serde_json::from_str(text)?;
        upgrade(&mut raw);
        let mut s: Settings = serde_json::from_value(raw)?;
        s.sanitize();
        Ok(s)
    }

    /// Geçersiz değerleri düzeltir.
    pub fn sanitize(&mut self) {
        self.size_pct = snap_size(self.size_pct);
        for c in self.cats.values_mut() {
            c.size_pct = c.size_pct.map(snap_size);
        }
        self.opacity = self.opacity.clamp(20, 100);
        self.ground_offset = self.ground_offset.clamp(-60, 60);
        crate::modlar::Mode::ensure_defaults(&mut self.modes);
        self.shadow_pct = self.shadow_pct.min(100);
        self.ensure_objects();
        if let Some(m) = &self.mode {
            if !self.modes.iter().any(|x| &x.name == m) {
                self.mode = None;
            }
        }
        self.version = VERSION;
    }

    /// Dosyadan yükler. Dosya yoksa varsayılan, bozuksa varsayılan ve uyarı döner;
    /// bozuk dosya `.bozuk` uzantısıyla kenara kopyalanır.
    pub fn load(path: &Path) -> (Settings, Option<String>) {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Settings::default(), None)
            }
            Err(e) => return (Settings::default(), Some(format!("ayar dosyası okunamadı: {e}"))),
        };
        match Settings::parse(&text) {
            Ok(s) => (s, None),
            Err(e) => {
                let _ = std::fs::copy(path, path.with_extension("json.bozuk"));
                (
                    Settings::default(),
                    Some(format!("ayar dosyası geçersiz, varsayılanlar kullanıldı: {e}")),
                )
            }
        }
    }

    /// Önce geçici dosyaya yazar, sonra yerine taşır (yarım dosya kalmasın).
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)
    }
}
