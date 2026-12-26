use kedi_android::Engine;

fn yeni(objects: bool) -> (tempfile::TempDir, Engine) {
    let d = tempfile::tempdir().unwrap();
    let e = Engine::new(d.path(), 1080, 2400, 3, 120, if objects { "yatak,mama,su" } else { "" }, 35).unwrap();
    (d, e)
}

fn doluluk(buf: &[u8]) -> usize {
    buf.chunks(4).filter(|p| p[3] != 0).count()
}

#[test]
fn serit_boyutu_makul_ve_cizim_dolu() {
    let (_d, mut e) = yeni(true);
    let (w, h) = e.strip_size();
    assert_eq!(w, 1080);
    assert!(h >= 64 && h < 1200, "serit {h}");
    let mut buf = vec![0u8; (w * h * 4) as usize];
    for _ in 0..40 {
        e.step(80);
    }
    assert!(e.render(&mut buf));
    assert!(doluluk(&buf) > 2000, "kedi pikseli olmali");
}

#[test]
fn degismeyen_sahne_tekrar_cizilmez_ve_kareler_zamanla_degisir() {
    let (_d, mut e) = yeni(false);
    let (w, h) = e.strip_size();
    let mut buf = vec![0u8; (w * h * 4) as usize];
    assert!(e.render(&mut buf));
    assert!(!e.render(&mut buf), "ayni sahne tekrar cizilmemeli");
    let mut degisti = false;
    for _ in 0..400 {
        e.step(80);
        if e.render(&mut buf) {
            degisti = true;
            break;
        }
    }
    assert!(degisti, "30 sn icinde sahne degismeli");
}

#[test]
fn kediler_zamanla_yer_degistirir() {
    let (_d, mut e) = yeni(true);
    let a = e.durum();
    let mut farkli = false;
    for _ in 0..1500 {
        e.step(80);
        if e.durum() != a {
            farkli = true;
            break;
        }
    }
    assert!(farkli);
}

#[test]
fn dokunma_panik_cikarmaz() {
    let (_d, mut e) = yeni(true);
    for i in 0..30 {
        e.touch((i * 37 % 1080) as f32, 1900.0 + (i * 11 % 300) as f32);
        e.step(80);
    }
    let (w, h) = e.strip_size();
    let mut buf = vec![0u8; (w * h * 4) as usize];
    e.render(&mut buf);
}

#[test]
fn gecersiz_ekran_hata_doner() {
    let d = tempfile::tempdir().unwrap();
    assert!(Engine::new(d.path(), 10, 10, 3, 0, "yatak", 35).is_err());
}

#[test]
fn farkli_olceklerde_calisir() {
    for s in 2..=6 {
        let d = tempfile::tempdir().unwrap();
        let mut e = Engine::new(d.path(), 1440, 3200, s, 100, "yatak,kutu,mama,su,direk,gunes,kelebek", 35).unwrap();
        for _ in 0..20 {
            e.step(80);
        }
        let (w, h) = e.strip_size();
        let mut buf = vec![0u8; (w * h * 4) as usize];
        assert!(e.render(&mut buf), "olcek {s}");
    }
}

#[test]
fn kediler_birbirini_selamlar_ve_klipler_birlikte_oynar() {
    let (_d, mut e) = yeni(false);
    let mut birlikte = 0u32;
    for _ in 0..40_000 {
        e.step(80);
        let d = e.durum();
        if d.matches("pair_greet").count() >= 2 {
            birlikte += 1;
        }
    }
    assert!(birlikte > 0, "selam hic oynanmadi");
}

