//! Android canlı duvar kağıdı motoru: Hanım ve Refik'i ekranın altındaki bir şeritte simüle eder ve çizer.
//! Kotlin kabuğu (kod/android) şeridi bitmap olarak yüzeye basar. Çekirdek (kedi-core) platformdan bağımsızdır,
//! bu dosyadaki `Engine` Linux'ta da test edilir. JNI köprüsü `jni.rs` içinde.
use kedi_core::ambient::{Ambient, Show};
use kedi_core::festive::Festive;
use kedi_core::behavior::together::offers;
use kedi_core::dene::{Note, Tryout};
use kedi_core::behavior::{update_all, Cat, CursorInfo};
use kedi_core::efekt::{self, SOK_MS};
use kedi_core::etkilesim::{self, Gesture, Taps};
use kedi_core::modlar::{Context, Effective};
use kedi_core::objeler::{ObjEvent, World};
use kedi_core::pack::Pack;
use kedi_core::pet::{seed_for, start_fraction, PetInfo};
use kedi_core::rng::Rng;
use kedi_core::scene::{hit_test, render_key_scene, render_scene_with};
use kedi_core::settings::{FlightArea, Frequency, Settings};
use kedi_core::temperament::Params;
use kedi_core::tuy::{self, Feather};
use kedi_core::uygula;
use std::path::Path;
use std::sync::Arc;

pub mod jni;

/// Kurulu karakterin dosyadaki başka sürümü: (anahtar, ad). Uygulamayla gelen karakterler sorulmaz.
pub fn character_update(files_dir: &Path, file: &Path) -> Option<(String, String)> {
    let u = kedi_core::karakter::update_info(file, &files_dir.join("kediler"))?;
    (!kedi_core::gomulu::keys(VARSAYILAN).iter().any(|k| *k == u.key)).then_some((u.key, u.name))
}

/// Onaydan sonra kurulu karakteri dosyadakiyle değiştirir; eskisi `onceki` altında kalır.
pub fn update_character(files_dir: &Path, file: &Path) -> Result<String, String> {
    if character_update(files_dir, file).is_none() {
        return Err(kedi_core::dil::t("güncellenecek bir şey yok").into());
    }
    kedi_core::karakter::update_file(file, &files_dir.join("kediler"), &files_dir.join("onceki"))
}

/// `.karakter` dosyasını kurar; başarıda anahtar döner.
pub fn import_character(files_dir: &Path, file: &Path) -> Result<String, String> {
    install_character(files_dir, file).map(|(key, _)| key)
}

/// Installs a file: the key, and what the user should know about it although it worked.
pub fn install_character(files_dir: &Path, file: &Path) -> Result<(String, Option<String>), String> {
    use kedi_core::karakter::{import_file, ImportStatus};
    let root = files_dir.join("kediler");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let r = import_file(file, &root);
    let remark = r.remark();
    match r.status {
        ImportStatus::Imported => Ok((r.key, remark)),
        ImportStatus::AlreadyInstalled => Err(kedi_core::dil::tf("{} zaten kurulu", &[&r.key])),
        ImportStatus::Rejected(why) => Err(why),
    }
}

/// Eklenen karakteri `kaldirilan` altına taşır. Uygulamayla gelen karakterler kaldırılamaz.
pub fn remove_character(files_dir: &Path, key: &str) -> Result<(), String> {
    if kedi_core::karakter::key_from_name(key).as_deref() != Some(key) {
        return Err(kedi_core::dil::t("geçersiz ad").into());
    }
    if kedi_core::gomulu::keys(VARSAYILAN).iter().any(|k| k == key) {
        return Err(kedi_core::dil::t("uygulamayla gelen karakter kaldırılamaz").into());
    }
    kedi_core::karakter::remove(&files_dir.join("kediler"), key, &files_dir.join("kaldirilan")).map(|_| ())
}

/// Characters that can be downloaded, as JSON: `[{key, name, mb, w, h, sheet}]`, `sheet` is a PNG in hex digits.
pub const CATALOGUE: &str = include_str!(concat!(env!("OUT_DIR"), "/catalogue.json"));

static VARSAYILAN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/varsayilan_karakterler.zip"));
/// Aynı anda havada olabilecek tüy sayısı.
/// Test modunda her kediye sırayla istenen eylemler ve aralığı.
const DEMO_SIRASI: [&str; 21] = ["walk", "eat", "run", "drink", "stretch", "scratch", "butterfly", "yawn", "bed", "roll", "box", "lick", "sun", "tail", "swat", "ear", "scene", "tease", "fire", "flap", "sleep"];
const DEMO_ARA_MS: i32 = 6000;
const TUY_EN_COK: usize = 2;
/// Damga paketlerin özetidir (build.rs üretir): klip değişince kendiliğinden değişir, elle artırmak gerekmez.
const SURUM: &str = concat!("android-", env!("PAKET_OZETI"));

