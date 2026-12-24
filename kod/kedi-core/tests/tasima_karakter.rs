//! Taşıma fiziği gerçek karakter paketleriyle: takılma, zıplama, zeminden kopma, ekran dışı aranır.
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

const LO: f32 = 56.0;
const HI: f32 = 1200.0;

fn kedi(ad: &str, tohum: u64) -> Cat {
    let yol = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{ad}/paketler/temel"));
    let (p, _) = Pack::load(&yol);
    assert!(p.has("walk_right"));
    Cat::new(ad, Arc::new(p), Params::from_temperament(&Temperament::dengeli()), Rng::new(tohum), 600.0)
}

fn kos(c: &mut Cat, ms: u32) {
    for _ in 0..ms / 33 {
        c.update(33, LO, HI);
    }
}

#[test]
fn tutulur_sallanir_birakilir_ve_hayatina_doner() {
    for ad in ["hanim", "refik"] {
        let mut c = kedi(ad, 5);
        kos(&mut c, 500);
        let x0 = c.x;
        c.grab(x0, 40.0);
        c.update(33, LO, HI);
        assert!((c.x - x0).abs() < 6.0 && c.alt() < 12.0, "tutunca zıpladı: {} {}", c.x - x0, c.alt());
        let mut en_geri = 0.0f32;
        for i in 0..20 {
            c.drag_to(x0 + i as f32 * 12.0, 300.0);
            c.update(33, LO, HI);
            en_geri = en_geri.min(c.tilt().map_or(0.0, |t| t.0));
        }
        assert!(c.is_held() && c.alt() > 100.0);
        assert!(en_geri < -0.1, "sağa hızlanınca ayaklar geride (solda) kalmalı: {en_geri}");
        c.let_go();
        let mut ms = 0;
        while c.is_carried() {
            c.update(33, LO, HI);
            ms += 33;
            assert!(ms < 5000, "takıldı: {}", c.clip_name());
        }
        assert_eq!(c.alt(), 0.0);
        assert!(c.tilt().is_none());
        kos(&mut c, 60_000);
        assert!(!c.is_carried());
    }
}

#[test]
fn alcaktan_birakilan_yalniz_basar_yuksekten_dusen_cok_comelir() {
    let sure = |h: f32| {
        let mut c = kedi("hanim", 2);
        c.grab(600.0, 45.0);
        for _ in 0..40 {
            c.drag_to(600.0, 45.0 + h);
            c.update(33, LO, HI);
        }
        c.let_go();
        while c.is_airborne() {
            c.update(8, LO, HI);
        }
        let mut ms = 0;
        while c.is_carried() {
            c.update(8, LO, HI);
            ms += 8;
        }
        ms
    };
    let (az, orta, cok) = (sure(12.0), sure(80.0), sure(500.0));
    assert!(az < orta && orta < cok, "{az} {orta} {cok}");
}

#[test]
fn yana_atilan_kedi_ayak_kaydirmadan_yavaslar() {
    let mut c = kedi("refik", 3);
    c.grab(300.0, 45.0);
    for i in 0..12 {
        c.drag_to(300.0 + i as f32 * 18.0, 160.0);
        c.update(33, LO, HI);
    }
    c.let_go();
    while c.is_airborne() {
        c.update(16, LO, HI);
    }
    let mut hizlar = Vec::new();
    while c.is_carried() {
        let x = c.x;
        c.update(33, LO, HI);
        hizlar.push(c.x - x);
    }
    assert!(hizlar.len() > 5 && hizlar[0] > 5.0, "adım atmadı: {hizlar:?}");
    assert!(hizlar.windows(2).all(|w| w[1] <= w[0] + 0.01), "yavaşlama tekdüze değil: {hizlar:?}");
}

#[test]
fn rastgele_oyun_hic_takilmaz() {
    let mut r = Rng::new(99);
    for tohum in 0..40 {
        let ad = if tohum % 2 == 0 { "hanim" } else { "refik" };
        let mut c = kedi(ad, tohum);
        c.set_size_ratio([0.5, 1.0, 1.7][tohum as usize % 3]);
        for _ in 0..40 {
            kos(&mut c, r.range_u32(0, 6000));
            let (mut x, mut h) = (c.x, 40.0);
            c.grab(x, h);
            for _ in 0..r.range_u32(0, 90) {
                x = (x + (r.next_f32() - 0.5) * 220.0).clamp(-50.0, 1400.0);
                h = (h + (r.next_f32() - 0.5) * 220.0).clamp(-40.0, 1000.0);
                c.drag_to(x, h);
                c.update(16 + r.range_u32(0, 40), LO, HI);
                assert!((LO..=HI).contains(&c.x) && c.alt() >= 0.0 && c.alt().is_finite());
            }
            if r.next_f32() < 0.1 {
                c.pet(); // elde okşama yok sayılır
            }
            c.let_go();
            let (mut ms, mut kalan) = (0, 3);
            while c.is_carried() {
                // Havadayken yeniden yakalama da olur.
                if kalan > 0 && r.next_f32() < 0.02 {
                    kalan -= 1;
                    c.grab(c.x, c.alt() + 40.0);
                    c.let_go();
                }
                c.update(33, LO, HI);
                ms += 33;
                assert!(ms < 12_000, "{ad} takıldı: {}", c.clip_name());
            }
            assert_eq!(c.alt(), 0.0);
        }
    }
}

#[test]
fn birakinca_ve_yerden_kesilirken_bas_ziplamaz() {
    // Başın ekrandaki yüksekliği: klip değişse de iki kare arasında birkaç pikselden çok oynamamalı.
    let bas = |c: &Cat| {
        let k = c.current_clip().unwrap();
        c.alt() + (k.ground_y - k.top_row(c.frame_index())) as f32
    };
    for ad in ["hanim", "refik"] {
        let mut c = kedi(ad, 9);
        c.grab(600.0, 60.0);
        for _ in 0..30 {
            c.update(8, LO, HI);
        }
        let (mut once, mut klip) = (bas(&c), c.clip_name().to_string());
        for i in 0..400 {
            c.drag_to(600.0, (60.0 + i as f32).min(260.0));
            c.update(8, LO, HI);
            let simdi = bas(&c);
            if c.clip_name() != klip {
                assert!((simdi - once).abs() < 6.0, "{ad}: {klip} -> {}: {once} -> {simdi}", c.clip_name());
            }
            (once, klip) = (simdi, c.clip_name().to_string());
        }
        assert!(klip.starts_with("held"), "{klip}");
        c.let_go();
        c.update(8, LO, HI);
        assert!(c.clip_name().starts_with("drop") && (bas(&c) - once).abs() < 8.0, "{ad}: {once} -> {}", bas(&c));
    }
}

#[test]
fn a_character_without_a_pounce_clip_crouches_when_it_lands() {
    let frames = |height: f32| {
        let mut c = kedi("bal", 2);
        kos(&mut c, 300);
        c.grab(600.0, 45.0);
        for _ in 0..40 {
            c.drag_to(600.0, 45.0 + height);
            c.update(33, LO, HI);
        }
        c.let_go();
        while c.is_airborne() {
            c.update(8, LO, HI);
        }
        let mut seen: Vec<u32> = Vec::new();
        while c.is_carried() {
            if c.clip_name().starts_with("stretch") && seen.last() != Some(&c.frame_index()) {
                seen.push(c.frame_index());
            }
            c.update(8, LO, HI);
        }
        seen
    };
    assert_eq!(frames(12.0), vec![1], "a soft landing dips once");
    assert_eq!(frames(500.0), vec![2, 1], "a hard landing crouches deeper, then rises");
}