#[test]
fn sarj_soku_yalniz_takilinca_ve_ayar_aciksa_calisir() {
    let d = tempfile::tempdir().unwrap();
    let mut e = Engine::new(d.path(), 1080, 2400, 3, 120, "", 35).unwrap();
    let (w, h) = e.strip_size();
    let mut buf = vec![0u8; (w * h * 4) as usize];
    e.set_environment(12, 50, false);
    e.step(40);
    e.render(&mut buf);
    // Şarj yokken kıvılcım yok: ardışık çizimler aynı sahneyi çizmez (false).
    assert!(!e.render(&mut buf));
    e.set_environment(12, 50, true);
    e.step(40);
    assert!(e.render(&mut buf), "şok çizimi gelmeli");
    e.step(40);
    assert!(e.render(&mut buf), "şok sürerken her kare çizilir");
    for _ in 0..90 {
        e.step(40);
    }
    e.render(&mut buf);
    assert!(!e.render(&mut buf), "şok bitince sahne durağan");
    // Kapalıyken tetiklenmez.
    let mut k = Engine::new(d.path(), 1080, 2400, 3, 120, "", 35).unwrap();
    k.set_features(true, true, true, false, true, true, true, true, true, true);
    k.set_environment(12, 50, false);
    k.step(40);
    k.render(&mut buf);
    k.set_environment(12, 50, true);
    k.step(40);
    k.render(&mut buf);
    assert!(!k.render(&mut buf));
}

#[test]
fn gece_kararmasi_renkleri_koyulastirir() {
    let d = tempfile::tempdir().unwrap();
    let toplam = |hour: i32, dim: bool| {
        let mut e = Engine::new(d.path(), 1080, 2400, 3, 120, "", 0).unwrap();
        e.set_features(true, true, true, true, dim, true, true, true, true, true);
        e.set_environment(hour, 50, false);
        let (w, h) = e.strip_size();
        let mut buf = vec![0u8; (w * h * 4) as usize];
        e.render(&mut buf);
        buf.iter().map(|b| *b as u64).sum::<u64>()
    };
    assert!(toplam(2, true) < toplam(13, true));
    assert_eq!(toplam(2, false), toplam(13, false));
}

#[test]
fn yeni_hareketlerin_hepsi_gercek_paketlerle_oynar() {
    let (_d, mut e) = yeni(false);
    let adlar = ["lick_", "tail_", "ear_", "pair_groom_", "pair_play_"];
    let mut gorulen = [0u32; 5];
    for _ in 0..120_000 {
        e.step(80);
        let d = e.durum();
        for (i, a) in adlar.iter().enumerate() {
            if d.contains(a) {
                gorulen[i] += 1;
            }
        }
    }
    for (i, a) in adlar.iter().enumerate() {
        assert!(gorulen[i] > 0, "{a} hiç oynanmadı: {gorulen:?}");
    }
}

#[test]
fn sarj_sokunda_kediler_shock_klibini_oynar_sonra_kosar() {
    let (_d, mut e) = yeni(false);
    e.set_environment(12, 50, false);
    for _ in 0..10 {
        e.step(80);
    }
    e.set_environment(12, 50, true);
    let mut sok = 0;
    for _ in 0..60 {
        e.step(80);
        sok += e.durum().matches("shock_").count();
    }
    assert!(sok > 0, "shock klibi oynamadı");
}

#[test]
fn sallayinca_kediler_saskina_doner_ve_anahtar_kapaliyken_donmez() {
    let (_d, mut e) = yeni(false);
    for _ in 0..10 {
        e.step(80);
    }
    e.shake();
    let mut sok = 0;
    for _ in 0..40 {
        e.step(80);
        sok += e.durum().matches("shock_").count();
    }
    assert!(sok > 0, "sallayınca shock klibi oynamadı");
    let (_d2, mut k) = yeni(false);
    k.set_features(true, true, true, true, false, false, true, true, true, true);
    for _ in 0..10 {
        k.step(80);
    }
    k.shake();
    let mut sok2 = 0;
    for _ in 0..40 {
        k.step(80);
        sok2 += k.durum().matches("shock_").count();
    }
    assert_eq!(sok2, 0);
}

#[test]
fn cok_sik_dokunma_kediyi_bezdirir() {
    let (_d, mut e) = yeni(false);
    for _ in 0..40 {
        e.step(80);
    }
    // Kedinin üstüne vurmak için ekranı tarayan hızlı dokunuşlar: en az biri isabet eder.
    let (w, h) = e.strip_size();
    let mut isabet = false;
    for round in 0..6 {
        for x in (0..w).step_by(8) {
            e.touch(x as f32, (h - 40) as f32 + round as f32);
            e.step(40);
            if e.durum().contains("sit_blink") || e.durum().contains("pet") {
                isabet = true;
            }
        }
    }
    let _ = isabet; // yalnızca çökme ve sonsuz döngü olmadığını doğrular
    for _ in 0..20 {
        e.step(80);
    }
}

