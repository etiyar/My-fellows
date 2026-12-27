use kedi_core::modlar::*;
use kedi_core::settings::*;

fn ctx(minute: u16, weekday: u8, app: Option<&str>) -> Context {
    Context { minute, weekday, app: app.map(|s| s.to_string()) }
}

#[test]
fn varsayilan_dort_hazir_mod_var() {
    let s = Settings::default();
    let adlar: Vec<_> = s.modes.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(adlar, vec![NORMAL, FOCUS, SLEEP, QUIET]);
    let e = s.effective(&ctx(600, 1, None));
    assert_eq!(e.mode, NORMAL);
    assert!(!e.hidden && !e.sleep && !e.flee);
    assert_eq!(e.opacity, 100);
}

#[test]
fn elle_secilen_mod_kurallardan_once_gelir() {
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::App { exe: "game.exe".into() }, mode: QUIET.into(), enabled: true });
    s.mode = Some(FOCUS.into());
    assert_eq!(s.effective(&ctx(600, 1, Some("game.exe"))).mode, FOCUS);
    s.mode = None;
    assert_eq!(s.effective(&ctx(600, 1, Some("GAME.EXE"))).mode, QUIET);
}

#[test]
fn is_odagi_modu_yalniz_kacar_saydamlasmaz_kuculmez() {
    let mut s = Settings::default();
    s.mode = Some(FOCUS.into());
    let e = s.effective(&ctx(0, 0, None));
    assert!(e.flee);
    assert_eq!(e.opacity, s.opacity);
    assert_eq!(e.size_pct, 100);
    assert_eq!(e.mouse_play, Frequency::Off);
    assert_eq!((e.size_for(Some(400), 100), e.size_for(None, 100)), (400.0, 100.0));
}

#[test]
fn eski_is_odagi_varsayilani_yeniye_cevrilir_elle_degisen_korunur() {
    use kedi_core::modlar::Mode;
    let old = Mode {
        flee: true,
        opacity: Some(80),
        size_pct: 67,
        mouse_play: Some(Frequency::Off),
        ball_play: Some(Frequency::Off),
        ..Mode::named(FOCUS)
    };
    let mut v = vec![Mode::named(NORMAL), old.clone()];
    Mode::ensure_defaults(&mut v);
    let f = v.iter().find(|m| m.name == FOCUS).unwrap();
    assert_eq!(f.opacity, None);
    assert_eq!(f.size_pct, 100);
    // Kullanıcı saydamlığı 60 yaptıysa dokunulmaz.
    let mut mine = old;
    mine.opacity = Some(60);
    let mut v = vec![Mode::named(NORMAL), mine];
    Mode::ensure_defaults(&mut v);
    assert_eq!(v.iter().find(|m| m.name == FOCUS).unwrap().opacity, Some(60));
}

#[test]
fn saat_kurali_gece_yarisini_asar() {
    // 23:00 ile 07:00 arası, her gün.
    let w = When::Time { from: 23 * 60, to: 7 * 60, days: ALL_DAYS };
    assert!(w.matches(&ctx(23 * 60, 2, None)));
    assert!(w.matches(&ctx(30, 3, None)));
    assert!(w.matches(&ctx(6 * 60 + 59, 3, None)));
    assert!(!w.matches(&ctx(7 * 60, 3, None)));
    assert!(!w.matches(&ctx(12 * 60, 3, None)));
}

#[test]
fn gun_secimi_gece_yarisini_asan_aralikta_dogru_calisir() {
    // Yalnız Cuma (bit 4) gecesi: Cuma 23:00 ile Cumartesi 07:00.
    let w = When::Time { from: 23 * 60, to: 7 * 60, days: 1 << 4 };
    assert!(w.matches(&ctx(23 * 60 + 30, 4, None))); // Cuma akşamı
    assert!(w.matches(&ctx(3 * 60, 5, None))); // Cumartesi sabaha karşı
    assert!(!w.matches(&ctx(3 * 60, 4, None))); // Cuma sabaha karşı: Perşembe gecesi, seçili değil
    assert!(!w.matches(&ctx(23 * 60 + 30, 5, None))); // Cumartesi akşamı
}

#[test]
fn bos_arali_hicbir_zaman_eslesmez() {
    let w = When::Time { from: 600, to: 600, days: ALL_DAYS };
    assert!(!w.matches(&ctx(600, 0, None)));
}

#[test]
fn kapali_ya_da_mod_adi_gecersiz_kural_atlanir() {
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::App { exe: "a.exe".into() }, mode: QUIET.into(), enabled: false });
    s.rules.push(Rule { when: When::App { exe: "a.exe".into() }, mode: "Yok".into(), enabled: true });
    s.rules.push(Rule { when: When::App { exe: "a.exe".into() }, mode: SLEEP.into(), enabled: true });
    assert_eq!(s.effective(&ctx(0, 0, Some("a.exe"))).mode, SLEEP);
}

#[test]
fn ilk_eslesen_kural_kazanir() {
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::App { exe: "a.exe".into() }, mode: FOCUS.into(), enabled: true });
    s.rules.push(Rule { when: When::Time { from: 0, to: 1439, days: ALL_DAYS }, mode: SLEEP.into(), enabled: true });
    assert_eq!(s.effective(&ctx(100, 0, Some("a.exe"))).mode, FOCUS);
    assert_eq!(s.effective(&ctx(100, 0, Some("b.exe"))).mode, SLEEP);
}

#[test]
fn a_file_of_the_first_version_still_loads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.json");
    std::fs::write(&path, r#"{"version":1,"scale":2,"cats":{"hanim":{},"refik":{"enabled":false}}}"#).unwrap();
    let (s, warn) = Settings::load(&path);
    assert!(warn.is_none());
    assert_eq!(s.version, VERSION);
    assert!(s.cats.values().all(|c| c.size_pct.is_none()));
    assert!(!s.cats["refik"].enabled);
    assert_eq!(s.opacity, 100);
    assert_eq!(s.modes.len(), 4);
}

#[test]
fn boyut_en_yakin_gecerli_adima_yuvarlanir_ve_bozuk_degerler_duzelir() {
    assert_eq!([0, 110, 170, 260, 9000].map(snap_size), [50, 100, 150, 250, 600]);
    let mut s = Settings::default();
    s.opacity = 5;
    s.ground_offset = 900;
    s.mode = Some("Olmayan".into());
    s.modes.clear();
    s.cats.insert("x".into(), CatSettings { size_pct: Some(370), ..CatSettings::default() });
    s.sanitize();
    assert_eq!(s.opacity, 20);
    assert_eq!(s.ground_offset, 60);
    assert!(s.mode.is_none());
    assert_eq!(s.modes.len(), 4);
    assert_eq!(s.cats["x"].size_pct, Some(400));
}

#[test]
fn the_size_of_a_pack_is_a_proportion_not_a_setting() {
    use kedi_core::pet::PetInfo;
    let mut s = Settings::default();
    let mut p = PetInfo::load(std::path::Path::new("/nonexistent"), "ejderya");
    p.default_size = Some(25);
    assert!((p.proportion() - 25.0 / 30.0).abs() < 1e-6);
    s.ensure_pets(&[p]);
    assert_eq!(s.cats["ejderya"].size_pct, None, "it follows the general size");
}
