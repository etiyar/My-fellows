//! Ana döngü: iki kediyi yükler, 20 kare/sn simüle eder ve çizer.
use crate::settings_win::{self, SettingsEvent};
use crate::klasor::Watcher;
use crate::tray::{Tray, TrayCmd};
use crate::{autostart, watch, window};
use kedi_core::ambient::Show;
use kedi_core::ball::{self, Ball};
use kedi_core::behavior::{Cat, CursorInfo};
use kedi_core::efekt::{self, SOK_MS};
use kedi_core::etkilesim::{self, Taps};
use kedi_core::ortam::Environment;
use kedi_core::layout::HoverTimer;
use kedi_core::modlar::{Context, Effective};
use kedi_core::behavior::floors::{self, Ledge};
use kedi_core::behavior::together::{Status, Together};
use kedi_core::dene::Dongu;
use kedi_core::panel::CatInfo;
use kedi_core::pack::Pack;
use kedi_core::pet::{seed_for, start_fraction, PetInfo};
use kedi_core::rng::Rng;
use kedi_core::balon::{self, Balon};
use kedi_core::dil::{self, t, tf};
use kedi_core::guncelleme::{kurulum, notice_lines, Denetleyici, Durum, Stage, Surum};

const RELEASES_PAGE: &str = "https://github.com/etiyar/My-fellows/releases/latest";
use kedi_core::objeler::{self, ObjEvent, World};
use kedi_core::scene::{hit_test, obj_rect, render_key_scene, render_scene_with};
use kedi_core::uygula;
use kedi_core::settings::{Frequency, Settings, Toy};
use kedi_core::temperament::Params;
use std::io::Write;
use std::path::{Path, PathBuf};
use kedi_core::layout::{self, Rect, Strip};
use windows_sys::Win32::Foundation::HWND;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

const FRAME_MS: u64 = 50; // 20 kare/sn
const SMOOTH_FRAME_MS: u64 = 16; // fizik görünürken 60 kare/sn
const PET_HOLD_MS: u32 = 1200;
/// Basılı tutarken bu kadar çekilirse (ekran pikseli) ya da bu kadar beklenirse karakter tutulur.
const GRAB_MOVE_PX: i32 = 6;
const GRAB_HOLD_MS: u32 = 250;
/// Bu kadar süre görünmedikten sonra dönünce karşılama.
const AWAY_FOR_GREETING: Duration = Duration::from_secs(10 * 60);
const BOTTOM_PAD: i32 = 4; // zemin çizgisi pencere altından bu kadar yukarıda

