//! Kullanıcı ayarları: platformdan bağımsız, JSON olarak saklanır.
//! Kabuklar yalnızca arayüzü çizer; değerler burada tutulur ve doğrulanır.
use crate::temperament::Temperament;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Ayar dosyası sürümü (ileride göç gerekirse).
pub const VERSION: u32 = 2;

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
            "fire" => self.fire,
            "strafe" => self.fire && self.fly,
            "eat" | "drink" | "scratch" | "bed" | "box" | "sun" | "butterfly" => self.objects,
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
            "eat" | "drink" | "scratch" | "bed" | "box" | "sun" | "butterfly" => self.objects = on,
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

/// Seçilebilir karakter boyutları (onda bir birim: 15 = 1,5x). Tam sayı katlar piksel sanatını net tutar.
pub const SIZE_STEPS: [u8; 11] = [5, 8, 10, 15, 20, 25, 30, 35, 40, 50, 60];

/// `tenths` değerine en yakın geçerli boyut.
pub fn snap_size(tenths: u32) -> u8 {
    SIZE_STEPS
        .iter()
        .copied()
        .min_by_key(|s| (*s as i32 - tenths as i32).abs())
        .unwrap_or(30)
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
    /// Çizim boyutu, onda bir birim (30 = 3x, 15 = 1,5x). Yoksa genel ölçek kullanılır.
    pub size: Option<u8>,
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
            size: None,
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
    pub version: u32,
    /// Ekran ölçeği: 2, 3 ya da 4.
    pub scale: u32,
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
    /// Oyun topunun (yumak) boyutu, yüzde (50 ile 300); kedi boyutundan bağımsız.
    pub ball_size_pct: u16,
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
            scale: 3,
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
            ball_size_pct: 100,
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
            let c = self
                .cats
                .entry(p.key.clone())
                .or_insert_with(|| CatSettings { enabled: !p.baslangicta_kapali, ..CatSettings::for_profile(p.profile) });
            if c.size.is_none() {
                // A pack gives its size for scale 3.
                let tenths = p.default_size.unwrap_or(30) as u32 * self.scale / 3;
                c.size = Some(tenths.clamp(5, 60) as u8);
            }
        }
    }

    /// Geçersiz değerleri düzeltir ve eski sürümden göç ettirir.
    pub fn sanitize(&mut self) {
        if !(2..=4).contains(&self.scale) {
            self.scale = 3;
        }
        if self.version < 2 {
            // Sürüm 1: tek genel ölçek vardı. Her karaktere o ölçek kendi boyutu olarak verilir,
            // böylece görünüm değişmez.
            let tenths = (self.scale * 10) as u8;
            for c in self.cats.values_mut() {
                c.size.get_or_insert(tenths);
            }
        }
        for c in self.cats.values_mut() {
            if let Some(sz) = c.size {
                c.size = Some(snap_size(sz as u32));
            }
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
        match serde_json::from_str::<Settings>(&text) {
            Ok(mut s) => {
                s.sanitize();
                (s, None)
            }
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