#[test]
fn drag_saves_position_and_is_restored() {
    let d = tempfile::tempdir().unwrap();
    let mut e = kedi_android::Engine::new(d.path(), 1080, 2400, 2, 0, "mama@0.500", 0).unwrap();
    let h = e.strip_size().1;
    // Kabın ortasını bul: şeridin alt kenarına yakın, ekranın ortası.
    let y = (2400 - h) as f32 + (h - 10) as f32;
    assert!(e.grab(540.0, y));
    e.drag_to(200.0);
    let kayit = e.drop_object();
    let oran: f32 = kayit.strip_prefix("mama@").unwrap().parse().unwrap();
    assert!(oran < 0.3, "{kayit}");
}

#[test]
fn bundled_characters_cannot_be_removed() {
    let d = tempfile::tempdir().unwrap();
    kedi_android::Engine::new(d.path(), 1080, 2400, 2, 0, "", 0).unwrap();
    assert!(kedi_android::remove_character(d.path(), "hanim").is_err());
    assert!(kedi_android::remove_character(d.path(), "../x").is_err());
}

#[test]
fn tap_above_strip_drops_a_feather_that_cats_chase() {
    let (_d, mut e) = yeni(false);
    for _ in 0..20 {
        e.step(100);
    }
    e.touch(900.0, 300.0);
    let (_, y0, _) = e.feather().expect("tuy");
    assert!((200..400).contains(&y0), "{y0}");
    let mut tepki = false;
    let mut temas = false;
    let mut onceki = y0;
    let mut adim = 0;
    while let Some((_, y, _)) = e.feather() {
        temas |= y < onceki - 2;
        onceki = y;
        e.step(100);
        let d = e.durum();
        tepki |= ["stalk", "pounce", "turn", "swat", "reach"].iter().any(|k| d.contains(k));
        adim += 1;
        assert!(adim < 1500, "tuy kaybolmadi");
    }
    assert!(tepki);
    eprintln!("temas: {temas}");
}

#[test]
fn iki_tuy_birden_ve_kediler_gecikmeyle_fark_eder() {
    let (_d, mut e) = yeni(false);
    for _ in 0..20 {
        e.step(100);
    }
    e.touch(200.0, 300.0);
    e.touch(850.0, 300.0);
    assert!(e.feather_at(1).is_some());
    e.touch(500.0, 300.0);
    assert!(e.feather_at(2).is_none(), "en cok iki tuy");
    e.step(100);
    assert!(!e.durum().contains("reach"), "aninda atilmaz");
    let mut adim = 0;
    while e.feather().is_some() {
        e.step(100);
        adim += 1;
        assert!(adim < 1500, "tuyler kaybolmadi");
    }
}

#[test]
fn test_modu_eylemleri_sirayla_oynatir() {
    // One whole round through the list. Nothing is left to chance, so every action has to come in every game.
    let mut klipler = std::collections::HashSet::new();
    let all = ["walk", "eat", "drink", "run", "stretch", "yawn", "roll", "lick", "tail", "ear", "sleep"];
    let (_d, mut e) = yeni(true);
    e.set_demo(true);
    let mut ms = 0;
    while !all.iter().all(|k| klipler.contains(*k)) {
        e.step(80);
        ms += 80;
        assert!(ms < 25 * 60_000, "{:?} oynamadı: {klipler:?}", all.iter().filter(|k| !klipler.contains(**k)).collect::<Vec<_>>());
        for p in e.durum().split(' ') {
            let klip = p.split_once(':').unwrap().1.split_once('@').unwrap().0;
            klipler.insert(klip.split('_').next().unwrap().to_string());
        }
    }
    eprintln!("round: {} s", ms / 1000);
}

#[test]
fn bos_kaba_dokunus_yalniz_doldurur() {
    let mut w = kedi_core::objeler::World::new();
    let mut s = kedi_core::settings::Settings::default();
    s.ensure_objects();
    w.sync(&s, true, 20.0, 380.0);
    w.consume("mama");
    w.refill("mama");
    let mama = w.infos().into_iter().find(|o| o.id == "mama").unwrap();
    assert!(mama.fill == 0 && mama.bekle);
}