/// Zemin çizgisi şeridin altından bu kadar ekran pikseli yukarıda.
const ALT_PAY: i32 = 4;
/// Dokunma sonrası kedilerin dokunulan yere ilgi gösterme süresi.
const DOKUNMA_MS: i32 = 2500;
/// Kedilerin yürüme aralığı kenarlardan bu kadar oyun pikseli içeride.
const KENAR: f32 = 56.0;
/// Şarj şoku: koşuşturma süresi, iki şok arası en az bekleme.
const SOK_KOSU_MS: i64 = 6000;
const SOK_BEKLEME_MS: i32 = 60_000;
/// Elle doldurma açıkken boş kap bu süre sonunda yine de dolar.
const ELLE_DOLUM_MS: i64 = 3 * 60 * 60 * 1000;

pub struct Engine {
    cats: Vec<Cat>,
    world: World,
    #[allow(dead_code)]
    settings: Settings,
    eff: Effective,
    /// Ekran genişliği (piksel) ve şerit yüksekliği.
    w: i32,
    h: i32,
    scale: u32,
    shadow_pct: u8,
    game_w: f32,
    /// Ekranın üst kenarından şeridin üst kenarına uzaklık (dokunma eşlemesi için).
    strip_top: i32,
    /// Strip height without the room for the weather: a tap above it still drops a feather.
    calm_h: i32,
    /// Ekran yüksekliği (havai fişek gökyüzünde patlar).
    screen_h: i32,
    /// Efekt tetikleyicileri açık mı: büyü halkası, havai fişek, çiçek.
    fx_on: [bool; 3],
    /// Oynatılmayı bekleyen efektler: (tür, x, y ekran pikseli, gecikme ms).
    fx_queue: Vec<(u8, i32, i32, i32)>,
    fx_flower_cd_ms: i32,
    was_full: bool,
    /// Saat başı havai fişeği için: önceki saat ve en son ortam bildiriminin zamanı (ekran kapalıyken bildirim gelmez).
    last_hour: Option<u8>,
    last_env_at: Option<std::time::Instant>,
    touch_ms: i32,
    touch_x: f32,
    touch_above: f32,
    last_key: Option<u64>,
    feat_shock: bool,
    feat_dim: bool,
    /// Şarj şoku efektinin kalan süresi (ms) ve tekrar bekleme süresi.
    shock_ms: i32,
    shock_cd_ms: i32,
    was_charging: Option<bool>,
    feat_gestures: bool,
    clock_ms: i64,
    taps: Taps,
    /// Sürüklenen obje (yalnız ayar ekranı önizlemesi).
    drag: Option<String>,
    /// Havadaki tüyler (en çok `TUY_EN_COK`).
    feathers: Vec<Feather>,
    /// Her kedinin yeni tüyü fark etmesine kalan süre (ms).
    notice_ms: Vec<i32>,
    /// Kediler tüye yeniden ne zaman bakacak.
    feather_nudge_ms: i32,
    /// Hızlı test modu: sıradaki eylem, sıra numarası.
    demo: bool,
    demo_ms: i32,
    demo_i: usize,
    /// Which action of the round comes next.
    demo_n: usize,
    /// The scene the test mode has asked for, on its way.
    tryout: Tryout,
    hour: Option<u8>,
    /// Gizliyken ya da çizilemezken zamanı ilerletmemek kabuğun işi; motor yalnız `step` ile ilerler.
    pub frames: u64,
}

fn build_cat(root: &Path, pet: &PetInfo, settings: &Settings, i: usize) -> Cat {
    let name = pet.key.as_str();
    let (pack, _warns) = Pack::load(&root.join(name).join("paketler").join("temel"));
    let cs = settings.cat(name);
    let seed = seed_for(i)
        ^ std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
    let mut cat = Cat::new(
        name,
        Arc::new(pack),
        Params::from_temperament(&cs.effective_temperament()),
        Rng::new(seed),
        start_fraction(i) * 1000.0,
    );
    cat.apply_settings(&cs);
    cat
}

fn kare_ofsetleri(scale: u32) -> u32 {
    scale.clamp(2, 6)
}

