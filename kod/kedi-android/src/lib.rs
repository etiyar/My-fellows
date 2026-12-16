//! Android canlı duvar kağıdı motoru: Hanım ve Refik'i ekranın altındaki bir şeritte simüle eder ve çizer.
//! Kotlin kabuğu (kod/android) şeridi bitmap olarak yüzeye basar. Çekirdek (kedi-core) platformdan bağımsızdır,
//! bu dosyadaki `Engine` Linux'ta da test edilir. JNI köprüsü `jni.rs` içinde.
use kedi_core::behavior::{update_all, Cat, CursorInfo};
use kedi_core::modlar::{Context, Effective};
use kedi_core::objeler::{ObjEvent, World};
use kedi_core::pack::Pack;
use kedi_core::pet::{seed_for, start_fraction, PetInfo};
use kedi_core::rng::Rng;
use kedi_core::scene::{hit_test, render_key_scene, render_scene_with};
use kedi_core::settings::{FlightArea, Frequency, Settings};
use kedi_core::temperament::Params;
use kedi_core::uygula;
use std::path::Path;
use std::sync::Arc;

pub mod jni;

static VARSAYILAN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/varsayilan_karakterler.zip"));
const SURUM: &str = env!("CARGO_PKG_VERSION");

/// Zemin çizgisi şeridin altından bu kadar ekran pikseli yukarıda.
const ALT_PAY: i32 = 4;
/// Dokunma sonrası kedilerin dokunulan yere ilgi gösterme süresi.
const DOKUNMA_MS: i32 = 2500;
/// Kedilerin yürüme aralığı kenarlardan bu kadar oyun pikseli içeride.
const KENAR: f32 = 56.0;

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
    touch_ms: i32,
    touch_x: f32,
    touch_above: f32,
    last_key: Option<u64>,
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
        settings.scale = scale;
        settings.ball_play = Frequency::Off;
        settings.mouse_play = Frequency::Rare;
        settings.ground_offset = 0;
        settings.ensure_pets(&pets);
        settings.ensure_objects();
        // Dar telefon şeridinde objeler üst üste binmesin: yerleri telefona göre ayarlanır, yalnız seçilenler açılır.
        let acik: Vec<&str> = objects.split(',').map(str::trim).filter(|x| !x.is_empty()).collect();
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
            if matches!(o.id.as_str(), "kutu" | "direk") {
                o.size_pct = 80;
            }
            // Yumak (top) telefonda kapalı: top oyunu yok.
            o.enabled = o.id != "yumak" && acik.contains(&o.id.as_str());
        }
        for pet in &pets {
            let cs = settings.cat_mut(&pet.key);
            cs.size = Some((scale * 10) as u8);
            // Telefonda uçuş yok: şerit alçak kalır.
            cs.area = FlightArea::Ground;
        }
        let ctx = Context { minute: 12 * 60, weekday: 1, app: None };
        let eff = settings.effective(&ctx);
        let mut cats: Vec<Cat> = pets.iter().enumerate().map(|(i, p)| build_cat(&root, p, &settings, i)).collect();
        uygula::apply(&mut cats, &settings, &eff, screen_h);
        let game_w = screen_w as f32 / scale as f32;
        let (mn, mx) = Self::range(game_w);
        for (i, c) in cats.iter_mut().enumerate() {
            c.x = mn + (mx - mn) * start_fraction(i);
        }
        let mut world = World::new();
        world.sync(&settings, eff.objects, mn, mx);
        let base = uygula::overlay_h(&cats, &settings, &eff, screen_h);
        let top = world.top_px(scale);
        let need = if top > 0 { (top + 8 + 15) / 16 * 16 } else { 0 };
        let h = base.max(need).min(screen_h);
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
            touch_ms: 0,
            touch_x: 0.0,
            touch_above: 0.0,
            last_key: None,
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
        for c in self.cats.iter_mut() {
            c.feed_objects(&infos);
        }
        update_all(&mut self.cats, dt, mn, mx);
        for c in self.cats.iter_mut() {
            for ev in c.take_object_events() {
                match ev {
                    ObjEvent::Consumed(id) => self.world.consume(&id),
                }
            }
        }
        self.frames += 1;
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
        let key = render_key_scene(&refs, Some(&self.world), self.w as u32, self.h as u32, self.scale, self.ground(), self.eff.opacity);
        if self.last_key == Some(key) {
            return false;
        }
        let bgra = render_scene_with(&refs, Some(&self.world), self.w as u32, self.h as u32, self.scale, self.ground(), self.eff.opacity, self.shadow_pct);
        for (o, p) in out[..need].chunks_exact_mut(4).zip(bgra.chunks_exact(4)) {
            o[0] = p[2];
            o[1] = p[1];
            o[2] = p[0];
            o[3] = p[3];
        }
        self.last_key = Some(key);
        true
    }

    /// Dokunma (ekran pikseli, sol üst orijin): kediye dokunulduysa okşanır, değilse kediler oraya ilgi gösterir.
    pub fn touch(&mut self, x: f32, y: f32) {
        let (px, py) = (x as i32, y as i32 - self.strip_top);
        let refs: Vec<&Cat> = self.cats.iter().collect();
        let hit = hit_test(&refs, self.scale, self.ground(), px, py);
        if let Some(i) = hit {
            self.cats[i].pet();
            return;
        }
        let sc = self.scale as f32;
        self.touch_x = x / sc;
        self.touch_above = (self.ground() - py) as f32 / sc;
        self.touch_ms = DOKUNMA_MS;
    }

    /// Kabuk saat ve pil bilgisini bildirir. Negatif değer: bilinmiyor.
    pub fn set_environment(&mut self, hour: i32, battery_pct: i32, charging: bool) {
        let env = kedi_core::ortam::Environment {
            hour: u8::try_from(hour).ok().filter(|h| *h < 24),
            battery_pct: u8::try_from(battery_pct).ok().filter(|p| *p <= 100),
            charging,
        };
        for c in self.cats.iter_mut() {
            c.set_environment(env);
        }
    }

    /// Hata ayıklama: kedilerin o anki klipleri.
    pub fn durum(&self) -> String {
        self.cats.iter().map(|c| format!("{}:{}@{:.0}", c.name, c.clip_name(), c.x)).collect::<Vec<_>>().join(" ")
    }
}