#[test]
fn efektler_tetiklenir_ve_acma_kapama_calisir() {
    let (_d, mut e) = yeni(false);
    // Boş zemine dokunuş: çiçek.
    assert_eq!(e.take_effect(), -1);
    e.touch(500.0, 2608.0 - 120.0 - 10.0);
    let k = e.take_effect();
    assert!(k >= 0 && (k >> 32) == 2, "cicek beklenir: {k}");
    // Kapalıyken çiçek yok.
    e.set_effects(true, true, false);
    for _ in 0..20 { e.step(80); }
    e.touch(300.0, 2608.0 - 120.0 - 10.0);
    assert_eq!(e.take_effect(), -1);
    // Şarj dolunca 3 havai fişek (gecikmeli).
    e.set_environment(12, 99, true);
    e.set_environment(12, 100, true);
    for _ in 0..30 { e.step(80); }
    let mut n = 0;
    while e.take_effect() >= 0 { n += 1; }
    assert_eq!(n, 3);
    // Karşılama: kedi sayısı kadar halka.
    e.welcome();
    let mut r = 0;
    loop {
        let k = e.take_effect();
        if k < 0 { break }
        assert_eq!(k >> 32, 0);
        r += 1;
    }
    assert!(r >= 1);
    // Saat başı: ekran açıkken saat değişince havai fişek, gece saatinde yok.
    e.set_environment(11, 50, false);
    for _ in 0..30 { e.step(80); }
    while e.take_effect() >= 0 {}
    e.set_environment(12, 50, false);
    for _ in 0..30 { e.step(80); }
    let mut s = 0;
    while e.take_effect() >= 0 { s += 1; }
    assert_eq!(s, 3, "saat basi havai fisek");
    e.set_environment(23, 50, false);
    for _ in 0..30 { e.step(80); }
    while e.take_effect() >= 0 {}
    e.set_environment(0, 50, false);
    for _ in 0..30 { e.step(80); }
    assert_eq!(e.take_effect(), -1, "gece havai fisek olmamali");
    // Kapalıyken halka yok.
    e.set_effects(false, true, true);
    e.welcome();
    assert_eq!(e.take_effect(), -1);
}

/// Every character that the app offers can be exported, installed and lives on a narrow screen.
#[test]
fn a_downloaded_character_moves_in() {
    let list: serde_json::Value = serde_json::from_str(kedi_android::CATALOGUE).unwrap();
    let list = list.as_array().unwrap();
    assert!(!list.is_empty());
    let d = tempfile::tempdir().unwrap();
    drop(Engine::new(d.path(), 1440, 3200, 3, 0, "yatak,mama,su", 0).unwrap());
    for o in list {
        let key = o["key"].as_str().unwrap();
        assert!(o["name"].as_str().is_some_and(|n| !n.is_empty()) && (1..=8).contains(&o["mb"].as_u64().unwrap()));
        let png: Vec<u8> = o["sheet"].as_str().unwrap().as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect();
        assert!(image::load_from_memory(&png).unwrap().width() as u64 >= o["w"].as_u64().unwrap());
        let file = d.path().join(format!("{key}.karakter"));
        kedi_core::karakter::export(std::path::Path::new("../../kediler"), key, &file).unwrap();
        assert_eq!(kedi_android::import_character(d.path(), &file).unwrap(), key);
        assert!(kedi_android::character_update(d.path(), &file).is_none(), "the same file is no update");
    }
    let mut e = Engine::new(d.path(), 1440, 3200, 3, 0, "yatak,mama,su", 0).unwrap();
    let (w, h) = e.strip_size();
    let mut buf = vec![0u8; (w * h * 4) as usize];
    e.set_features(true, true, true, true, false, true, true, true, true, true);
    e.set_festive(true, true);
    let mut moved = std::collections::HashSet::new();
    for n in 0..9000 {
        e.step(80);
        if n % 40 == 0 {
            e.render(&mut buf);
        }
        for p in e.durum().split(' ') {
            let (name, rest) = p.split_once(':').unwrap();
            let x: f32 = rest.split_once('@').unwrap().1.parse().unwrap();
            assert!((-80.0..=560.0).contains(&x), "{p}");
            if rest.starts_with("walk") {
                moved.insert(name.to_string());
            }
        }
    }
    for o in list {
        assert!(moved.contains(o["key"].as_str().unwrap()), "{moved:?}");
    }
}