fn log(msg: &str) {
    if let Ok(exe) = std::env::current_exe() {
        let p = exe.with_file_name("kedi.log");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}

/// Test modu günlüğü: kedi_test.log (exe yanında). Her satır: saniye, kedi, klip.
fn log_test(msg: &str) {
    if let Ok(exe) = std::env::current_exe() {
        let p = exe.with_file_name("kedi_test.log");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}

fn save_settings(s: &Settings, path: &std::path::Path) {
    if let Err(e) = s.save(path) {
        log(&format!("ayarlar kaydedilemedi: {e}"));
    }
}

/// `.karakter` dosyalarının atıldığı klasör: exe yanında `karakterler`.
fn characters_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .map(|e| e.with_file_name("karakterler"))
        .unwrap_or_else(|| PathBuf::from("karakterler"))
}

/// Dışa aktarılan `.karakter` dosyalarının klasörü. `karakterler` ile karışmaz: orası açılışta içe aktarılır.
fn export_dir() -> PathBuf {
    characters_dir().with_file_name("disa_aktarilan")
}

/// Güncellenen karakterin bir önceki hali.
fn previous_dir() -> PathBuf {
    characters_dir().with_file_name("onceki")
}

/// Bekleyen karakter güncellemeleri, panelin istediği biçimde.
fn pending(w: &Watcher) -> Vec<(String, String)> {
    w.updates().into_iter().map(|u| (u.key, u.name)).collect()
}

/// Kaldırılan karakterlerin klasörü.
fn removed_dir() -> PathBuf {
    characters_dir().with_file_name("kaldirilan")
}

/// Exe'ye gömülü Hanım ve Refik'i exe yanındaki `kediler` klasörüne açar (ilk açılış ya da sürüm güncellemesi).
/// Ayarlar ve kullanıcının eklediği karakterler korunur, ayrıntı `kedi_core::gomulu` içinde.
fn seed_embedded() {
    if std::env::args().nth(1).is_some() {
        return; // klasör elle verildi
    }
    let Some(exe_dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) else {
        return;
    };
    let dir = exe_dir.join("kediler");
    // Geliştirme düzeni: kediler başka bir yerde duruyorsa (ör. depodaki klasör) oraya dokunma.
    if !dir.exists() && find_packs_root().is_some() {
        return;
    }
    crate::gomulu::kur(&dir, &log);
}

fn find_packs_root() -> Option<PathBuf> {
    if let Some(a) = std::env::args().nth(1) {
        return Some(PathBuf::from(a));
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for cand in [
        dir.join("kediler"),
        dir.join("..").join("..").join("..").join("kediler"),
        dir.join("..").join("kediler"),
    ] {
        if !PetInfo::discover(&cand).is_empty() {
            return Some(cand);
        }
    }
    None
}

struct Layout {
    /// Left edge of the strip of screens: game x = 0.
    x: i32,
    /// Top of the window on the main screen.
    y: i32,
    w: i32,
    h: i32,
    scale: u32,
    game_w: f32,
    strip: Strip,
}

impl Layout {
    /// Window top on the screen that holds screen column `x`. Every screen has its own floor.
    fn top(&self, x: i32) -> i32 {
        self.strip.screens[self.strip.at(x)].b - self.h
    }

    /// A place on the main screen, as a fraction of its width (game pixels).
    fn home(&self, frac: f32) -> f32 {
        let m = self.strip.main();
        ((m.l - self.x) as f32 + (m.r - m.l) as f32 * frac) / self.scale.max(1) as f32
    }

    /// Objects stay on the main screen, so their saved places keep their meaning.
    fn object_range(&self) -> (f32, f32) {
        let m = self.strip.main();
        let s = self.scale.max(1) as f32;
        let (from, to) = walk_range((m.r - m.l) as f32 / s);
        let off = (m.l - self.x) as f32 / s;
        (off + from, off + to)
    }
}

fn compute_layout(scale: u32, h: i32, all_screens: bool) -> Layout {
    let strip = layout::strip(&window::monitors(), all_screens);
    let (x, w) = (strip.left(), strip.right() - strip.left());
    Layout { x, y: strip.main().b - h, w, h, scale, game_w: w as f32 / scale.max(1) as f32, strip }
}

/// Shows the window of every screen that is not covered by a full screen program.
fn show_overlays(overlays: &[HWND], strip: &Strip, covered: &[Rect], visible: bool) {
    for (k, &w) in overlays.iter().enumerate() {
        let shown = strip.screens.get(k).is_some_and(|s| !covers(covered, s));
        window::set_visible(w, visible && shown);
    }
}

fn covers(monitors: &[Rect], screen: &Rect) -> bool {
    monitors.iter().any(|m| screen.l >= m.l && screen.l < m.r && screen.t >= m.t && screen.t < m.b)
}

/// Çalışma alanı yüksekliği (ekran pikseli).
fn work_height() -> i32 {
    let (_l, t, _r, b) = window::work_area();
    b - t
}

/// Kedilerin yürüme aralığı (oyun pikseli); objeler bu aralığa yerleşir.
fn walk_range(game_w: f32) -> (f32, f32) {
    (56.0, (game_w - 56.0).max(57.0))
}

/// Room for rockets and jets (game px).
fn sky_top(cats: &[Cat]) -> f32 {
    cats.iter().filter(|c| c.is_active()).map(|c| c.sky().top()).fold(0.0, f32::max)
}

/// Üst pencere yüksekliği: kediler ve görünür objeler (16 pikselin katına yuvarlanır, sık boyut değişmesin).
fn ov_h(cats: &[Cat], settings: &Settings, eff: &Effective, world: &World, scale: u32) -> i32 {
    // Elde ya da düşerken karakter ekranın her yerinde olabilir.
    if cats.iter().any(|c| c.is_active() && c.ledge().is_none() && c.needs_full_height()) {
        let tallest = window::monitors().iter().map(|m| m.work.b - m.work.t).max().unwrap_or(0);
        return work_height().max(tallest).max(64);
    }
    let base = uygula::overlay_h(cats, settings, eff, work_height());
    let top = world.top_px(scale).max((sky_top(cats) * scale as f32) as i32);
    let need = if top > 0 { (top + 8 + (-settings.ground_offset).max(0) + 15) / 16 * 16 } else { 0 };
    base.max(need).min(work_height().max(64))
}

/// The window edges somebody could stand on, front to back.
fn ledges(lay: &Layout, covered: &[Rect], pad: i32) -> Vec<Ledge> {
    let wins = watch::windows();
    let sc = lay.scale.max(1) as f32;
    layout::visible_tops(&wins, &lay.strip.screens, (floors::MIN_WIDTH * sc) as i32)
        .into_iter()
        .filter(|e| !covers(covered, &lay.strip.screens[e.3]))
        .map(|(i, l, r, k)| {
            let (w, s) = (wins[i], lay.strip.screens[k]);
            let game = |x: i32| (x - lay.x) as f32 / sc;
            Ledge {
                id: w.id,
                l: game(l),
                r: game(r),
                h: (s.b - pad - w.rect.t) as f32 / sc,
                room: (w.rect.t - s.t) as f32 / sc,
                win_l: game(w.rect.l),
                win_w: (w.rect.r - w.rect.l) as f32 / sc,
            }
        })
        .collect()
}

/// Topun ekran resmi: yumak sprite'ı; bulunamazsa eski çizgi topu büyütür. (BGRA, genişlik, yükseklik)
fn ball_picture(scale: u32, pct: u16, look: objeler::BallLook) -> (Vec<u8>, i32, i32) {
    if let Some(b) = objeler::ball_image(scale, pct, look) {
        return (b.bgra, b.w, b.h);
    }
    let (px, n) = ball::sprite();
    let s = scale.max(1) as usize;
    let mut big = vec![0u8; n * s * n * s * 4];
    for y in 0..n * s {
        for x in 0..n * s {
            let src = ((y / s) * n + x / s) * 4;
            let dst = (y * n * s + x) * 4;
            big[dst..dst + 4].copy_from_slice(&px[src..src + 4]);
        }
    }
    (big, (n * s) as i32, (n * s) as i32)
}

/// Ekrandaki "yeni sürüm" balonu.
struct BalloonState {
    img: Balon,
    x: i32,
    y: i32,
    until: Instant,
    click: Click,
}

/// What a click on the bubble (outside its close mark) does.
#[derive(Clone, Copy, PartialEq)]
enum Click {
    Install,
    ReleaseNotes,
    Nothing,
}

/// Draws a bubble above the taskbar, at the right edge of the work area.
fn show_balloon(
    hwnd: windows_sys::Win32::Foundation::HWND,
    lines: &[&str],
    click: Click,
    floor_y: i32,
    secs: u64,
) -> BalloonState {
    let img = balon::ciz(lines, 3);
    let (_l, top, right, _b) = window::work_area();
    let x = (right - img.w - 16).max(0);
    let y = (floor_y - img.h - 8).max(top);
    window::present_at(hwnd, &img.bgra, img.w, img.h, x, y);
    window::set_hittable(hwnd, true);
    window::set_visible(hwnd, true);
    window::keep_on_top(hwnd);
    BalloonState { img, x, y, until: Instant::now() + Duration::from_secs(secs), click }
}

/// Messages from the download thread.
enum Install {
    Progress(u8),
    Done(Result<PathBuf, String>),
}

/// Karakterin kurulumu: paket, önizleme karesi ve (varsa) tepsi simgesi için oturuş karesi.
struct Built {
    cat: Cat,
    thumb: Option<kedi_core::pet::Thumb>,
    tray: Option<(Vec<u8>, u32, u32)>,
}

fn build_cat(root: &Path, pet: &PetInfo, settings: &Settings, i: usize) -> Built {
    let name = pet.key.as_str();
    let (seed, frac) = (seed_for(i), start_fraction(i));
    let cs = settings.cat(name);
    let (pack, warns) = Pack::load(&root.join(name).join("paketler").join("temel"));
    for w in warns {
        log(&format!("[{name}] {w}"));
    }
    let thumb = pack.get("sit_breath").and_then(|c| {
        let n = (c.frame_w * c.frame_h * 4) as usize;
        kedi_core::pet::thumbnail(
            &c.rgba[..n],
            c.frame_w,
            c.frame_h,
            kedi_core::panel::Panel::THUMB_W,
            kedi_core::panel::Panel::THUMB_H,
        )
    });
    let tray = pack.get("sit_breath").map(|c| {
        let n = (c.frame_w * c.frame_h * 4) as usize;
        (c.rgba[..n].to_vec(), c.frame_w, c.frame_h)
    });
    let seed = seed
        ^ (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0));
    let mut cat = Cat::new(
        name,
        Arc::new(pack),
        Params::from_temperament(&cs.effective_temperament()),
        Rng::new(seed),
        0.0 + frac * 1000.0,
    );
    cat.apply_settings(&cs);
    cat.sniffs = pet.sniffs;
    Built { cat, thumb, tray }
}

fn cat_infos(cats: &[Cat], names: &[String]) -> Vec<CatInfo> {
    cats.iter()
        .enumerate()
        .map(|(i, c)| {
            let mut info = CatInfo::from_pack(&c.name, names.get(i).unwrap_or(&c.name), &c.pack);
            if c.sniffs {
                kedi_core::panel::relabel_sniff(&mut info.tests);
            }
            info
        })
        .collect()
}

fn shown_name(cats: &[Cat], names: &[String], key: &str) -> String {
    cats.iter().position(|c| c.name == key).and_then(|i| names.get(i)).cloned().unwrap_or_else(|| key.to_string())
}

/// "Dene" sekmesinden gelen eylemleri başlatır; test günlüğü açıksa yazar.
fn dene(cats: &mut [Cat], adim: &[(usize, &'static str)], gunluk: Option<Instant>) {
    for &(i, a) in adim {
        if let Some(c) = cats.get_mut(i) {
            c.try_action(a);
            if let Some(bas) = gunluk {
                log_test(&format!("{:8.1} s  {}  İSTEK {a}", bas.elapsed().as_secs_f32(), c.name));
            }
        }
    }
}

/// The "weather" entry of the test menu: one random show over the first tested pet, however many are tested.
fn test_weather(world: &mut World, cats: &[Cat], adim: &[(usize, &'static str)], on: bool) {
    let Some(&(i, _)) = adim.iter().find(|a| a.1 == "weather") else { return };
    let Some(c) = cats.get(i).filter(|_| on && world.visible) else { return };
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let pick = Rng::new(seed | 1).range_u32(0, Show::ALL.len() as u32 - 1);
    world.ambient.request(Show::ALL[pick as usize], c.x);
}

/// Ayar panelinin karakter listesini, kaldırılanları ve simgeleri güncel durumla eşler.
fn push_panel(
    hwnd: windows_sys::Win32::Foundation::HWND,
    cats: &[Cat],
    names: &[String],
    icons: &[kedi_core::pet::IconStyle],
    thumbs: &[Option<kedi_core::pet::Thumb>],
) {
    let infos = cat_infos(cats, names);
    let removed = kedi_core::karakter::list_removed(&removed_dir());
    settings_win::with_panel(hwnd, |p| {
        p.set_cats(&infos);
        p.set_icons(icons);
        p.set_thumbs(thumbs);
        p.set_removed(removed);
    });
}

fn context(own: windows_sys::Win32::Foundation::HWND) -> Context {
    let (minute, weekday) = watch::local_clock();
    Context { minute, weekday, app: watch::foreground_exe(own) }
}

pub fn run() {
    std::panic::set_hook(Box::new(|info| log(&format!("PANIC: {info}"))));
    window::set_dpi_aware();
    autostart::eski_adi_tasi();

    seed_embedded();
    let Some(root) = find_packs_root() else {
        log("kediler klasörü bulunamadı (exe yanında 'kediler' olmalı)");
        return;
    };
    // Ayarlar: exe yanında kedi_ayarlar.json. Yoksa ya da bozuksa varsayılanlar.
    let settings_path = std::env::current_exe()
        .ok()
        .map(|e| e.with_file_name("kedi_ayarlar.json"))
        .unwrap_or_else(|| PathBuf::from("kedi_ayarlar.json"));
    let (mut settings, settings_warn) = Settings::load(&settings_path);
    if let Some(w) = settings_warn {
        log(&w);
    }
    dil::set_english(settings.language.is_english(window::system_is_turkish()));
    // Yeni `.karakter` dosyaları varsa önce kur.
    let mut watcher = Watcher::default();
    watcher.scan_now(&characters_dir(), &root, &log);
    let mut watch_dir_at = Instant::now();
    // Panelde sorulmuş güncellemeler; açılışta bulunanlar pencere açtırmaz.
    let mut asked = pending(&watcher);
    // Hayvanlar `kediler` klasöründen bulunur: her alt klasör bir hayvandır.
    let pets = PetInfo::discover(&root);
    if pets.is_empty() {
        log("kediler klasöründe hiç hayvan paketi yok");
    }
    settings.ensure_pets(&pets);
    let mut cats: Vec<Cat> = Vec::new();
    let mut tray_icon_src: Option<(Vec<u8>, u32, u32)> = None;
    // Ayar penceresindeki kart önizlemeleri ve simgeleri: cats ile aynı sırada.
    let mut cat_thumbs: Vec<Option<kedi_core::pet::Thumb>> = Vec::new();
    let mut cat_icons: Vec<kedi_core::pet::IconStyle> = Vec::new();
    let mut cat_names: Vec<String> = Vec::new();
    for (i, pet) in pets.iter().enumerate() {
        let b = build_cat(&root, pet, &settings, i);
        if tray_icon_src.is_none() {
            tray_icon_src = b.tray;
        }
        cat_thumbs.push(b.thumb);
        cat_icons.push(pet.icon.clone());
        cat_names.push(pet.name.clone());
        cats.push(b.cat);
    }

    let scale = settings.scale;
    let mut eff: Effective = settings.effective(&Context { minute: watch::local_clock().0, weekday: watch::local_clock().1, app: None });
    uygula::apply(&mut cats, &settings, &eff, work_height());
    let mut world = World::new();
    let mut world_dirty = false;
    let mut lay = compute_layout(scale, ov_h(&cats, &settings, &eff, &world, scale), settings.side_screens);
    {
        let (mn, mx) = lay.object_range();
        world.sync(&settings, eff.objects, mn, mx);
    }
    uygula::apply(&mut cats, &settings, &eff, lay.strip.shortest());
    for (i, c) in cats.iter_mut().enumerate() {
        c.x = lay.home(start_fraction(i));
    }
    // One window per screen; the first one also stands for "our window".
    let main = lay.strip.main();
    let hwnd = window::create_overlay(main.r - main.l, lay.h, main.l, lay.y);
    if hwnd == 0 {
        log("pencere oluşturulamadı");
        return;
    }

    let mut overlays = vec![hwnd];
    for s in lay.strip.screens.iter().skip(1) {
        overlays.push(window::create_overlay(s.r - s.l, lay.h, s.l, s.b - lay.h));
    }
    // What each window shows now, so that an unchanged screen is not drawn again.
    let mut shown: Vec<Vec<u8>> = Vec::new();
    // The monitors that full screen programs cover.
    let mut full_screens = watch::FullScreens::default();
    let mut covered: Vec<Rect> = Vec::new();

    // Oyun topu: kendi küçük penceresi var, ekranın her yüksekliğinde olabilir.
    let ball_hwnd = window::create_overlay(1, 1, 0, 0);
    let mut ball: Option<Ball> = None;
    let mut ball_img: (u32, u16, Vec<u8>, i32, i32) = (0, 0, Vec::new(), 0, 0);
    let mut ball_look = objeler::BallLook::DURGUN;
    // Fareyle taşıma: basılan karakter, basış yeri ve süresi; tutulan karakter.
    let mut press: Option<(usize, i32, i32, u32)> = None;
    let mut held: Option<usize> = None;
    let mut last_hit: Option<usize> = None;
    let mut carry_layout = false;
    let mut perch_at: Vec<Ledge> = Vec::new();
    let mut perch_moved = Instant::now().checked_sub(Duration::from_secs(9)).unwrap_or_else(Instant::now);
    // One small window for every window edge with pets on it: (its window, the edge, the last picture).
    let mut perches: Vec<(HWND, Option<(u64, i32)>, Option<u64>)> = Vec::new();
    let mut ambient_top = 0.0f32;
    let mut ball_was_down = false;
    let mut ball_shown = false;
    let mut ball_hittable = false;

    // Sürüm denetimi: açılıştan ~20 sn sonra bir kez (ayar açıksa). Yalnız sürüm numarası sorulur.
    let version = env!("CARGO_PKG_VERSION").to_string();
    let upd = Denetleyici::new();
    let app_start = Instant::now();
    let mut upd_pending = settings.update_check;
    let mut upd_manual = false;
    let mut upd_prev = Durum::Bekliyor;
    // Önceki güncellemeden kalan eski exe.
    // Its presence means we were just updated; it may still be locked for a moment.
    let mut just_updated = false;
    if let Ok(exe) = std::env::current_exe() {
        let old = kurulum::eski_adi(&exe);
        just_updated = old.exists() && settings.update_announced.as_deref() != Some(version.as_str());
        let _ = std::fs::remove_file(old);
    }
    // "İndir ve kur": arka planda çalışır, sonucu kanaldan gelir.
    let (kur_tx, kur_rx) = std::sync::mpsc::channel::<Install>();
    let mut kuruluyor = false;
    let mut kur_istendi = false;
    // Set once the new exe is in place: the time at which to restart into it.
    let mut restart: Option<(Instant, PathBuf)> = None;
    let mut progress_hidden = false;
    let mut upd_release: Option<Surum> = None;
    let balloon_hwnd = window::create_overlay(1, 1, 0, 0);
    window::set_visible(balloon_hwnd, false);
    let mut balloon: Option<BalloonState> = None;
    let mut balloon_was_down = false;
    // Obje düzenleme: sürüklenen obje (kimlik, imleçle fark x, imleçle fark yükseklik).
    let mut drag: Option<(String, f32, f32)> = None;
    // Tıklama ritmi, ortam (saat, pil) ve şarj şoku.
    let mut taps = Taps::default();
    let mut click_was_down = false;
    let mut env_at: Option<Instant> = None;
    let mut was_charging: Option<bool> = None;
    let mut shock_ms: i32 = 0;
    let mut frame_no: u64 = 0;
    let mut away_since: Option<Instant> = None;
    for c in cats.iter_mut() {
        c.set_features(settings.pair_play, settings.self_care, settings.clock_behaviour);
        c.set_scenes(settings.scenes);
        c.set_effects(settings.effects, settings.mood_signs);
    }
    // Only at program start: the enabled pets come in from the edge, one after another.
    if settings.scenes {
        for (slot, c) in cats.iter_mut().filter(|c| settings.cat(&c.name).enabled).enumerate() {
            c.arrive(slot);
        }
    }
    let mut edit_was_down = false;

    let (icon_rgba, iw, ih) = tray_icon_src.unwrap_or((vec![255; 16 * 16 * 4], 16, 16));
    let settings_hwnd = settings_win::create(&settings, &cat_infos(&cats, &cat_names), &cat_icons, &cat_thumbs, autostart::is_enabled());
    settings_win::with_panel(settings_hwnd, |p| {
        p.set_removed(kedi_core::karakter::list_removed(&removed_dir()));
        p.set_active_mode(&eff.mode);
        p.set_add_status(&watcher.status());
        p.set_character_updates(pending(&watcher));
    });
    let tray = match Tray::new(icon_rgba, iw, ih) {
        Ok(t) => Some(t),
        Err(e) => {
            log(&format!("tepsi simgesi oluşturulamadı: {e}"));
            None
        }
    };
    let mut tray_durum = None;
    let mut eff_dirty = true;
    let mut last_ctx = Instant::now();

    let mut paused = false;
    let mut test_mode = false;
    // "Dene" sekmesindeki sırayla deneme.
    let mut dongu: Option<Dongu> = None;
    // A scene from the "Together" part, on its way.
    let mut show: Option<Together> = None;
    let mut test_start = Instant::now();
    let mut test_last: Vec<String> = vec![String::new(); cats.len()];
    let mut hidden = false;
    let mut suspended_hidden = false;
    let mut hover = HoverTimer::new();
    let mut hittable: Option<usize> = None;
    let mut last = Instant::now();
    let mut last_top = Instant::now();
    // Son çizilen sahnenin özeti: değişmediyse çizim ve ekrana verme atlanır.
    let mut last_key: Option<u64> = None;
    let mut last_watch = Instant::now()
        .checked_sub(Duration::from_secs(10))
        .unwrap_or_else(Instant::now);
    let mut suspended = false;
    let mut last_cursor = window::cursor_pos();
    // Yavaş hareketi de yakalamak için 120 ms'lik pencerede toplam yol.
    let mut move_acc: i32 = 0;
    let mut move_t: u32 = 0;
    let mut cursor_moving = false;

    'main: loop {
        if !window::pump() {
            break;
        }
        if let Some(t) = &tray {
            // Menüdeki karakter ve mod düğmeleri güncel kalsın.
            let durum = (
                cats.iter().zip(&cat_names).map(|(c, ad)| (ad.clone(), settings.cat(&c.name).enabled)).collect::<Vec<_>>(),
                settings.modes.iter().map(|m| m.name.clone()).collect::<Vec<_>>(),
                settings.mode.as_ref().and_then(|n| settings.modes.iter().position(|m| &m.name == n)),
                dil::is_english(),
            );
            if tray_durum.as_ref() != Some(&durum) {
                t.set_state(durum.0.clone(), durum.1.clone(), durum.2);
                tray_durum = Some(durum);
            }
            while let Some(cmd) = t.poll() {
                match cmd {
                    TrayCmd::Quit => break 'main,
                    TrayCmd::Cat(i) => {
                        if let Some(c) = cats.get(i) {
                            let on = !settings.cat(&c.name).enabled;
                            settings.cat_mut(&c.name.clone()).enabled = on;
                            if let Some(c) = cats.get_mut(i) {
                                c.apply_settings(&settings.cat(&c.name));
                                if on {
                                    c.x = lay.home(start_fraction(i));
                                }
                            }
                            last_key = None;
                            save_settings(&settings, &settings_path);
                            let snap = settings.clone();
                            settings_win::with_panel(settings_hwnd, |p| p.sync(&snap, autostart::is_enabled()));
                            dongu = None;
                            eff_dirty = true;
                        }
                    }
                    TrayCmd::Mode(sel) => {
                        settings.mode = sel.and_then(|i| settings.modes.get(i)).map(|m| m.name.clone());
                        save_settings(&settings, &settings_path);
                        let snap = settings.clone();
                        settings_win::with_panel(settings_hwnd, |p| p.sync(&snap, autostart::is_enabled()));
                        eff_dirty = true;
                    }
                    TrayCmd::TogglePause => {
                        paused = !paused;
                        t.set_paused_label(paused);
                    }
                    TrayCmd::ToggleHide => {
                        hidden = !hidden;
                        t.set_hidden_label(hidden);
                        show_overlays(&overlays, &lay.strip, &covered, !hidden && !suspended_hidden && !eff.hidden);
                    }
                    TrayCmd::OpenSettings | TrayCmd::OpenTests => {
                        let apps = watch::running_apps();
                        let dene = matches!(cmd, TrayCmd::OpenTests);
                        settings_win::with_panel(settings_hwnd, |p| {
                            p.set_running_apps(apps);
                            if dene {
                                p.set_tab(kedi_core::panel::Tab::Dene);
                                p.scroll(-10_000);
                            }
                        });
                        settings_win::open(settings_hwnd);
                    }
                    TrayCmd::ToggleEditObjects => {
                        world.edit = !world.edit;
                        t.set_edit_objects_checked(world.edit);
                        drag = None;
                        last_key = None;
                    }
                    TrayCmd::Update => {
                        if upd_release.is_some() {
                            kur_istendi = true;
                        } else {
                            upd_manual = true;
                            upd.baslat(version.clone(), format!("MyFellows/{version}"));
                        }
                    }
                }
            }
        }
        let mut new_keys: Vec<String> = Vec::new();
        while let Some(ev) = settings_win::poll() {
            match ev {
                SettingsEvent::Size(i, v) => {
                    if let Some(c) = cats.get(i) {
                        settings.cat_mut(&c.name.clone()).size = Some(v);
                        save_settings(&settings, &settings_path);
                        eff_dirty = true;
                    }
                }
                SettingsEvent::Area(i, a) => {
                    if let Some(c) = cats.get(i) {
                        settings.cat_mut(&c.name.clone()).area = a;
                        save_settings(&settings, &settings_path);
                        eff_dirty = true;
                    }
                }
                SettingsEvent::Opacity(_)
                | SettingsEvent::GroundOffset(_)
                | SettingsEvent::ModeSelect(_)
                | SettingsEvent::ModeSet(_)
                | SettingsEvent::ModeAdd(_)
                | SettingsEvent::ModeRemove(_)
                | SettingsEvent::RuleSet(..)
                | SettingsEvent::RuleAdd(_)
                | SettingsEvent::RuleRemove(_) => {
                    // Panel olayı kendi kopyasına zaten uyguladı; toplu alanları oradan alırız.
                    let mut snap: Option<Settings> = None;
                    settings_win::with_panel(settings_hwnd, |p| snap = Some(p.settings().clone()));
                    if let Some(sn) = snap {
                        settings.modes = sn.modes;
                        settings.rules = sn.rules;
                        settings.mode = sn.mode;
                        settings.opacity = sn.opacity;
                        settings.ground_offset = sn.ground_offset;
                        save_settings(&settings, &settings_path);
                        eff_dirty = true;
                    }
                }
                SettingsEvent::Profile(i, p) => {
                    if let Some(c) = cats.get_mut(i) {
                        let key = c.name.clone();
                        settings.cat_mut(&key).set_profile(p);
                        c.apply_settings(&settings.cat(&key));
                        save_settings(&settings, &settings_path);
                    }
                }
                SettingsEvent::Trait(i, idx, v) => {
                    if let Some(c) = cats.get_mut(i) {
                        let key = c.name.clone();
                        settings.cat_mut(&key).set_trait(idx, v);
                        c.apply_settings(&settings.cat(&key));
                        save_settings(&settings, &settings_path);
                    }
                }
                SettingsEvent::Action(i, action, on) => {
                    if let Some(c) = cats.get_mut(i) {
                        let key = c.name.clone();
                        settings.cat_mut(&key).actions.set(action, on);
                        c.apply_settings(&settings.cat(&key));
                        save_settings(&settings, &settings_path);
                    }
                }
                SettingsEvent::Enabled(i, on) => {
                    if let Some(c) = cats.get_mut(i) {
                        let key = c.name.clone();
                        settings.cat_mut(&key).enabled = on;
                        c.apply_settings(&settings.cat(&key));
                        if on {
                            // Yeniden açılan hayvan, kendi başlangıç yerinde belirir.
                            c.x = lay.home(start_fraction(i));
                        }
                        save_settings(&settings, &settings_path);
                        eff_dirty = true;
                    }
                }
                SettingsEvent::MousePlay(f) => {
                    settings.mouse_play = f;
                    eff_dirty = true;
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::Strafe(f) => {
                    settings.strafe = f;
                    eff_dirty = true;
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::BallPlay(f) => {
                    settings.ball_play = f;
                    eff_dirty = true;
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::Toy(t) => {
                    settings.toy = t;
                    ball = None; // the other one takes its place
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::ObjectEnabled(..)
                | SettingsEvent::ObjectSize(..)
                | SettingsEvent::ObjectOpacity(..)
                | SettingsEvent::ObjectReset(_)
                | SettingsEvent::BallSize(_)
                | SettingsEvent::Butterflies(_) => {
                    let mut snap: Option<Settings> = None;
                    settings_win::with_panel(settings_hwnd, |p| snap = Some(p.settings().clone()));
                    if let Some(sn) = snap {
                        settings.objects = sn.objects;
                        settings.ball_size_pct = sn.ball_size_pct;
                        settings.butterflies = sn.butterflies;
                        save_settings(&settings, &settings_path);
                        world_dirty = true;
                        last_key = None;
                    }
                }
                SettingsEvent::Test(adim) => {
                    dene(&mut cats, &adim, test_mode.then_some(test_start));
                    test_weather(&mut world, &cats, &adim, settings.ambient);
                }
                SettingsEvent::Together(root) => {
                    if show.take().is_some_and(|s| s.owns_ball()) {
                        ball = None;
                    }
                    let mut first = None;
                    settings_win::with_panel(settings_hwnd, |p| first = p.tested_key());
                    let (lo, hi) = walk_range(lay.game_w);
                    let said = match Together::new(&mut cats, &root, first.as_deref(), lo, hi) {
                        Ok(s) => {
                            show = Some(s);
                            t("Yerlerine geliyorlar...").to_string()
                        }
                        Err(why) => why.text(|k| shown_name(&cats, &cat_names, k)),
                    };
                    settings_win::with_panel(settings_hwnd, |p| p.set_together_status(&said));
                }
                SettingsEvent::TestCycle(adimlar) => {
                    dongu = (!adimlar.is_empty()).then(|| Dongu::new(adimlar));
                }
                SettingsEvent::TestMode(on) => {
                    test_mode = on;
                    for c in cats.iter_mut() {
                        c.set_test_mode(on);
                    }
                    if on {
                        test_start = Instant::now();
                        for l in test_last.iter_mut() {
                            l.clear();
                        }
                        log_test("--- test modu açıldı ---");
                    } else {
                        log_test("--- test modu kapandı ---");
                    }
                }
                SettingsEvent::EditObjects => {
                    world.edit = !world.edit;
                    drag = None;
                    last_key = None;
                    if let Some(t) = &tray {
                        t.set_edit_objects_checked(world.edit);
                    }
                }
                SettingsEvent::UpdateCheck(on) => {
                    settings.update_check = on;
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::Celebrate => world.festive.celebrate(),
                SettingsEvent::UpdateNow => {
                    upd_manual = true;
                    upd.baslat(version.clone(), format!("MyFellows/{version}"));
                }
                SettingsEvent::Autostart(on) => autostart::set_enabled(on),
                SettingsEvent::Extra(x, on) => {
                    x.set(&mut settings, on);
                    save_settings(&settings, &settings_path);
                    for c in cats.iter_mut() {
                        c.set_features(settings.pair_play, settings.self_care, settings.clock_behaviour);
                        c.set_scenes(settings.scenes);
                        c.set_effects(settings.effects, settings.mood_signs);
                    }
                    if !settings.shock_effect {
                        shock_ms = 0;
                    }
                    env_at = None;
                    last_key = None;
                    if x == kedi_core::panel::Extra::Festive && on {
                        world.festive.greet();
                    }
                    if matches!(x, kedi_core::panel::Extra::Ambient | kedi_core::panel::Extra::Festive) {
                        world_dirty = true;
                    }
                    if x == kedi_core::panel::Extra::Screens {
                        window::LAYOUT_DIRTY.store(true, Ordering::Relaxed);
                    }
                }
                SettingsEvent::Export(i) => {
                    if let Some(c) = cats.get(i) {
                        let dir = export_dir();
                        let _ = std::fs::create_dir_all(&dir);
                        let out = dir.join(format!("{}.karakter", c.name));
                        match kedi_core::karakter::export(&root, &c.name, &out) {
                            Ok(()) => {
                                log(&format!("karakter dışa aktarıldı: {}", out.display()));
                                window::open_folder(&dir);
                            }
                            Err(e) => log(&format!("dışa aktarılamadı ({}): {e}", c.name)),
                        }
                    }
                }
                SettingsEvent::Remove(i) => {
                    if i < cats.len() {
                        let key = cats[i].name.clone();
                        let aside = removed_dir();
                        // Klasör silinmez, `kaldirilan` altına taşınır. Dışa aktarılmış `.karakter`
                        // dosyası da taşınır, yoksa açılışta yeniden kurulurdu.
                        match kedi_core::karakter::remove(&root, &key, &aside) {
                            Ok(to) => log(&format!("karakter kaldırıldı: {key} (arayüzden geri alınabilir: {})", to.display())),
                            Err(e) => log(&format!("karakter kaldırılamadı ({key}): {e}")),
                        }
                        if let Some(p) = kedi_core::karakter::move_export_aside(&characters_dir(), &key, &aside) {
                            log(&format!("kurulum dosyası kenara alındı: {}", p.display()));
                        }
                        settings.cats.remove(&key);
                        cats.remove(i);
                        cat_names.remove(i);
                        cat_icons.remove(i);
                        cat_thumbs.remove(i);
                        if i < test_last.len() {
                            test_last.remove(i);
                        }
                        save_settings(&settings, &settings_path);
                        dongu = None;
                        push_panel(settings_hwnd, &cats, &cat_names, &cat_icons, &cat_thumbs);
                        eff_dirty = true;
                        last_key = None;
                    }
                }
                SettingsEvent::Restore(name) => {
                    match kedi_core::karakter::restore(&removed_dir(), &name, &root) {
                        Ok(key) => {
                            log(&format!("karakter geri alındı: {key}"));
                            new_keys.push(key);
                        }
                        Err(e) => {
                            log(&format!("karakter geri alınamadı ({name}): {e}"));
                            dongu = None;
                            push_panel(settings_hwnd, &cats, &cat_names, &cat_icons, &cat_thumbs);
                        }
                    }
                }
                SettingsEvent::Language(l) => {
                    settings.language = l;
                    save_settings(&settings, &settings_path);
                    dil::set_english(l.is_english(window::system_is_turkish()));
                    settings_win::retitle(settings_hwnd);
                    dongu = None;
                    push_panel(settings_hwnd, &cats, &cat_names, &cat_icons, &cat_thumbs);
                    if let Some(tr) = &tray {
                        match &upd_release {
                            Some(sv) => tr.set_update_label(&tf("Yeni sürüm var: {} (indir ve kur)", &[&sv.etiket])),
                            None => tr.set_update_label(""),
                        }
                    }
                    // Sürüm yazısı yeni dilde bir sonraki turda yeniden yazılır.
                    upd_prev = Durum::Bekliyor;
                }
                SettingsEvent::CharacterUpdate(key, evet) => {
                    let dosya = watcher.take_update(&key).filter(|_| evet);
                    if let Some(dosya) = dosya {
                        match kedi_core::karakter::update_file(&dosya, &root, &previous_dir()) {
                            Ok(key) => {
                                log(&format!("karakter güncellendi: {key} (eskisi: {})", previous_dir().join(&key).display()));
                                // Aynı yerde, aynı ayarlarla yeni paketle sürer.
                                if let (Some(i), Some(pet)) =
                                    (cats.iter().position(|c| c.name == key), PetInfo::discover(&root).into_iter().find(|p| p.key == key))
                                {
                                    let mut b = build_cat(&root, &pet, &settings, i);
                                    b.cat.x = cats[i].x;
                                    b.cat.set_features(settings.pair_play, settings.self_care, settings.clock_behaviour);
                                    b.cat.set_scenes(settings.scenes);
                                    b.cat.set_effects(settings.effects, settings.mood_signs);
                                    b.cat.set_test_mode(test_mode);
                                    cat_thumbs[i] = b.thumb;
                                    cat_icons[i] = pet.icon.clone();
                                    cat_names[i] = pet.name.clone();
                                    cats[i] = b.cat;
                                    if held == Some(i) {
                                        held = None;
                                    }
                                    press = None;
                                    env_at = None;
                                }
                                dongu = None;
                                push_panel(settings_hwnd, &cats, &cat_names, &cat_icons, &cat_thumbs);
                                eff_dirty = true;
                                last_key = None;
                            }
                            Err(e) => {
                                log(&format!("karakter güncellenemedi ({key}): {e}"));
                                settings_win::with_panel(settings_hwnd, |p| p.set_add_status(&e));
                            }
                        }
                    }
                }
                SettingsEvent::AddCharacter => {
                    // `.karakter` dosyaları exe yanındaki `karakterler` klasörüne atılır; klasör
                    // izlendiği için uygulama kapanmadan kurulur.
                    let dir = characters_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    window::open_folder(&dir);
                }
            }
        }
        // `karakterler` klasörüne yeni dosya geldi mi: 2 saniyede bir ucuz bakış.
        if watch_dir_at.elapsed() >= Duration::from_secs(2) {
            watch_dir_at = Instant::now();
            new_keys.extend(watcher.poll(&characters_dir(), &root, &log));
            let status = watcher.status();
            let bekleyen = pending(&watcher);
            // Yeni soru geldiyse ayar penceresi açılır, yoksa kimse görmez.
            let yeni_soru = bekleyen.iter().any(|b| !asked.contains(b));
            settings_win::with_panel(settings_hwnd, |p| {
                p.set_add_status(&status);
                p.set_character_updates(bekleyen.clone());
                if yeni_soru {
                    p.set_tab(kedi_core::panel::Tab::Karakterler);
                    p.scroll(-10_000);
                }
            });
            if yeni_soru {
                settings_win::open(settings_hwnd);
            }
            asked = bekleyen;
        }
        // Yeni kurulan ya da geri alınan karakterler, yeniden başlatmadan eklenir.
        if !new_keys.is_empty() {
            let pets_now = PetInfo::discover(&root);
            for key in new_keys.drain(..) {
                if cats.iter().any(|c| c.name == key) {
                    continue;
                }
                let Some(pet) = pets_now.iter().find(|p| p.key == key) else {
                    log(&format!("eklenen karakter okunamadı: {key}"));
                    continue;
                };
                settings.ensure_pets(std::slice::from_ref(pet));
                settings.cat_mut(&key).enabled = true;
                let idx = cats.len();
                let mut b = build_cat(&root, pet, &settings, idx);
                b.cat.x = lay.home(start_fraction(idx));
                b.cat.set_features(settings.pair_play, settings.self_care, settings.clock_behaviour);
                b.cat.set_scenes(settings.scenes);
                b.cat.set_effects(settings.effects, settings.mood_signs);
                b.cat.set_test_mode(test_mode);
                cat_thumbs.push(b.thumb);
                cat_icons.push(pet.icon.clone());
                cat_names.push(pet.name.clone());
                cats.push(b.cat);
                test_last.push(String::new());
                env_at = None;
            }
            save_settings(&settings, &settings_path);
            dongu = None;
            push_panel(settings_hwnd, &cats, &cat_names, &cat_icons, &cat_thumbs);
            eff_dirty = true;
            last_key = None;
        }
        // Etkin mod: ayar değişince hemen, aksi halde saniyede bir (saat ve öndeki uygulama).
        if eff_dirty || last_ctx.elapsed() >= Duration::from_secs(1) {
            last_ctx = Instant::now();
            let e = settings.effective(&context(hwnd));
            if eff_dirty || e != eff {
                eff = e;
                eff_dirty = false;
                uygula::apply(&mut cats, &settings, &eff, lay.strip.shortest());
                world_dirty = true;
                show_overlays(&overlays, &lay.strip, &covered, !hidden && !suspended_hidden && !eff.hidden);
                last_key = None;
                let name = eff.mode.clone();
                settings_win::with_panel(settings_hwnd, |p| p.set_active_mode(&name));
            }
        }
        if world_dirty {
            world_dirty = false;
            let (mn, mx) = lay.object_range();
            world.sync(&settings, eff.objects, mn, mx);
            if ov_h(&cats, &settings, &eff, &world, scale) != lay.h {
                window::LAYOUT_DIRTY.store(true, Ordering::Relaxed);
            }
            last_key = None;
        }
        if window::LAYOUT_DIRTY.swap(false, Ordering::Relaxed) {
            let shortest = layout::strip(&window::monitors(), settings.side_screens).shortest();
            uygula::apply(&mut cats, &settings, &eff, shortest);
            let next = compute_layout(scale, ov_h(&cats, &settings, &eff, &world, scale), settings.side_screens);
            if next.x != lay.x {
                // A screen on the left came or went: keep everyone where they are on the desktop.
                let shift = (lay.x - next.x) as f32 / scale.max(1) as f32;
                for c in cats.iter_mut() {
                    c.shift_x(shift);
                }
                world.ambient.shift_x(shift);
                world.festive.shift_x(shift);
                ball = None;
            }
            let screens_changed = next.strip != lay.strip;
            lay = next;
            while overlays.len() < lay.strip.screens.len() {
                let s = lay.strip.screens[overlays.len()];
                overlays.push(window::create_overlay(s.r - s.l, lay.h, s.l, s.b - lay.h));
            }
            if screens_changed {
                show_overlays(&overlays, &lay.strip, &covered, !hidden && !suspended_hidden && !eff.hidden);
            }
            shown.clear();
            // Pencere burada taşınmaz: eski resim bir an yeni yerde görünürdü. Yer, boy ve resim
            // aşağıda `present_at` ile tek seferde verilir.
            world_dirty = true; // genişlik değişmiş olabilir, objeler yeniden yerleşsin
            last_key = None;
        }

        if std::mem::take(&mut just_updated) {
            let [l1, l2] = notice_lines(&Stage::Updated(version.clone()));
            balloon = Some(show_balloon(balloon_hwnd, &[&l1, &l2], Click::ReleaseNotes, lay.y, 30));
            settings.update_announced = Some(version.clone());
            save_settings(&settings, &settings_path);
        }

        // Sürüm denetimi: ~20 sn sonra bir kez, ya da elle istenince.
        if upd_pending && app_start.elapsed() >= Duration::from_secs(20) {
            upd_pending = false;
            upd.baslat(version.clone(), format!("MyFellows/{version}"));
        }
        if std::mem::take(&mut kur_istendi) && !kuruluyor {
            if let (Some(r), Ok(exe)) = (upd_release.clone(), std::env::current_exe()) {
                kuruluyor = true;
                settings_win::with_panel(settings_hwnd, |p| p.set_update_status(t("İndiriliyor...")));
                if let Some(tr) = &tray {
                    tr.set_update_label(t("İndiriliyor..."));
                }
                let (tx, ajan) = (kur_tx.clone(), format!("MyFellows/{version}"));
                progress_hidden = false;
                let [l1, l2] = notice_lines(&Stage::Downloading(0));
                balloon = Some(show_balloon(balloon_hwnd, &[&l1, &l2], Click::Nothing, lay.y, 600));
                std::thread::spawn(move || {
                    let mut shown = 0;
                    let result = kurulum::indir_ve_kur(&r.etiket, &ajan, &exe, &mut |p| {
                        if p >= shown + 5 || p == 100 {
                            shown = p;
                            let _ = tx.send(Install::Progress(p));
                        }
                    });
                    let _ = tx.send(Install::Done(result.map(|()| exe)));
                });
            }
        }
        let mut failure = None;
        while let Ok(message) = kur_rx.try_recv() {
            match message {
                Install::Progress(p) => {
                    progress_hidden |= balloon.is_none();
                    if !progress_hidden {
                        let [l1, l2] = notice_lines(&Stage::Downloading(p));
                        balloon = Some(show_balloon(balloon_hwnd, &[&l1, &l2], Click::Nothing, lay.y, 600));
                    }
                }
                Install::Done(Ok(exe)) => {
                    let [l1, l2] = notice_lines(&Stage::Installing);
                    balloon = Some(show_balloon(balloon_hwnd, &[&l1, &l2], Click::Nothing, lay.y, 600));
                    // Long enough to read the bubble before the app closes.
                    restart = Some((Instant::now() + Duration::from_secs(4), exe));
                }
                Install::Done(Err(e)) => failure = Some(e),
            }
        }
        if restart.as_ref().is_some_and(|(at, _)| Instant::now() >= *at) {
            if let Some((_, exe)) = restart.take() {
                match std::process::Command::new(exe).spawn() {
                    Ok(_) => break 'main,
                    Err(e) => failure = Some(e.to_string()),
                }
            }
        }
        if let Some(e) = failure {
            kuruluyor = false;
            window::set_visible(balloon_hwnd, false);
            balloon = None;
            // Olmazsa eski yol: sürüm sayfası tarayıcıda açılır.
            log(&format!("güncelleme kurulamadı: {e}"));
            let msg = tf("Kurulamadı: {}", &[&e]);
            settings_win::with_panel(settings_hwnd, |p| p.set_update_status(&msg));
            if let Some(r) = &upd_release {
                window::open_url(&r.adres);
                if let Some(t) = &tray {
                    t.set_update_label(&tf("Yeni sürüm var: {} (indir ve kur)", &[&r.etiket]));
                }
            }
        }
        let ud = upd.durum();
        if ud != upd_prev {
            match &ud {
                Durum::Denetleniyor => {
                    settings_win::with_panel(settings_hwnd, |p| p.set_update_status(t("Denetleniyor...")));
                }
                Durum::Guncel => {
                    let msg = tf("Güncelsin (v{}).", &[&version]);
                    settings_win::with_panel(settings_hwnd, |p| p.set_update_status(&msg));
                }
                Durum::Hata(e) => {
                    log(&format!("sürüm denetimi: {e}"));
                    let msg = tf("Denetlenemedi: {}", &[e]);
                    settings_win::with_panel(settings_hwnd, |p| p.set_update_status(&msg));
                }
                Durum::YeniSurum(sv) => {
                    upd_release = Some(sv.clone());
                    let msg = tf("Yeni sürüm var: {}", &[&sv.etiket]);
                    settings_win::with_panel(settings_hwnd, |p| p.set_update_status(&msg));
                    if let Some(t) = &tray {
                        t.set_update_label(&tf("Yeni sürüm var: {} (indir ve kur)", &[&sv.etiket]));
                    }
                    // Her sürüm için bir kez bildir; elle denetlenince her zaman göster.
                    if upd_manual || settings.update_notified.as_deref() != Some(sv.etiket.as_str()) {
                        let l1 = tf("Yeni sürüm var: {}", &[&sv.etiket]);
                        balloon = Some(show_balloon(balloon_hwnd, &[&l1, t("Kurmak için tıkla")], Click::Install, lay.y, 15));
                        settings.update_notified = Some(sv.etiket.clone());
                        save_settings(&settings, &settings_path);
                    }
                }
                Durum::Bekliyor => {}
            }
            if ud != Durum::Denetleniyor {
                upd_manual = false;
            }
            upd_prev = ud;
        }
        if let Some(b) = &balloon {
            if Instant::now() >= b.until {
                window::set_visible(balloon_hwnd, false);
                balloon = None;
            }
        }

        // Tam ekran ve kilit: yarım saniyede bir bakılır, askıdayken çizim durur.
        if last_watch.elapsed() >= Duration::from_millis(500) {
            last_watch = Instant::now();
            let full = full_screens.update(hwnd);
            // Full screen hides only the screen it covers; with every screen covered, everything rests.
            let now_susp = watch::session_locked() || lay.strip.screens.iter().all(|s| covers(&full, s));
            if now_susp != suspended || full != covered {
                suspended = now_susp;
                suspended_hidden = now_susp;
                covered = full;
                show_overlays(&overlays, &lay.strip, &covered, !hidden && !suspended_hidden && !eff.hidden);
                last = Instant::now();
            }
        }
        if suspended || hidden || paused || eff.hidden {
            away_since.get_or_insert_with(Instant::now);
            if let Some(k) = hittable.take() {
                window::set_hittable(overlays[k], false);
            }
            for p in perches.iter_mut().filter(|p| p.1.is_some()) {
                window::set_visible(p.0, false);
                (p.1, p.2) = (None, None);
            }
            last_key = None; // tekrar görünürken sahne baştan verilsin
            std::thread::sleep(Duration::from_millis(if suspended { 400 } else { 100 }));
            last = Instant::now();
            continue;
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_millis().min(250) as u32;
        last = now;
        if away_since.take().is_some_and(|t| t.elapsed() >= AWAY_FOR_GREETING) && settings.greet {
            etkilesim::welcome(&mut cats);
        }
        // Saat ve pil: 2 saniyede bir. Kablo yeni takıldıysa şok.
        if let Some(d) = dongu.as_mut() {
            if let Some(adim) = d.ilerle(dt) {
                dene(&mut cats, &adim, test_mode.then_some(test_start));
                test_weather(&mut world, &cats, &adim, settings.ambient);
            }
            if d.bitti() {
                dongu = None;
                settings_win::with_panel(settings_hwnd, |p| p.set_cycling(false));
            }
        }
        shock_ms = (shock_ms - dt as i32).max(0);
        frame_no += 1;
        if env_at.map_or(true, |t| t.elapsed() >= Duration::from_secs(2)) {
            env_at = Some(Instant::now());
            let (year, month, day) = watch::local_date();
            world.festive.set_date(year, month, day, watch::local_clock().0);
            let (battery_pct, charging) = watch::power();
            let env = Environment { hour: Some((watch::local_clock().0 / 60) as u8), battery_pct, charging };
            for c in cats.iter_mut() {
                c.set_environment(env);
            }
            // Pili olmayan bilgisayarda şok yok.
            let plugged = battery_pct.is_some() && was_charging == Some(false) && charging;
            was_charging = Some(charging);
            if plugged && settings.shock_effect {
                shock_ms = SOK_MS;
                for c in cats.iter_mut() {
                    c.start_shock(6000);
                }
            }
        }
        // İmleç bilgisi (oyun pikseli): kedilerin fare oyunları için.
        let (mx, my) = window::cursor_pos();
        move_acc += (mx - last_cursor.0).abs() + (my - last_cursor.1).abs();
        last_cursor = (mx, my);
        move_t += dt;
        if move_t >= 120 {
            cursor_moving = move_acc >= 5;
            move_acc = 0;
            move_t = 0;
        }
        let moved = cursor_moving;
        let sc = scale.max(1) as f32;
        // Zemin çizgisi: eksi ofset yukarı çıkarır.
        let pad = BOTTOM_PAD - settings.ground_offset;
        let info = CursorInfo {
            x: (mx - lay.x) as f32 / sc,
            above: ((lay.h - pad) - (my - lay.top(mx))) as f32 / sc,
            moved,
        };
        for c in cats.iter_mut() {
            c.feed_cursor(Some(info));
        }

        // Oyun topu: imleçle tutulur, bırakılınca düşer ve yuvarlanır; en yakın kedi ona koşar.
        // The floor on the screen under screen column `x`.
        let floor_y = |x: i32| lay.top(x) + lay.h - pad;
        if let Some(s) = show.as_mut() {
            let (lo, hi) = walk_range(lay.game_w);
            let st = s.tick(&mut cats, &mut world, &mut ball, dt, lo, hi);
            let said = match &st {
                Status::Coming => t("Yerlerine geliyorlar...").to_string(),
                Status::Playing => t("Oynuyor.").to_string(),
                Status::Over => String::new(),
                Status::Failed(why) => why.text(|k| shown_name(&cats, &cat_names, k)),
            };
            settings_win::with_panel(settings_hwnd, |p| p.set_together_status(&said));
            if matches!(st, Status::Over | Status::Failed(_)) {
                show = None;
                eff_dirty = true; // the pets get their own settings for the toy back
            }
        }
        let show_has_ball = show.as_ref().is_some_and(|s| s.holds_ball());
        let ball_on = eff.ball_play != Frequency::Off || show.as_ref().is_some_and(|s| s.owns_ball());
        if ball_on && ball.is_none() {
            ball = Some(if settings.toy == Toy::Disc { Ball::disc(lay.home(0.5)) } else { Ball::new(lay.home(0.5)) });
        } else if !ball_on {
            ball = None;
        }
        if let (Some(b), Some(r)) = (ball.as_mut(), objeler::ball_radius(settings.ball_size_pct)) {
            b.set_radius(r);
        }
        let look = ball.as_ref().map_or(objeler::BallLook::DURGUN, objeler::BallLook::of);
        if ball_img.0 != scale || ball_img.1 != settings.ball_size_pct || ball_look != look {
            ball_look = look;
            let (px, w, h) = ball_picture(scale, settings.ball_size_pct, look);
            ball_img = (scale, settings.ball_size_pct, px, w, h);
        }
        let (bw, bh) = (ball_img.3, ball_img.4);
        let down = window::left_button_down();
        // Balonu tıklama: kapat düğmesi gizler, başka yer güncellemeyi kurar.
        if let Some(b) = &balloon {
            if down && !balloon_was_down {
                let (px, py) = (mx - b.x, my - b.y);
                if px >= 0 && py >= 0 && px < b.img.w && py < b.img.h {
                    let (kx, ky, kw, kh) = b.img.kapat;
                    if !(px >= kx && px < kx + kw && py >= ky && py < ky + kh) {
                        match b.click {
                            Click::Install => kur_istendi = true,
                            Click::ReleaseNotes => window::open_url(RELEASES_PAGE),
                            Click::Nothing => {}
                        }
                    }
                    window::set_visible(balloon_hwnd, false);
                    balloon = None;
                }
            }
        }
        balloon_was_down = down;
        let mut ball_over = false;
        if let Some(b) = ball.as_mut() {
            let left = lay.x + (b.x() * sc) as i32 - bw / 2;
            let bottom = floor_y(left + bw / 2) - (b.h() * sc) as i32;
            let top = bottom - bh;
            let slop = 4;
            ball_over = !covers(&covered, &lay.strip.screens[lay.strip.at(mx)]) && mx >= left - slop && mx <= left + bw + slop && my >= top - slop && my <= bottom + slop;
            if down && !ball_was_down && ball_over && !b.is_held() && !world.edit {
                b.hold(b.x(), b.h(), dt);
            }
            if b.is_held() && !show_has_ball {
                if down {
                    let gx = ((mx - lay.x) as f32 / sc).clamp(20.0, lay.game_w - 20.0);
                    let gh = ((floor_y(mx) - my) as f32 / sc - bh as f32 / sc / 2.0).max(0.0);
                    b.hold(gx, gh, dt);
                } else {
                    b.release();
                }
            }
            b.update(dt, 20.0, (lay.game_w - 20.0).max(21.0));
            let near = cats
                .iter()
                .enumerate()
                .filter(|(_, c)| c.is_active())
                .min_by(|a, c| {
                    (a.1.x - b.x()).abs().partial_cmp(&(c.1.x - b.x()).abs()).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i);
            for (i, c) in cats.iter_mut().enumerate() {
                c.feed_ball(Some(b.info()), Some(i) == near);
            }
        } else {
            for c in cats.iter_mut() {
                c.feed_ball(None, false);
            }
        }
        ball_was_down = down;

        // Objeler: kap dolumu, kelebek uçuşu; kediler yalnız düzenleme dışında görür.
        let (wmin, wmax) = lay.object_range();
        world.update(dt, wmin, wmax);
        let infos = if world.edit { Vec::new() } else { world.infos() };
        for c in cats.iter_mut() {
            c.set_snow(world.festive.is_on());
            c.feed_objects(&infos);
        }
        // Fareyle taşıma: karakterin üstünde basılı tutup çekince ya da beklerken tutulur, tuş kalkınca bırakılır.
        let (gx, gh) = ((mx - lay.x) as f32 / sc, (floor_y(mx) - my) as f32 / sc);
        if held.is_some_and(|i| i >= cats.len() || !cats[i].is_held()) {
            held = None;
        }
        if down && !click_was_down && !ball_over && !world.edit && settings.gestures {
            press = last_hit.filter(|i| *i < cats.len()).map(|i| (i, mx, my, 0));
        }
        if let Some((i, px, py, ms)) = press {
            let ms = ms + dt;
            if !down || i >= cats.len() {
                // Çekmeden bırakıldı: tıklama sayılır.
                if i < cats.len() {
                    let g = taps.tap(app_start.elapsed().as_millis() as i64);
                    etkilesim::apply(&mut cats[i], g);
                }
                press = None;
            } else if (mx - px).abs().max((my - py).abs()) >= GRAB_MOVE_PX || ms >= GRAB_HOLD_MS {
                cats[i].grab((px - lay.x) as f32 / sc, (floor_y(px) - py) as f32 / sc);
                held = Some(i);
                press = None;
            } else {
                press = Some((i, px, py, ms));
            }
        }
        if let Some(i) = held {
            if down && !hidden && !suspended_hidden && !eff.hidden {
                cats[i].drag_to(gx, gh);
            } else {
                cats[i].let_go();
                held = None;
            }
        }
        let carried = cats.iter().any(|c| c.is_active() && c.ledge().is_none() && c.needs_full_height());
        if carried != carry_layout {
            carry_layout = carried;
            window::LAYOUT_DIRTY.store(true, Ordering::Relaxed); // pencere ekran boyuna çıkar ya da geri iner
        }
        // Weather needs room over the floor, and gives it back when it is over.
        let air_top = world.air_top().max(sky_top(&cats));
        if air_top != ambient_top {
            ambient_top = air_top;
            window::LAYOUT_DIRTY.store(true, Ordering::Relaxed);
        }
        let (walk_min, walk_max) = walk_range(lay.game_w);
        // The list of windows is only read while somebody is up there or could land there.
        let up = settings.windows && cats.iter().any(|c| c.is_active() && (c.ledge().is_some() || c.is_carried()));
        let edges = if up { ledges(&lay, &covered, pad) } else { Vec::new() };
        floors::update_floors(&mut cats, &edges, dt, walk_min, walk_max);
        // Somebody has just begun to fall or has landed: the old picture stays until the window has its new height.
        // The window under somebody is being moved: keep up with it.
        let at: Vec<Ledge> = cats.iter().filter_map(|c| c.ledge().copied()).collect();
        if at.len() == perch_at.len() && at.iter().zip(&perch_at).any(|(a, b)| a.id == b.id && (a.win_l, a.h) != (b.win_l, b.h)) {
            perch_moved = Instant::now();
        }
        perch_at = at;
        let resizing = carry_layout != cats.iter().any(|c| c.is_active() && c.ledge().is_none() && c.needs_full_height());
        world.air(dt, walk_min, walk_max, &cats);
        for c in cats.iter_mut() {
            for ev in c.take_object_events() {
                match ev {
                    ObjEvent::Consumed(id) => world.consume(&id),
                    ObjEvent::Startle(id, x) => world.startle(&id, x as f32),
                    ObjEvent::Rise(id, x) => world.rise(&id, x as f32),
                }
            }
        }
        if let Some(b) = ball.as_mut() {
            for c in cats.iter_mut() {
                if let Some(v) = c.take_kick() {
                    b.kick(v, v.abs());
                }
            }
            b.follow(cats.iter().find_map(|c| c.ball_hold()), dt);
        }

        if test_mode {
            for (i, c) in cats.iter().enumerate() {
                if test_last[i] != c.clip_name() {
                    test_last[i] = c.clip_name().to_string();
                    log_test(&format!(
                        "{:8.1} s  {}  {}  x={:.0}",
                        test_start.elapsed().as_secs_f32(),
                        c.name,
                        c.clip_name(),
                        c.x
                    ));
                }
            }
        }
        // Pets on the floor of the screen; the others have pictures of their own.
        let low: Vec<usize> = (0..cats.len()).filter(|i| cats[*i].ledge().is_none()).collect();
        let refs: Vec<&Cat> = low.iter().map(|i| &cats[*i]).collect();
        let ground = lay.h - pad;
        // imleç yoklaması: kedinin üstündeyse pencere fareyi alır, değilse alttakine geçer
        let (cx, cy) = window::cursor_pos();
        // An unseen pet or ball under a full screen program cannot be touched.
        let unseen = covers(&covered, &lay.strip.screens[lay.strip.at(cx)]);
        let hit = if world.edit || unseen { None } else { hit_test(&refs, scale, ground, cx - lay.x, cy - lay.top(cx)).map(|i| low[i]) };
        // The pets on window edges, edge by edge.
        let mut on_edges: Vec<(Ledge, Vec<usize>)> = Vec::new();
        for (i, c) in cats.iter().enumerate().filter(|(_, c)| c.is_active()) {
            let Some(l) = c.ledge() else { continue };
            match on_edges.iter_mut().find(|e| (e.0.id, e.0.l) == (l.id, l.l)) {
                Some(e) => e.1.push(i),
                None => on_edges.push((*l, vec![i])),
            }
        }
        while perches.len() < on_edges.len() {
            perches.push((window::create_overlay(1, 1, 0, 0), None, None));
        }
        let mut hit = hit;
        let mut perch_hit: Option<usize> = None;
        for (k, (l, who)) in on_edges.iter().enumerate() {
            let floor = floor_y(lay.x + ((l.l + l.r) / 2.0 * sc) as i32) - (l.h * sc).round() as i32;
            let some: Vec<&Cat> = who.iter().map(|i| &cats[*i]).collect();
            // As high as they need, but not over the top of the screen.
            let need = some.iter().map(|c| ((c.canvas_h() as f32 + c.max_alt_px()) * c.size_ratio() * sc) as i32).max().unwrap_or(0) + 60 * scale as i32;
            let above = need.min((l.room * sc) as i32).max(1);
            let h = above + 8 * scale as i32;
            if hit.is_none() && !world.edit && !unseen {
                if let Some(i) = hit_test(&some, scale, above, cx - lay.x, cy - (floor - above)) {
                    (hit, perch_hit) = (Some(who[i]), Some(k));
                }
            }
            // Only the columns around them: a wide window would cost as much as the whole floor.
            let reach = some.iter().map(|c| (c.x * sc) as i32).fold((i32::MAX, i32::MIN), |r, x| (r.0.min(x), r.1.max(x)));
            let side = 260 * scale as i32;
            let (from, to) = (((reach.0 - side).max(0)) / 64 * 64, (reach.1 + side).min(lay.w));
            let key = render_key_scene(&some, None, lay.w as u32, h as u32, scale, above, eff.opacity) ^ ((floor as u64) << 32 | from as u64) ^ ((to as u64) << 16);
            let p = &mut perches[k];
            if p.2 != Some(key) {
                let buf = render_scene_with(&some, None, lay.w as u32, h as u32, scale, above, eff.opacity, 0);
                let part = layout::columns(&buf, lay.w, from, to - from);
                window::present_at(p.0, &part, to - from, h, lay.x + from, floor - above);
                if p.1.is_none() {
                    window::set_visible(p.0, true);
                    window::keep_on_top(p.0);
                }
                (p.1, p.2) = (Some((l.id, l.l as i32)), Some(key));
            }
        }
        if !resizing {
            for p in perches.iter_mut().skip(on_edges.len()).filter(|p| p.1.is_some()) {
                window::set_visible(p.0, false);
                (p.1, p.2) = (None, None);
            }
        }
        // Düzenleme kipi: imleç bir objenin üstünde mi, sürükleme.
        let mut obj_hit: Option<usize> = None;
        if world.edit && world.visible && !unseen {
            let (rx, ry) = (cx - lay.x, cy - lay.top(cx));
            for (i, o) in world.objs.iter().enumerate().rev() {
                let (x, y, w, h) = obj_rect(o, scale, ground);
                if rx >= x && rx < x + w && ry >= y && ry < y + h {
                    obj_hit = Some(i);
                    break;
                }
            }
        }
        if world.edit && drag.is_none() && down && !edit_was_down {
            if let Some(i) = obj_hit {
                let o = &world.objs[i];
                let gx = (cx - lay.x) as f32 / sc;
                let gl = (floor_y(cx) - cy) as f32 / sc;
                drag = Some((o.id.clone(), o.x - gx, o.lift - gl));
            }
        }
        if let Some((id, dx, dl)) = drag.clone() {
            if down && world.edit {
                let gx = (cx - lay.x) as f32 / sc;
                let gl = (floor_y(cx) - cy) as f32 / sc;
                let h_game = world.get(&id).map(|o| o.size_game().1).unwrap_or(0.0);
                let top_lim = ((lay.h - pad) as f32 / sc - h_game - 2.0).clamp(0.0, 600.0);
                world.move_to(&id, (gx + dx).clamp(wmin, wmax), (gl + dl).clamp(0.0, top_lim));
                last_key = None;
            } else {
                // Bırakıldı: konumu ayara yaz (x aralığın oranı, lift oyun pikseli).
                if let Some(o) = world.get(&id) {
                    let (ox, ol) = (o.x, o.lift);
                    if let Some(os) = settings.object_mut(&id) {
                        os.x = ((ox - wmin) / (wmax - wmin).max(1.0)).clamp(0.0, 1.0);
                        os.lift = ol.clamp(0.0, 600.0);
                    }
                    save_settings(&settings, &settings_path);
                    let snap = settings.clone();
                    settings_win::with_panel(settings_hwnd, |p| p.sync(&snap, autostart::is_enabled()));
                }
                drag = None;
            }
        }
        edit_was_down = down;
        last_hit = hit;
        let want_hit = hit.is_some() || obj_hit.is_some() || drag.is_some() || held.is_some() || press.is_some();
        // Only the window under the cursor takes the mouse.
        let want = (want_hit && perch_hit.is_none()).then(|| lay.strip.at(cx));
        for (k, p) in perches.iter().enumerate() {
            window::set_hittable(p.0, perch_hit == Some(k));
        }
        if want != hittable {
            if let Some(k) = hittable {
                window::set_hittable(overlays[k], false);
            }
            if let Some(k) = want {
                window::set_hittable(overlays[k], true);
            }
            hittable = want;
        }
        // Top penceresi: konumu güncelle, üzerindeyken fareyi alsın.
        let show_ball = ball.is_some() && !hidden && !suspended_hidden && !eff.hidden;
        if show_ball != ball_shown {
            ball_shown = show_ball;
            window::set_visible(ball_hwnd, show_ball);
        }
        if let Some(b) = ball.as_ref() {
            let bx = lay.x + (b.x() * sc) as i32 - bw / 2;
            let by = floor_y(bx + bw / 2) - (b.h() * sc) as i32 - bh;
            window::set_visible(ball_hwnd, !covers(&covered, &lay.strip.screens[lay.strip.at(bx + bw / 2)]));
            window::present_at(ball_hwnd, &ball_img.2, bw, bh, bx, by);
            let want = (ball_over && !world.edit) || b.is_held();
            if want != ball_hittable {
                ball_hittable = want;
                window::set_hittable(ball_hwnd, want);
            }
        }
        let pet = hover.update(dt, hit.is_some() && !down, PET_HOLD_MS);
        let key = render_key_scene(&refs, Some(&world), lay.w as u32, lay.h as u32, scale, ground, eff.opacity);
        if !resizing && (shock_ms > 0 || last_key != Some(key)) {
            let mut buf = render_scene_with(&refs, Some(&world), lay.w as u32, lay.h as u32, scale, ground, eff.opacity, settings.shadow_pct);
            if shock_ms > 0 {
                let xs: Vec<f32> = cats.iter().filter(|c| c.is_active()).map(|c| c.x).collect();
                efekt::sparks(&mut buf, lay.w, lay.h, scale, ground, &xs, frame_no, shock_ms, true);
            }
            shown.resize(lay.strip.screens.len(), Vec::new());
            for (k, s) in lay.strip.screens.iter().enumerate() {
                let part = layout::columns(&buf, lay.w, s.l - lay.x, s.r - s.l);
                if shown[k] != part {
                    window::present_at(overlays[k], &part, s.r - s.l, lay.h, s.l, s.b - lay.h);
                    shown[k] = part;
                }
            }
            // Efekt biter bitmez temiz kare çizilsin.
            last_key = if shock_ms > 0 { None } else { Some(key) };
        }
        click_was_down = down;
        if pet {
            if let Some(i) = hit {
                cats[i].pet();
            }
        }
        if last_top.elapsed() >= Duration::from_secs(5) {
            last_top = Instant::now();
            for &w in &overlays {
                window::keep_on_top(w);
            }
            for p in perches.iter().filter(|p| p.1.is_some()) {
                window::keep_on_top(p.0);
            }
            if ball_shown {
                window::keep_on_top(ball_hwnd);
            }
            if balloon.is_some() {
                window::keep_on_top(balloon_hwnd);
            }
        }
        let spent = now.elapsed().as_millis() as u64;
        // Elde sallanırken ve düşerken akıcı, öbür zamanlarda pil ve işlemci dostu.
        let akici = carry_layout || sky_top(&cats) > 0.0 || perch_moved.elapsed() < Duration::from_millis(400) || ball.as_ref().is_some_and(Ball::needs_smooth);
        let frame_ms = if akici { SMOOTH_FRAME_MS } else { FRAME_MS };
        std::thread::sleep(Duration::from_millis(frame_ms.saturating_sub(spent)));
    }
}