impl Engine {
    /// `files_dir`: uygulamanın dosya klasörü (karakterler altına `kediler` olarak açılır).
    /// `screen_w`, `screen_h`: ekran pikseli. `scale`: bir oyun pikselinin ekran piksel sayısı (2 ile 6).
    /// `bottom_margin_px`: şeridin ekran altından uzaklığı (dock payı). `objects`: açık objelerin kimlikleri, virgülle (örnek `yatak,mama,su`); boş: obje yok. `shadow_pct`: zemin gölgesi (0 kapalı).
    pub fn new(files_dir: &Path, screen_w: i32, screen_h: i32, scale: u32, bottom_margin_px: i32, objects: &str, shadow_pct: u8) -> Result<Engine, String> {
        if screen_w < 64 || screen_h < 64 {
            return Err(format!("ekran boyutu geçersiz: {screen_w}x{screen_h}"));
        }
        let scale = kare_ofsetleri(scale);
        let root = files_dir.join("kediler");
        let r = kedi_core::gomulu::seed(VARSAYILAN, &root, SURUM);
        if let Some((k, why)) = r.failed.first() {
            return Err(format!("karakter kurulamadı ({k}): {why}"));
        }
        let pets = PetInfo::discover(&root);
        if pets.is_empty() {
            return Err("kediler klasöründe karakter yok".into());
        }
        let mut settings = Settings::default();
        // Everything keeps the general size, and the phone says how much it is enlarged.
        settings.screen = scale as f32;
        settings.ball_play = Frequency::Off;
        settings.mouse_play = Frequency::Rare;
        settings.ground_offset = 0;
        settings.ensure_pets(&pets);
        settings.ensure_objects();
        // Dar telefon şeridinde objeler üst üste binmesin: yerleri telefona göre ayarlanır, yalnız seçilenler açılır.
        // Girdi "yatak,mama@0.42": `@` sonrası kullanıcının sürükleyerek verdiği yer.
        let secim: Vec<(&str, Option<f32>)> = objects
            .split(',')
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .map(|x| match x.split_once('@') {
                Some((id, v)) => (id, v.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0))),
                None => (x, None),
            })
            .collect();
        for o in settings.objects.iter_mut() {
            match o.id.as_str() {
                "yatak" => o.x = 0.07,
                "kutu" => o.x = 0.31,
                "gunes" => o.x = 0.47,
                "direk" => o.x = 0.64,
                "mama" => o.x = 0.82,
                "su" => o.x = 0.95,
                _ => {}
            }
            // Telefon şeridi dar: iri objeler biraz küçük başlar.
            if o.id == "direk" { // the box stays at 100: the drawn way in fits only a box of the size of the cats
                o.size_pct = Some(80);
            }
            // Yumak (top) telefonda kapalı: top oyunu yok.
            let sec = secim.iter().find(|s| s.0 == o.id);
            if let Some(x) = sec.and_then(|s| s.1) {
                o.x = x;
            }
            o.enabled = o.id != "yumak" && sec.is_some();
        }
        for pet in &pets {
            let cs = settings.cat_mut(&pet.key);
            // Telefonda uçuş yok: şerit alçak kalır.
            cs.area = FlightArea::Ground;
            // There is no switch per character here: whoever is installed is on the screen.
            cs.enabled = true;
        }
        let ctx = Context { minute: 12 * 60, weekday: 1, app: None };
        let eff = settings.effective(&ctx);
        let mut cats: Vec<Cat> = pets.iter().enumerate().map(|(i, p)| build_cat(&root, p, &settings, i)).collect();
        for (c, pet) in cats.iter_mut().zip(&pets) {
            // Drawn in steps of a tenth of a pixel, as ever.
            let tenths = (scale * 10 * pet.default_size.unwrap_or(30) as u32 / 30).clamp(10, 60);
            c.proportion = tenths as f32 / (10 * scale) as f32;
        }
        uygula::apply(&mut cats, &settings, &eff, screen_h);
        let game_w = screen_w as f32 / scale as f32;
        let (mn, mx) = Self::range(game_w);
        for (i, c) in cats.iter_mut().enumerate() {
            c.x = mn + (mx - mn) * start_fraction(i);
        }
        let mut world = World::new();
        world.sync(&settings, eff.objects, mn, mx);
        let base = uygula::overlay_h(&cats, &settings, &eff, screen_h);
        let top = world.top_px(scale as f32);
        let need = if top > 0 { (top + 8 + 15) / 16 * 16 } else { 0 };
        let calm_h = base.max(need).min(screen_h);
        // The strip is made once, so it always has room for the tallest weather and for jets.
        let mut tallest = Ambient::default();
        tallest.request(Show::Rain, 0.0);
        let h = calm_h.max((tallest.top().max(Festive::tallest()).max(kedi_core::sky::TOP) * scale as f32).ceil() as i32 + 8).min(screen_h);
        // Nothing flies higher than the strip shows.
        for c in cats.iter_mut() {
            c.set_ceiling(h as f32 / scale as f32);
        }
        Ok(Engine {
            shadow_pct,
            cats,
            world,
            settings,
            eff,
            w: screen_w,
            h,
            scale,
            game_w,
            strip_top: screen_h - h - bottom_margin_px.max(0),
            calm_h,
            screen_h,
            fx_on: [true; 3],
            fx_queue: Vec::new(),
            fx_flower_cd_ms: 0,
            was_full: false,
            last_hour: None,
            last_env_at: None,
            touch_ms: 0,
            touch_x: 0.0,
            touch_above: 0.0,
            last_key: None,
            feat_shock: true,
            feat_dim: false,
            shock_ms: 0,
            shock_cd_ms: 0,
            was_charging: None,
            feat_gestures: true,
            clock_ms: 0,
            taps: Taps::default(),
            drag: None,
            feathers: Vec::new(),
            notice_ms: Vec::new(),
            feather_nudge_ms: 0,
            demo: false,
            demo_ms: 0,
            demo_i: 0,
            demo_n: 0,
            tryout: Tryout::default(),
            hour: None,
            frames: 0,
        })
    }

    fn range(game_w: f32) -> (f32, f32) {
        (KENAR, (game_w - KENAR).max(KENAR + 1.0))
    }

    /// Şeridin piksel boyutu (genişlik, yükseklik).
    pub fn strip_size(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    /// Simülasyonu `dt_ms` kadar ilerletir.
    pub fn step(&mut self, dt_ms: u32) {
        let dt = dt_ms.min(250);
        self.clock_ms += dt as i64;
        self.shock_ms = (self.shock_ms - dt as i32).max(0);
        self.shock_cd_ms = (self.shock_cd_ms - dt as i32).max(0);
        self.fx_flower_cd_ms = (self.fx_flower_cd_ms - dt as i32).max(0);
        for q in self.fx_queue.iter_mut() {
            q.3 -= dt as i32;
        }
        let (mn, mx) = Self::range(self.game_w);
        if self.touch_ms > 0 {
            self.touch_ms -= dt as i32;
            let info = CursorInfo { x: self.touch_x, above: self.touch_above, moved: true };
            for c in self.cats.iter_mut() {
                c.feed_cursor(Some(info));
            }
        } else {
            for c in self.cats.iter_mut() {
                c.feed_cursor(None);
            }
        }
        for c in self.cats.iter_mut() {
            c.feed_ball(None, false);
        }
        self.world.update(dt, mn, mx);
        let infos = self.world.infos();
        self.feathers.retain_mut(|f| f.update(dt, mn, mx));
        self.notice_ms.resize(self.cats.len(), 0);
        for n in &mut self.notice_ms {
            *n = (*n - dt as i32).max(0);
        }
        if self.demo {
            self.demo_step(dt as i32);
        }
        if !self.feathers.is_empty() {
            self.feather_nudge_ms -= dt as i32;
            if self.feather_nudge_ms <= 0 {
                self.feather_nudge_ms = 250;
                self.share_feathers();
            }
        }
        for c in self.cats.iter_mut() {
            let x = c.x;
            let yakin = self.feathers.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()));
            c.set_prey(yakin.map(|f| (f.x, f.lift)));
        }
        for c in self.cats.iter_mut() {
            c.set_snow(self.world.festive.is_on());
            c.feed_objects(&infos);
        }
        // No toy to throw on the phone: scenes that need one are not asked for.
        if let Some(Note::Failed(_)) = self.tryout.tick(&mut self.cats, &mut self.world, &mut None, dt, mn, mx) {
            self.demo_ms = 0; // the next one, please
        }
        update_all(&mut self.cats, dt, mn, mx);
        self.world.air(dt, mn, mx, &self.cats);
        for c in self.cats.iter_mut() {
            for ev in c.take_object_events() {
                match ev {
                    ObjEvent::Consumed(id) => self.world.consume(&id),
                    ObjEvent::Startle(id, x) => self.world.startle(&id, x as f32),
                    ObjEvent::Rise(id, x) => self.world.rise(&id, x as f32),
                    ObjEvent::Ignite(id) => self.world.ignite(&id),
                    ObjEvent::Douse(x) => self.world.douse(x as f32),
                }
            }
        }
        // Temas yalnız vuruş karelerinde ve pati tüyün yanındayken.
        for f in self.feathers.iter_mut() {
            for c in self.cats.iter() {
                if c.paw_hits(f.x, f.lift) && f.kick(c.x) {
                    break;
                }
            }
        }
        self.frames += 1;
    }

    fn drop_feather(&mut self, x: f32, lift: f32) {
        let zaman = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
        let tohum = zaman ^ self.frames.wrapping_mul(0x9E37_79B9) ^ (x as u64) << 32;
        if self.feathers.len() >= TUY_EN_COK {
            self.feathers.remove(0);
        }
        self.feathers.push(Feather::new(x, lift, tohum));
        // Her kedi kendi süresinde fark eder.
        let mut rng = kedi_core::rng::Rng::new(tohum);
        self.notice_ms = self.cats.iter().map(|_| rng.range_u32(350, 1200) as i32).collect();
    }

    /// Hızlı test modu: eylemleri sırayla istetir, kapları dolu tutar, arada tüy bırakır.
    pub fn set_demo(&mut self, on: bool) {
        self.demo = on;
        self.tryout.stop(&mut None);
        self.demo_ms = 0;
    }

    fn demo_step(&mut self, dt: i32) {
        if self.tryout.is_busy() {
            return; // one thing at a time
        }
        self.demo_ms -= dt;
        if self.demo_ms > 0 {
            return;
        }
        self.demo_ms = DEMO_ARA_MS;
        self.world.fill_all();
        if self.demo_i % 6 == 5 {
            // The drawn scenes in turn, everybody brought to the right place first.
            let mut roots: Vec<String> = self.cats.iter().filter(|c| c.is_active()).flat_map(|c| offers(&c.pack)).map(|o| o.root).collect();
            roots.sort();
            roots.dedup();
            roots.retain(|r| !self.cats.iter().any(|c| c.pack.clips.iter().any(|(n, k)| n.starts_with(r.as_str()) && k.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("snatch")))));
            if !roots.is_empty() {
                self.tryout.ask_scene(&roots[self.demo_i / 6 % roots.len()], None, &mut None);
            }
        } else if self.demo_i % 4 == 1 {
            // Efekt turu: halka, havai fişek, çiçek sırayla (açma kapamaya bakmaz).
            let (mn, mx) = Self::range(self.game_w);
            match (self.demo_i / 4) % 3 {
                0 => self.queue_rings(),
                1 => self.queue_fireworks(),
                _ => {
                    let x = (mn + (mx - mn) * ((self.demo_i * 29 % 100) as f32 / 100.0)) * self.scale as f32;
                    self.fx_queue.push((kedi_core::sprite_efekt::FLOWER, x as i32, self.strip_top + self.ground(), 0));
                }
            }
        } else if self.demo_i % 4 == 3 {
            let (mn, mx) = Self::range(self.game_w);
            let x = mn + (mx - mn) * ((self.demo_i * 37 % 100) as f32 / 100.0);
            self.drop_feather(x, 180.0);
        } else {
            // One pet after the other shows one thing: whatever its pack can do and the objects allow.
            let can: Vec<(usize, &'static str)> = DEMO_SIRASI
                .iter()
                .flat_map(|a| self.cats.iter().enumerate().filter(|(_, c)| c.is_active() && kedi_core::panel::can_do(&c.pack, a)).map(|(i, _)| (i, *a)))
                .collect();
            if let Some(next) = can.get(self.demo_n % can.len().max(1)) {
                self.tryout.ask(&[*next], &mut None);
            }
            self.demo_n += 1;
        }
        self.demo_i += 1;
    }

    /// Efekt türlerinin açık/kapalı durumu: büyü halkası, havai fişek, çiçek.
    pub fn set_effects(&mut self, ring: bool, firework: bool, flower: bool) {
        self.fx_on = [ring, firework, flower];
    }

    fn queue_fireworks(&mut self) {
        let w = self.w;
        for (i, (fx, fy)) in [(0.25f32, 0.30f32), (0.68, 0.22), (0.45, 0.36)].iter().enumerate() {
            self.fx_queue.push((kedi_core::sprite_efekt::FIREWORK, (w as f32 * fx) as i32, (self.screen_h as f32 * fy) as i32, i as i32 * 750));
        }
    }

    fn queue_rings(&mut self) {
        let (y, sc) = (self.strip_top + self.ground(), self.scale as f32);
        let xs: Vec<i32> = self.cats.iter().filter(|c| c.is_active()).map(|c| (c.x * sc) as i32).collect();
        for x in xs {
            self.fx_queue.push((kedi_core::sprite_efekt::RING, x, y, 0));
        }
    }

    /// Sıradaki hazır efekt: `tür << 32 | (x + 0x8000) << 16 | (y + 0x8000)`; yoksa -1.
    pub fn take_effect(&mut self) -> i64 {
        let Some(i) = self.fx_queue.iter().position(|q| q.3 <= 0) else { return -1 };
        let (k, x, y, _) = self.fx_queue.remove(i);
        ((k as i64) << 32) | (((x.clamp(-0x7FFF, 0x7FFF) + 0x8000) as i64) << 16) | (y.clamp(-0x7FFF, 0x7FFF) + 0x8000) as i64
    }

    /// Tüyleri fark etmiş uyanık kedilere dağıtır: en yakın çift önce, her kediye ayrı tüy.
    /// Tüysüz kalan kedi en yakın tüyü yalnız izler.
    fn share_feathers(&mut self) {
        let hazir: Vec<usize> = (0..self.cats.len()).filter(|&i| !self.cats[i].is_asleep() && self.notice_ms[i] == 0).collect();
        let mut ciftler: Vec<(f32, usize, usize)> = Vec::new();
        for &i in &hazir {
            for (j, f) in self.feathers.iter().enumerate() {
                ciftler.push(((self.cats[i].x - f.x).abs(), i, j));
            }
        }
        ciftler.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut kedi = vec![false; self.cats.len()];
        let mut tuyu = vec![false; self.feathers.len()];
        for &(_, i, j) in &ciftler {
            let f = &self.feathers[j];
            if !kedi[i] && !tuyu[j] && f.lift < tuy::REACH + 60.0 {
                kedi[i] = true;
                tuyu[j] = true;
                self.cats[i].bat(f.x);
            }
        }
        for &(_, i, j) in &ciftler {
            if !kedi[i] {
                kedi[i] = true;
                self.cats[i].gaze(self.feathers[j].x);
            }
        }
    }

    fn ground(&self) -> i32 {
        self.h - ALT_PAY
    }

    /// Sahneyi `out` (RGBA, önceden çarpılmış alfa, `w*h*4` bayt) tamponuna çizer. Sahne önceki çizimle
    /// aynıysa dokunmaz ve `false` döner.
    pub fn render(&mut self, out: &mut [u8]) -> bool {
        let need = (self.w * self.h * 4) as usize;
        if out.len() < need {
            return false;
        }
        let refs: Vec<&Cat> = self.cats.iter().collect();
        let key = render_key_scene(&refs, Some(&self.world), self.w as u32, self.h as u32, self.scale as f32, self.ground(), self.eff.opacity);
        let dim = self.dim_pct();
        let key = key ^ (dim as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        if self.shock_ms == 0 && self.last_key == Some(key) {
            return false;
        }
        let bgra = render_scene_with(&refs, Some(&self.world), self.w as u32, self.h as u32, self.scale as f32, self.ground(), self.eff.opacity, self.shadow_pct);
        for (o, p) in out[..need].chunks_exact_mut(4).zip(bgra.chunks_exact(4)) {
            o[0] = (p[2] as u32 * dim / 100) as u8;
            o[1] = (p[1] as u32 * dim / 100) as u8;
            o[2] = (p[0] as u32 * dim / 100) as u8;
            o[3] = p[3];
        }
        if self.shock_ms > 0 {
            let xs: Vec<f32> = self.cats.iter().map(|c| c.x).collect();
            efekt::sparks(&mut out[..need], self.w, self.h, self.scale as f32, self.ground(), &xs, self.frames, self.shock_ms, false);
        }
        self.last_key = Some(key);
        true
    }

    /// Dokunma (ekran pikseli, sol üst orijin): kediye dokunulduysa okşanır, değilse kediler oraya ilgi gösterir.
    /// Kedi okşandıysa `true` döner (kabuk mırlama titreşimi verir).
    pub fn touch(&mut self, x: f32, y: f32) -> bool {
        let (px, py) = (x as i32, y as i32 - self.strip_top);
        let refs: Vec<&Cat> = self.cats.iter().collect();
        if let Some(i) = hit_test(&refs, self.scale as f32, self.ground(), px, py) {
            let g = if self.feat_gestures { self.taps.tap(self.clock_ms) } else { Gesture::Pet };
            self.cats[i].nudge();
            etkilesim::apply(&mut self.cats[i], g);
            return matches!(g, Gesture::Pet | Gesture::Play);
        }
        // Objeye dokunma: en yakın kedi oraya gider ve objeyle ilgili eylemi yapar.
        // Hareketler kapalıyken de boş kap doldurulabilsin.
        {
            let sc = self.scale as f32;
            let gx = x / sc;
            let up = (self.ground() - py) as f32 / sc;
            let hedef = self.world.infos().into_iter().find(|o| (gx - o.x).abs() <= o.half_w + 4.0 && up >= 0.0 && up <= o.lift + o.h + 4.0 && (self.feat_gestures || o.fill > 0));
            if let Some(o) = hedef {
                let eylem = match o.role {
                    kedi_core::objeler::Role::Bed => "bed",
                    kedi_core::objeler::Role::Box => "box",
                    kedi_core::objeler::Role::Food => "eat",
                    kedi_core::objeler::Role::Water => "drink",
                    kedi_core::objeler::Role::Scratch => "scratch",
                    kedi_core::objeler::Role::Sun => "sun",
                    kedi_core::objeler::Role::Butterfly => "butterfly",
                    kedi_core::objeler::Role::Ball => "ball",
                    kedi_core::objeler::Role::Pool => "pool",
                };
                let en_yakin = self
                    .cats
                    .iter()
                    .enumerate()
                    .min_by(|a, b| (a.1.x - o.x).abs().partial_cmp(&(b.1.x - o.x).abs()).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(i, _)| i);
                if o.fill > 0 {
                    // Boş kap yalnız dolar; yemeleri için dolu kaba ayrıca dokunulur.
                    self.world.refill(&o.id);
                    self.last_key = None;
                    return false;
                }
                if let Some(i) = en_yakin {
                    self.world.release(&o.id);
                    let infos = self.world.infos();
                    self.cats[i].feed_objects(&infos);
                    self.cats[i].request_action(eylem);
                    return false;
                }
            }
        }
        // Şeridin üstündeki boşluğa dokunma: oradan bir tüy süzülür.
        if self.feat_gestures && py < self.h - self.calm_h {
            let (mn, mx) = Self::range(self.game_w);
            let sc = self.scale as f32;
            let lift = (self.ground() - py) as f32 / sc;
            self.drop_feather((x / sc).clamp(mn, mx), lift);
            return false;
        }
        // Boş zemine dokunuş: çiçek biter (en çok iki, kısa aralıkla).
        if self.fx_on[2] && self.fx_flower_cd_ms == 0 && self.fx_queue.iter().filter(|q| q.0 == kedi_core::sprite_efekt::FLOWER).count() < 2 {
            self.fx_flower_cd_ms = 600;
            self.fx_queue.push((kedi_core::sprite_efekt::FLOWER, x as i32, self.strip_top + self.ground(), 0));
        }
        let sc = self.scale as f32;
        self.touch_x = x / sc;
        self.touch_above = (self.ground() - py) as f32 / sc;
        self.touch_ms = DOKUNMA_MS;
        false
    }

    /// Tüy karesinin ekrandaki sol üst köşesi (piksel) ve eğim karesi. Şeridin dışında da olabileceği
    /// için kabuk onu ayrıca çizer.
    pub fn feather(&self) -> Option<(i32, i32, i8)> {
        self.feather_at(0)
    }

    pub fn feather_at(&self, sira: usize) -> Option<(i32, i32, i8)> {
        let f = self.feathers.get(sira)?;
        let sc = self.scale as f32;
        let yari = tuy::SIZE as f32 / 2.0;
        // Kare merkezi: tüyün ortası zeminden `lift + pay` yukarıda.
        let pay = if f.landed() { 3.0 } else { tuy::H as f32 / 2.0 };
        let x = ((f.x - yari) * sc) as i32;
        let y = self.strip_top + self.ground() - ((f.lift + pay + yari) * sc) as i32;
        Some((x, y, f.tilt()))
    }

    pub fn scale(&self) -> u32 {
        self.scale
    }

    /// Uzun aradan sonra ana ekrana dönüldü.
    pub fn welcome(&mut self) {
        etkilesim::welcome(&mut self.cats);
        if self.fx_on[0] {
            self.queue_rings();
        }
    }

    /// Kelebek açıkken kaç tane uçsun (1 ile 5).
    pub fn set_butterflies(&mut self, n: u8) {
        self.settings.butterflies = n;
        let (mn, mx) = Self::range(self.game_w);
        self.world.sync(&self.settings, self.world.visible, mn, mx);
    }

    /// Açıkken boş kap dokununca dolar; kendiliğinden dolması saatler sürer.
    pub fn set_manual_refill(&mut self, on: bool) {
        self.world.refill_after_ms = if on { ELLE_DOLUM_MS } else { kedi_core::objeler::REFILL_MS };
    }

    /// Ayar önizlemesi: dokunulan yerdeki objeyi tutar.
    pub fn grab(&mut self, x: f32, y: f32) -> bool {
        let gx = x / self.scale as f32;
        let up = (self.ground() - (y as i32 - self.strip_top)) as f32 / self.scale as f32;
        self.drag = self
            .world
            .infos()
            .into_iter()
            .filter(|o| o.role != kedi_core::objeler::Role::Butterfly)
            .find(|o| (gx - o.x).abs() <= o.half_w + 4.0 && up >= -4.0 && up <= o.lift + o.h + 4.0)
            .map(|o| o.id);
        self.world.edit = self.drag.is_some();
        self.drag.is_some()
    }

    pub fn drag_to(&mut self, x: f32) {
        let (mn, mx) = Self::range(self.game_w);
        if let Some(id) = &self.drag {
            self.world.move_to(id, (x / self.scale as f32).clamp(mn, mx), 0.0);
        }
    }

    /// Bırakır; `"kimlik@oran"` döner (kabuk kaydeder), tutulan yoksa boş.
    pub fn drop_object(&mut self) -> String {
        self.world.edit = false;
        let (mn, mx) = Self::range(self.game_w);
        let Some(id) = self.drag.take() else { return String::new() };
        match self.world.get(&id) {
            Some(o) => format!("{id}@{:.3}", ((o.x - mn) / (mx - mn)).clamp(0.0, 1.0)),
            None => String::new(),
        }
    }

    /// Kabuk saat ve pil bilgisini bildirir. Negatif değer: bilinmiyor.
    pub fn set_environment(&mut self, hour: i32, battery_pct: i32, charging: bool) {
        let env = kedi_core::ortam::Environment {
            hour: u8::try_from(hour).ok().filter(|h| *h < 24),
            battery_pct: u8::try_from(battery_pct).ok().filter(|p| *p <= 100),
            charging,
        };
        self.hour = env.hour;
        for c in self.cats.iter_mut() {
            c.set_environment(env);
        }
        // Şarja yeni takıldı: şok, sonra koşuşturma. Açılışta zaten takılıysa tetiklenmez.
        // Saat başı: ekran açıkken saat değişirse (uzun aradan dönüşte değil) gündüz saatlerinde havai fişek.
        let now = std::time::Instant::now();
        let kesintisiz = self.last_env_at.map(|t| now.duration_since(t).as_secs() < 30).unwrap_or(false);
        if let (Some(onceki), Some(simdi)) = (self.last_hour, env.hour) {
            if kesintisiz && onceki != simdi && (8..=22).contains(&simdi) && self.fx_on[1] {
                self.queue_fireworks();
            }
        }
        self.last_hour = env.hour;
        self.last_env_at = Some(now);
        let full = charging && battery_pct >= 100;
        if full && !self.was_full && self.fx_on[1] {
            self.queue_fireworks();
        }
        self.was_full = full;
        let plugged = self.was_charging == Some(false) && charging;
        self.was_charging = Some(charging);
        if plugged && self.feat_shock && self.shock_cd_ms == 0 {
            self.shock_ms = SOK_MS;
            self.shock_cd_ms = SOK_BEKLEME_MS;
            for c in self.cats.iter_mut() {
                c.start_shock(SOK_KOSU_MS);
            }
            self.last_key = None;
        }
    }

    /// Telefon sallandı: kediler şaşırıp sıçrar.
    pub fn shake(&mut self) {
        if !self.feat_gestures {
            return;
        }
        for c in self.cats.iter_mut() {
            c.startle();
        }
        self.last_key = None;
    }

    /// Ana ekran sayfası kaydırıldı: uyuyan kediler uyanır.
    pub fn scrolled(&mut self) {
        if !self.feat_gestures {
            return;
        }
        for c in self.cats.iter_mut() {
            c.nudge_awake();
        }
    }

    /// Özellik anahtarları: eşli eylemler, bakım hareketleri, saat ve pil etkisi, şarj şoku, gece kararması.
    #[allow(clippy::too_many_arguments)]
    pub fn set_features(&mut self, pair: bool, care: bool, clock: bool, shock: bool, dim: bool, gestures: bool, scenes: bool, effects: bool, moods: bool, ambient: bool) {
        self.settings.ambient = ambient;
        self.world.ambient.set_on(ambient && self.world.visible);
        self.feat_gestures = gestures;
        for c in self.cats.iter_mut() {
            c.set_features(pair, care, clock);
            c.set_scenes(scenes);
            c.set_effects(effects, moods);
        }
        self.feat_shock = shock;
        self.feat_dim = dim;
        self.last_key = None;
    }

    /// The festive mode. `hello`: the person has just turned it on, so a short show plays.
    pub fn set_festive(&mut self, on: bool, hello: bool) {
        if on && hello {
            self.world.festive.greet();
        }
        self.settings.festive = on;
        let (mn, mx) = Self::range(self.game_w);
        self.world.festive.set_on(on && self.world.visible, mn, mx);
        self.last_key = None;
    }

    /// The person pressed "Celebrate now".
    pub fn celebrate(&mut self) {
        self.world.festive.celebrate();
        self.last_key = None;
    }

    /// Local date and minute of the day, for the first minutes of a new year.
    pub fn set_date(&mut self, year: i32, month: i32, day: i32, minute: i32) {
        if let (Ok(y), Ok(m), Ok(d), Ok(min)) = (u16::try_from(year), u8::try_from(month), u8::try_from(day), u16::try_from(minute)) {
            self.world.festive.set_date(y, m, d, min);
        }
    }

    /// The wallpaper has just started: the active pets come in from the edge, one after another.
    /// Does nothing when drawn scenes are off (call after `set_features`).
    pub fn arrive(&mut self) {
        for (slot, c) in self.cats.iter_mut().filter(|c| c.is_active()).enumerate() {
            c.arrive(slot);
        }
        self.last_key = None;
    }

    /// Gece kararması çarpanı (yüzde): gündüz 100, gece 78.
    fn dim_pct(&self) -> u32 {
        if !self.feat_dim {
            return 100;
        }
        match self.hour {
            Some(23) | Some(0..=4) => 78,
            Some(20..=22) | Some(5..=6) => 90,
            _ => 100,
        }
    }

    /// Geçiş denetimi: `ad:klip#kare@x`. Ters oynatma dahil ekrandaki gerçek kareyi verir.
    pub fn durum_ayrinti(&self) -> String {
        self.cats.iter().map(|c| format!("{}:{}#{}@{:.2}", c.name, c.clip_name(), c.frame_index(), c.x)).collect::<Vec<_>>().join(" ")
    }

    /// Hata ayıklama: kedilerin o anki klipleri.
    pub fn durum(&self) -> String {
        self.cats.iter().map(|c| format!("{}:{}@{:.0}", c.name, c.clip_name(), c.x)).collect::<Vec<_>>().join(" ")
    }
}
