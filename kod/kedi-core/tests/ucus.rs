//! Uçuş, kaçış, uyku modu ve karakter başına ölçek.
use kedi_core::behavior::{Cat, CursorInfo};
use kedi_core::pack::{Clip, Facing, Pack};
use kedi_core::rng::Rng;
use kedi_core::scene::{hit_test, render, render_opts};
use kedi_core::settings::CatSettings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

fn clip(name: &str, w: u32, h: u32, count: u32, ms: u32, looped: bool, facing: Facing) -> Clip {
    Clip {
        name: name.into(),
        frame_w: w,
        frame_h: h,
        frame_count: count,
        ground_y: h - 2,
        frame_ms: ms,
        looped,
        facing,
        ground_speed: None,
        grip: None,
        frame_durations: Vec::new(),
        mouth: Vec::new(),
        contact: None,
        bite: None,
        order: Vec::new(),
        scene: None,
        rgba: vec![255; (w * count * h * 4) as usize],
    }
}

fn pack(names: &[&str]) -> Arc<Pack> {
    let mut p = Pack::default();
    for n in names {
        let facing = if n.ends_with("_right") {
            Facing::Right
        } else if n.ends_with("_left") {
            Facing::Left
        } else {
            Facing::None
        };
        let looped = !(n.starts_with("takeoff") || n.starts_with("land") || n.starts_with("breath") || *n == "sit_blink");
        p.clips.insert(n.to_string(), clip(n, 16, 16, 4, 100, looped, facing));
    }
    Arc::new(p)
}

const DRAGON: [&str; 11] = [
    "sit_breath",
    "walk_right",
    "walk_left",
    "takeoff_right",
    "takeoff_left",
    "fly_right",
    "fly_left",
    "land_right",
    "land_left",
    "breath_right",
    "breath_left",
];

fn dragon(seed: u64) -> Cat {
    let params = Params::from_temperament(&Temperament::dengeli());
    let mut c = Cat::new("ejderya", pack(&DRAGON), params, Rng::new(seed), 600.0);
    c.set_max_alt(120.0);
    c
}

fn run(c: &mut Cat, ms: u32) {
    for _ in 0..(ms / 50) {
        c.update(50, 56.0, 1200.0);
    }
}

#[test]
fn ucus_istegi_havalanir_ucar_ve_yere_iner() {
    let mut c = dragon(3);
    assert!(c.can_fly());
    c.request_action("fly");
    let (mut max_alt, mut saw_fly, mut saw_takeoff, mut saw_land) = (0.0f32, false, false, false);
    let x0 = c.x;
    for _ in 0..600 {
        c.update(50, 56.0, 1200.0);
        max_alt = max_alt.max(c.alt());
        saw_fly |= c.clip_name().starts_with("fly");
        saw_takeoff |= c.clip_name().starts_with("takeoff");
        saw_land |= c.clip_name().starts_with("land");
        assert!(c.alt() <= 120.0 + 0.01, "alt={}", c.alt());
    }
    assert!(saw_takeoff && saw_fly && saw_land);
    assert!(max_alt >= 24.0, "max_alt={max_alt}");
    assert_eq!(c.alt(), 0.0, "iş bitince yerde olmalı");
    assert!((c.x - x0).abs() > 40.0, "uçarak yer değiştirmeli");
}

#[test]
fn alani_kucuk_olan_karakter_ucmaz() {
    let mut c = dragon(4);
    c.set_max_alt(10.0);
    assert!(!c.can_fly());
    c.request_action("fly");
    for _ in 0..400 {
        c.update(50, 56.0, 1200.0);
        assert_eq!(c.alt(), 0.0);
    }
}

#[test]
fn ucus_klibi_olmayan_karakter_ucmaz() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let mut c = Cat::new("kedi", pack(&["sit_breath", "walk_right", "walk_left"]), params, Rng::new(1), 600.0);
    c.set_max_alt(200.0);
    assert!(!c.can_fly());
}

#[test]
fn ucuslar_sinir_icinde_kalir_ve_iniste_diger_karakterden_uzak_durur() {
    for seed in 0..6 {
        let mut c = dragon(seed);
        c.set_neighbors(&[300.0]);
        for _ in 0..40 {
            c.request_action("fly");
            let mut n = 0;
            loop {
                c.update(50, 100.0, 900.0);
                assert!(c.x >= 100.0 && c.x <= 900.0, "x={}", c.x);
                n += 1;
                if (c.alt() == 0.0 && c.clip_name().starts_with("sit")) || n > 4000 {
                    break;
                }
            }
            assert_eq!(c.alt(), 0.0);
        }
    }
}

