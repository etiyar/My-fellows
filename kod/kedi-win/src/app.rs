//! Ana döngü: iki kediyi yükler, 20 kare/sn simüle eder ve çizer.
use crate::settings_win::{self, SettingsEvent};
use crate::tray::{Tray, TrayCmd};
use crate::{autostart, watch, window};
use kedi_core::ball::{self, Ball};
use kedi_core::behavior::{Cat, CursorInfo};
use kedi_core::layout::{overlay_height, HoverTimer};
use kedi_core::pack::Pack;
use kedi_core::pet::{seed_for, start_fraction, PetInfo};
use kedi_core::rng::Rng;
use kedi_core::scene::{hit_test, render};
use kedi_core::settings::{Frequency, Settings};
use kedi_core::temperament::Params;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

const FRAME_MS: u64 = 50; // 20 kare/sn
const PET_HOLD_MS: u32 = 1200;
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
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    scale: u32,
    game_w: f32,
}

fn compute_layout(scale: u32, max_canvas_h: u32) -> Layout {
    let (l, t, r, b) = window::work_area();
    let _ = t;
    let h = overlay_height(max_canvas_h, scale);
    let w = r - l;
    Layout {
        x: l,
        y: b - h,
        w,
        h,
        scale,
        game_w: w as f32 / scale as f32,
    }
}