#[test]
fn havadaki_karakter_oksanmaz() {
    let mut c = dragon(5);
    c.request_action("fly");
    let mut checked = false;
    for _ in 0..200 {
        c.update(50, 56.0, 1200.0);
        if c.is_airborne() {
            c.pet();
            assert!(c.clip_name() != "sit_blink");
            checked = true;
            break;
        }
    }
    assert!(checked);
}

#[test]
fn ates_klibi_oynar() {
    let mut c = dragon(6);
    c.request_action("fire");
    let mut saw = false;
    for _ in 0..200 {
        c.update(50, 56.0, 1200.0);
        saw |= c.clip_name().starts_with("breath");
    }
    assert!(saw);
}

fn cursor_near(c: &Cat, dx: f32) -> CursorInfo {
    CursorInfo { x: c.x + dx, above: 40.0, moved: true }
}

#[test]
fn kacis_acikken_imlec_yaklasinca_uzaklasir() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let p = pack(&["sit_breath", "walk_right", "walk_left", "run_right", "run_left"]);
    let mut c = Cat::new("k", p, params, Rng::new(2), 600.0);
    c.set_flee(true);
    c.update(50, 56.0, 1200.0);
    let x0 = c.x;
    for _ in 0..20 {
        // İmleç hep sağında yakın: kedi sola kaçmalı.
        let info = cursor_near(&c, 60.0);
        c.feed_cursor(Some(info));
        c.update(50, 56.0, 1200.0);
    }
    assert!(c.x < x0 - 30.0, "x0={x0} x={}", c.x);
    assert!(c.clip_name().starts_with("run"), "clip={}", c.clip_name());
}

#[test]
fn kacis_kapaliyken_kacmaz() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let p = pack(&["sit_breath", "walk_right", "walk_left", "run_right", "run_left"]);
    let mut c = Cat::new("k", p, params, Rng::new(2), 600.0);
    for _ in 0..10 {
        let info = cursor_near(&c, 60.0);
        c.feed_cursor(Some(info));
        c.update(50, 56.0, 1200.0);
        assert!(!c.clip_name().starts_with("run"));
    }
}

#[test]
fn kacis_duvara_sikisinca_imlecin_oteki_yanina_kosar() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let p = pack(&["sit_breath", "run_right", "run_left", "walk_right", "walk_left"]);
    let mut c = Cat::new("k", p, params, Rng::new(2), 60.0);
    c.set_flee(true);
    c.update(50, 56.0, 1200.0);
    let start = c.x;
    for _ in 0..30 {
        // İmleç sağda ve çok yakın, kedi sol duvarda.
        let info = CursorInfo { x: start + 40.0, above: 40.0, moved: true };
        c.feed_cursor(Some(info));
        c.update(50, 56.0, 1200.0);
    }
    assert!(c.x > start + 20.0, "x={}", c.x);
}

#[test]
fn ucabilen_karakter_kacarken_havalanabilir() {
    let mut flew = 0;
    for seed in 0..20 {
        let mut c = dragon(seed);
        c.set_flee(true);
        c.update(50, 56.0, 1200.0);
        for _ in 0..30 {
            let info = cursor_near(&c, 50.0);
            c.feed_cursor(Some(info));
            c.update(50, 56.0, 1200.0);
            if c.is_airborne() {
                flew += 1;
                break;
            }
        }
    }
    assert!(flew > 0);
}

fn sleepy_pack() -> Arc<Pack> {
    pack(&["sit_breath", "walk_right", "walk_left", "lie_right", "lie_left", "sleepin_right", "sleepin_left", "sleep_right", "sleep_left"])
}

#[test]
fn uyku_modu_yatar_ve_uyanmaz_sonra_uyanir() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let mut c = Cat::new("k", sleepy_pack(), params, Rng::new(9), 600.0);
    c.set_force_sleep(true);
    run(&mut c, 20_000);
    assert!(c.is_asleep(), "clip={}", c.clip_name());
    run(&mut c, 600_000); // çok uzun süre sonra hâlâ uyuyor
    assert!(c.is_asleep());
    let x = c.x;
    run(&mut c, 5_000);
    assert_eq!(c.x, x, "uyurken yürümez");
    c.pet();
    assert!(c.is_asleep(), "uyku modunda okşanmaz");
    c.set_force_sleep(false);
    run(&mut c, 2_000); // uyanış klipleri bitince uyanık
    assert!(!c.is_asleep());
}

#[test]
fn uyku_klibi_olmayan_karakter_uyku_modunda_oturur() {
    let mut c = dragon(1);
    c.set_force_sleep(true);
    let x = c.x;
    run(&mut c, 120_000);
    assert_eq!(c.x, x);
    assert_eq!(c.alt(), 0.0);
    assert!(c.clip_name().starts_with("sit"));
}

#[test]
fn boyut_orani_yuruyus_hizini_olcekler() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let top_step = |ratio: f32| {
        let mut c = Cat::new("k", pack(&["sit_breath", "walk_right", "walk_left"]), params, Rng::new(11), 600.0);
        c.set_size_ratio(ratio);
        let mut best = 0.0f32;
        let mut last = c.x;
        for _ in 0..4000 {
            c.update(50, 56.0, 1200.0);
            best = best.max((c.x - last).abs());
            last = c.x;
        }
        best
    };
    let (small, big) = (top_step(0.5), top_step(2.0));
    assert!(small > 0.0 && (big / small - 4.0).abs() < 0.2, "small={small} big={big}");
}

// ---- Sahne: karakter başına ölçek, yükseklik, saydamlık ----

fn solid_cat(ratio: f32, x: f32) -> Cat {
    let mut p = Pack::default();
    p.clips.insert("sit_breath".into(), clip("sit_breath", 4, 4, 2, 500, true, Facing::None));
    let params = Params::from_temperament(&Temperament::dengeli());
    let mut c = Cat::new("k", Arc::new(p), params, Rng::new(1), x);
    c.set_size_ratio(ratio);
    c
}

fn opaque_count(buf: &[u8]) -> usize {
    buf.chunks(4).filter(|p| p[3] > 0).count()
}

#[test]
fn kesirli_olcek_beklenen_alani_cizer() {
    // Dünya ölçeği 2, oran 0,75: çizim ölçeği 1,5. 4x4 kare 6x6 piksel olur.
    let c = solid_cat(0.75, 50.0);
    let refs = [&c];
    let buf = render(&refs, 200, 100, 2.0, 90);
    assert_eq!(opaque_count(&buf), 36);
}

#[test]
fn tam_sayi_olcek_eskisiyle_ayni_alani_cizer() {
    let c = solid_cat(1.0, 50.0);
    let buf = render(&[&c], 200, 100, 3.0, 90);
    assert_eq!(opaque_count(&buf), 12 * 12);
}

#[test]
fn farkli_boyutlu_karakterler_ayni_zemine_basar() {
    let small = solid_cat(0.5, 40.0);
    let big = solid_cat(2.0, 120.0);
    let buf = render(&[&small, &big], 300, 100, 2.0, 90);
    // En alttaki opak satır iki karakter için de ground_y = 2 satır üstü (ground_y = h - 2 = 2 sprite pikseli).
    let bottom = |x0: usize, x1: usize| {
        (0..100usize)
            .rev()
            .find(|&y| (x0..x1).any(|x| buf[(y * 300 + x) * 4 + 3] > 0))
            .unwrap()
    };
    // Kareler 4 yüksek, zemin y=2: kare zemin çizgisinin 2 sprite pikseli aşağısına uzanır.
    let (a, b) = (bottom(0, 100), bottom(100, 300));
    assert!(a >= 90 && b >= 90, "a={a} b={b}");
}

#[test]
fn yukseklik_cizimi_yukari_kaydirir_ve_hit_test_takip_eder() {
    let mut c = dragon(2);
    let ground = 200;
    let before = hit_test(&[&c], 2.0, ground, (c.x * 2.0) as i32, ground - 4);
    assert_eq!(before, Some(0));
    c.request_action("fly");
    let mut moved_up = false;
    for _ in 0..200 {
        c.update(50, 56.0, 1200.0);
        if c.alt() > 40.0 {
            let x = (c.x * 2.0) as i32;
            // Yerdeki noktada artık karakter yok, havadaki noktada var.
            assert_eq!(hit_test(&[&c], 2.0, ground, x, ground - 4), None);
            let top = ground - ((14.0 + c.alt()) * 2.0) as i32 + 4;
            assert_eq!(hit_test(&[&c], 2.0, ground, x, top), Some(0));
            moved_up = true;
            break;
        }
    }
    assert!(moved_up);
}