pub fn run() {
    std::panic::set_hook(Box::new(|info| log(&format!("PANIC: {info}"))));
    window::set_dpi_aware();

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
    // Yeni `.karakter` dosyaları varsa önce kur.
    for r in kedi_core::karakter::import_dir(&characters_dir(), &root) {
        match r.status {
            kedi_core::karakter::ImportStatus::Imported => log(&format!("karakter kuruldu: {}", r.key)),
            kedi_core::karakter::ImportStatus::AlreadyInstalled => {}
            kedi_core::karakter::ImportStatus::Rejected(why) => {
                log(&format!("karakter kurulamadı ({}): {why}", r.file.display()))
            }
        }
    }
    // Hayvanlar `kediler` klasöründen bulunur: her alt klasör bir hayvandır.
    let pets = PetInfo::discover(&root);
    if pets.is_empty() {
        log("kediler klasöründe hiç hayvan paketi yok");
    }
    settings.ensure_pets(&pets);
    let mut cats: Vec<Cat> = Vec::new();
    let mut tray_icon_src: Option<(Vec<u8>, u32, u32)> = None;
    // Ayar penceresindeki kart önizlemeleri: her hayvanın oturuş karesi.
    let mut cat_thumbs: Vec<Option<kedi_core::pet::Thumb>> = Vec::new();
    let mut max_h = 64u32;
    for (i, pet) in pets.iter().enumerate() {
        let name = pet.key.as_str();
        let (seed, frac) = (seed_for(i), start_fraction(i));
        let cs = settings.cat(name);
        let (pack, warns) = Pack::load(&root.join(name).join("paketler").join("temel"));
        for w in warns {
            log(&format!("[{name}] {w}"));
        }
        for c in pack.clips.values() {
            max_h = max_h.max(c.frame_h);
        }
        cat_thumbs.push(pack.get("sit_breath").and_then(|c| {
            let n = (c.frame_w * c.frame_h * 4) as usize;
            kedi_core::pet::thumbnail(
                &c.rgba[..n],
                c.frame_w,
                c.frame_h,
                kedi_core::panel::Panel::THUMB_W,
                kedi_core::panel::Panel::THUMB_H,
            )
        }));
        if tray_icon_src.is_none() {
            if let Some(c) = pack.get("sit_breath") {
                let n = (c.frame_w * c.frame_h * 4) as usize;
                tray_icon_src = Some((c.rgba[..n].to_vec(), c.frame_w, c.frame_h));
            }
        }
        let pack = Arc::new(pack);
        let seed = seed
            ^ (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0));
        let mut cat = Cat::new(
            name,
            pack,
            Params::from_temperament(&cs.effective_temperament()),
            Rng::new(seed),
            0.0 + frac * 1000.0,
        );
        cat.apply_settings(&cs);
        cat.set_mouse_play(settings.mouse_play);
        cat.set_ball_play(settings.ball_play);
        cats.push(cat);
    }

    let mut scale = settings.scale;
    let mut lay = compute_layout(scale, max_h);
    for (i, c) in cats.iter_mut().enumerate() {
        c.x = lay.game_w * start_fraction(i);
    }
    let hwnd = window::create_overlay(lay.w, lay.h, lay.x, lay.y);
    if hwnd == 0 {
        log("pencere oluşturulamadı");
        return;
    }

    // Oyun topu: kendi küçük penceresi var, ekranın her yüksekliğinde olabilir.
    let ball_hwnd = window::create_overlay(1, 1, 0, 0);
    let mut ball: Option<Ball> = None;
    let mut ball_img: (u32, Vec<u8>) = (0, Vec::new());
    let mut ball_was_down = false;
    let mut ball_shown = false;
    let mut ball_hittable = false;

    let (icon_rgba, iw, ih) = tray_icon_src.unwrap_or((vec![255; 16 * 16 * 4], 16, 16));
    let cat_names: Vec<String> = pets.iter().map(|p| p.name.clone()).collect();
    let cat_keys: Vec<String> = pets.iter().map(|p| p.key.clone()).collect();
    let cat_icons: Vec<_> = pets.iter().map(|p| p.icon.clone()).collect();
    let settings_hwnd = settings_win::create(&settings, &cat_keys, &cat_names, &cat_icons, &cat_thumbs, autostart::is_enabled());
    let tray = match Tray::new(icon_rgba, iw, ih, &cat_names) {
        Ok(t) => Some(t),
        Err(e) => {
            log(&format!("tepsi simgesi oluşturulamadı: {e}"));
            None
        }
    };

    let mut paused = false;
    let mut test_mode = false;
    let mut test_start = Instant::now();
    let mut test_last: Vec<String> = vec![String::new(); cats.len()];
    let mut hidden = false;
    let mut suspended_hidden = false;
    let mut hover = HoverTimer::new();
    let mut hittable = false;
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
            while let Some(cmd) = t.poll() {
                match cmd {
                    TrayCmd::Quit => break 'main,
                    TrayCmd::TogglePause => {
                        paused = !paused;
                        t.set_paused_label(paused);
                    }
                    TrayCmd::ToggleHide => {
                        hidden = !hidden;
                        t.set_hidden_label(hidden);
                        window::set_visible(hwnd, !hidden && !suspended_hidden);
                    }
                    TrayCmd::OpenSettings => settings_win::open(settings_hwnd),
                    TrayCmd::ToggleTest => {
                        test_mode = t.test_checked();
                        for c in cats.iter_mut() {
                            c.set_test_mode(test_mode);
                        }
                        if test_mode {
                            test_start = Instant::now();
                            for l in test_last.iter_mut() {
                                l.clear();
                            }
                            log_test("--- test modu açıldı ---");
                        } else {
                            log_test("--- test modu kapandı ---");
                        }
                    }
                    TrayCmd::Trigger(i, action) => {
                        if let Some(c) = cats.get_mut(i) {
                            c.request_action(action);
                            if test_mode {
                                log_test(&format!(
                                    "{:8.1} s  {}  İSTEK {}",
                                    test_start.elapsed().as_secs_f32(),
                                    c.name,
                                    action
                                ));
                            }
                        }
                    }
                }
            }
        }
        while let Some(ev) = settings_win::poll() {
            match ev {
                SettingsEvent::Scale(s) => {
                    scale = s;
                    settings.scale = s;
                    save_settings(&settings, &settings_path);
                    window::LAYOUT_DIRTY.store(true, Ordering::Relaxed);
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
                            c.x = lay.game_w * start_fraction(i);
                        }
                        save_settings(&settings, &settings_path);
                    }
                }
                SettingsEvent::MousePlay(f) => {
                    settings.mouse_play = f;
                    for c in cats.iter_mut() {
                        c.set_mouse_play(f);
                    }
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::BallPlay(f) => {
                    settings.ball_play = f;
                    for c in cats.iter_mut() {
                        c.set_ball_play(f);
                    }
                    save_settings(&settings, &settings_path);
                }
                SettingsEvent::Autostart(on) => autostart::set_enabled(on),
                SettingsEvent::Export(i) => {
                    if let Some(c) = cats.get(i) {
                        let dir = characters_dir();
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
                    if let Some(c) = cats.get_mut(i) {
                        let key = c.name.clone();
                        // Hemen ekrandan kalksın; klasör silinmez, `kaldirilan` altına taşınır.
                        settings.cat_mut(&key).enabled = false;
                        c.apply_settings(&settings.cat(&key));
                        save_settings(&settings, &settings_path);
                        let aside = characters_dir().with_file_name("kaldirilan");
                        match kedi_core::karakter::remove(&root, &key, &aside) {
                            Ok(to) => log(&format!("karakter kaldırıldı: {} (geri almak için {} klasörünü kediler içine taşı)", key, to.display())),
                            Err(e) => log(&format!("karakter kaldırılamadı ({key}): {e}")),
                        }
                    }
                }
                SettingsEvent::AddCharacter => {
                    // `.karakter` dosyaları exe yanındaki `karakterler` klasörüne atılır; uygulama
                    // bir sonraki açılışta onları kurar.
                    let dir = characters_dir();
                    let _ = std::fs::create_dir_all(&dir);
                    window::open_folder(&dir);
                }
            }
        }
        if window::LAYOUT_DIRTY.swap(false, Ordering::Relaxed) {
            lay = compute_layout(scale, max_h);
            window::place(hwnd, lay.x, lay.y, lay.w, lay.h);
            last_key = None;
        }

        // Tam ekran ve kilit: yarım saniyede bir bakılır, askıdayken çizim durur.
        if last_watch.elapsed() >= Duration::from_millis(500) {
            last_watch = Instant::now();
            let now_susp = watch::session_locked() || watch::foreground_is_fullscreen(hwnd);
            if now_susp != suspended {
                suspended = now_susp;
                suspended_hidden = now_susp;
                window::set_visible(hwnd, !hidden && !suspended_hidden);
                last = Instant::now();
            }
        }
        if suspended || hidden || paused {
            if hittable {
                hittable = false;
                window::set_hittable(hwnd, false);
            }
            last_key = None; // tekrar görünürken sahne baştan verilsin
            std::thread::sleep(Duration::from_millis(if suspended { 400 } else { 100 }));
            last = Instant::now();
            continue;
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_millis().min(250) as u32;
        last = now;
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
        let info = CursorInfo {
            x: (mx - lay.x) as f32 / sc,
            above: ((lay.h - BOTTOM_PAD) - (my - lay.y)) as f32 / sc,
            moved,
        };
        for c in cats.iter_mut() {
            c.feed_cursor(Some(info));
        }

        // Oyun topu: imleçle tutulur, bırakılınca düşer ve seker; en yakın kedi ona koşar.
        let ground_y = lay.y + lay.h - BOTTOM_PAD;
        let ball_on = settings.ball_play != Frequency::Off;
        if ball_on && ball.is_none() {
            ball = Some(Ball::new(lay.game_w * 0.5));
        } else if !ball_on {
            ball = None;
        }
        let down = window::left_button_down();
        let mut ball_over = false;
        if let Some(b) = ball.as_mut() {
            let bs = ball::sprite().1 as i32;
            let left = lay.x + (b.x() * sc) as i32 - bs * scale as i32 / 2;
            let bottom = ground_y - (b.h() * sc) as i32;
            let top = bottom - bs * scale as i32;
            let slop = 4;
            ball_over = mx >= left - slop
                && mx <= left + bs * scale as i32 + slop
                && my >= top - slop
                && my <= bottom + slop;
            if down && !ball_was_down && ball_over && !b.is_held() {
                b.hold(b.x(), b.h(), dt);
            }
            if b.is_held() {
                if down {
                    let gx = ((mx - lay.x) as f32 / sc).clamp(20.0, lay.game_w - 20.0);
                    let gh = ((ground_y - my) as f32 / sc - ball::RADIUS).max(0.0);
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
        kedi_core::behavior::update_all(&mut cats, dt, 56.0, (lay.game_w - 56.0).max(57.0));
        if let Some(b) = ball.as_mut() {
            for c in cats.iter_mut() {
                if let Some(v) = c.take_kick() {
                    b.kick(v, v.abs());
                }
            }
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
        let refs: Vec<&Cat> = cats.iter().collect();
        let ground = lay.h - BOTTOM_PAD;
        // imleç yoklaması: kedinin üstündeyse pencere fareyi alır, değilse alttakine geçer
        let (cx, cy) = window::cursor_pos();
        let hit = hit_test(&refs, scale, ground, cx - lay.x, cy - lay.y);
        if hit.is_some() != hittable {
            hittable = hit.is_some();
            window::set_hittable(hwnd, hittable);
        }
        // Top penceresi: konumu güncelle, üzerindeyken fareyi alsın.
        let show_ball = ball.is_some() && !hidden && !suspended_hidden;
        if show_ball != ball_shown {
            ball_shown = show_ball;
            window::set_visible(ball_hwnd, show_ball);
        }
        if let Some(b) = ball.as_ref() {
            if ball_img.0 != scale {
                let (px, n) = ball::sprite();
                let s = scale as usize;
                let mut big = vec![0u8; n * s * n * s * 4];
                for y in 0..n * s {
                    for x in 0..n * s {
                        let src = ((y / s) * n + x / s) * 4;
                        let dst = (y * n * s + x) * 4;
                        big[dst..dst + 4].copy_from_slice(&px[src..src + 4]);
                    }
                }
                ball_img = (scale, big);
            }
            let side = (ball::sprite().1 as i32) * scale as i32;
            let bx = lay.x + (b.x() * sc) as i32 - side / 2;
            let by = ground_y - (b.h() * sc) as i32 - side;
            window::present_at(ball_hwnd, &ball_img.1, side, side, bx, by);
            let want = ball_over || b.is_held();
            if want != ball_hittable {
                ball_hittable = want;
                window::set_hittable(ball_hwnd, want);
            }
        }
        let pet = hover.update(dt, hit.is_some(), PET_HOLD_MS);
        let key = kedi_core::scene::render_key(&refs, lay.w as u32, lay.h as u32, scale, ground);
        if last_key != Some(key) {
            let buf = render(&refs, lay.w as u32, lay.h as u32, scale, ground);
            window::present(hwnd, &buf, lay.w, lay.h);
            last_key = Some(key);
        }
        if pet {
            if let Some(i) = hit {
                cats[i].pet();
            }
        }
        if last_top.elapsed() >= Duration::from_secs(5) {
            last_top = Instant::now();
            window::keep_on_top(hwnd);
            if ball_shown {
                window::keep_on_top(ball_hwnd);
            }
        }
        let spent = now.elapsed().as_millis() as u64;
        std::thread::sleep(Duration::from_millis(FRAME_MS.saturating_sub(spent)));
    }
}