#[test]
fn saydamlik_pikselleri_orantili_azaltir() {
    let c = solid_cat(1.0, 50.0);
    let full = render_opts(&[&c], 200, 100, 2.0, 90, 100);
    let half = render_opts(&[&c], 200, 100, 2.0, 90, 50);
    let a_full = full.chunks(4).map(|p| p[3] as u32).max().unwrap();
    let a_half = half.chunks(4).map(|p| p[3] as u32).max().unwrap();
    assert_eq!(a_full, 255);
    assert_eq!(a_half, 127);
    assert_eq!(opaque_count(&full), opaque_count(&half));
}

#[test]
fn ayar_uygulamak_ucus_ve_boyut_ayarini_bozmaz() {
    let mut c = dragon(7);
    c.apply_settings(&CatSettings::default());
    assert!(c.can_fly());
}


#[test]
fn inis_klibi_yere_yakin_baslar_ve_yukselme_kademelidir() {
    for seed in 0..8 {
        let mut c = dragon(seed);
        c.request_action("fly");
        let mut last_alt = 0.0f32;
        let mut max_step = 0.0f32;
        let mut land_alt: Option<f32> = None;
        let mut takeoff_end_alt: Option<f32> = None;
        let mut prev_clip = String::new();
        for _ in 0..3000 {
            c.update(50, 56.0, 1200.0);
            max_step = max_step.max((c.alt() - last_alt).abs());
            last_alt = c.alt();
            let name = c.clip_name().to_string();
            if prev_clip.starts_with("takeoff") && name.starts_with("fly") && takeoff_end_alt.is_none() {
                takeoff_end_alt = Some(c.alt());
            }
            if !prev_clip.starts_with("land") && name.starts_with("land") && land_alt.is_none() {
                land_alt = Some(c.alt());
            }
            prev_clip = name;
            if c.alt() == 0.0 && c.clip_name().starts_with("sit") && land_alt.is_some() {
                break;
            }
        }
        let (t, l) = (takeoff_end_alt.expect("havalanma sonrası uçuş"), land_alt.expect("iniş"));
        assert!(t <= 3.0, "havalanma bitince yerden en çok birkaç piksel: {t}");
        assert!(l <= 10.0, "iniş klibi yere yakın başlamalı: {l} (seed {seed})");
        assert!(max_step < 8.0, "alt tek karede sıçramamalı: {max_step}");
    }
}

#[test]
fn ucus_kanat_dongusu_bitmeden_inmez() {
    let mut inis = 0;
    for seed in 0..12 {
        let mut c = dragon(seed);
        c.request_action("fly");
        let mut onceki = (c.clip_name().to_string(), c.frame_index());
        for _ in 0..1200 {
            c.update(50, 56.0, 1200.0);
            if onceki.0.starts_with("fly") && c.clip_name().starts_with("land") {
                inis += 1;
                assert_eq!(onceki.1, 3, "kanat cirpisi ortasinda indi (tohum {seed})");
            }
            onceki = (c.clip_name().to_string(), c.frame_index());
        }
    }
    assert!(inis >= 8, "{inis}");
}

#[test]
fn sola_bakan_oturus_varsa_kullanilir() {
    let mut adlar = DRAGON.to_vec();
    adlar.push("sit_breath_left");
    let mut c = Cat::new("e", pack(&adlar), Params::from_temperament(&Temperament::dengeli()), Rng::new(4), 600.0);
    let mut once = c.clip_name().to_string();
    let (mut sol, mut sag) = (0, 0);
    for _ in 0..40_000 {
        c.update(50, 56.0, 1200.0);
        let k = c.clip_name().to_string();
        if k.starts_with("sit_breath") && once.starts_with("walk_") {
            assert_eq!(k == "sit_breath_left", once == "walk_left", "{once} > {k}");
            if k.ends_with("left") { sol += 1 } else { sag += 1 }
        }
        once = k;
    }
    assert!(sol > 3 && sag > 3, "{sol} {sag}");
}
