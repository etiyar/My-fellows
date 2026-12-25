use kedi_core::pet::{IconStyle, PetInfo};
use kedi_core::settings::{Actions, Frequency, Profile, Settings};
use kedi_core::temperament::{Params, Temperament};

#[test]
fn defaults_keep_current_characters() {
    let mut s = Settings::default();
    let pets = [
        PetInfo { key: "hanim".into(), name: "Hanım".into(), profile: Profile::SakinNazli, icon: IconStyle::default(), default_size: None, baslangicta_kapali: false, sniffs: false },
        PetInfo { key: "refik".into(), name: "Refik".into(), profile: Profile::EnerjikDeli, icon: IconStyle::default(), default_size: None, baslangicta_kapali: false, sniffs: false },
    ];
    s.ensure_pets(&pets);
    assert_eq!(s.scale, 3);
    assert_eq!(s.cat("hanim").profile, Profile::SakinNazli);
    assert_eq!(s.cat("refik").profile, Profile::EnerjikDeli);
    assert_eq!(
        s.cat("hanim").effective_temperament(),
        Temperament::sakin_nazli()
    );
    assert_eq!(s.cat("refik").actions, Actions::default());
    assert_eq!(s.mouse_play, Frequency::Rare);
}

#[test]
fn save_then_load_roundtrips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kedi_ayarlar.json");
    let mut s = Settings::default();
    s.ensure_objects(); // yükleme de varsayılan objeleri ekler
    s.scale = 4;
    s.cat_mut("refik").set_profile(Profile::Tembel);
    s.cat_mut("hanim").actions.set("sleep", false);
    s.save(&path).unwrap();
    let (l, warn) = Settings::load(&path);
    assert!(warn.is_none());
    assert_eq!(l, s);
    assert!(!dir.path().join("kedi_ayarlar.json.tmp").exists());
}

#[test]
fn missing_file_gives_defaults_without_warning() {
    let dir = tempfile::tempdir().unwrap();
    let (s, warn) = Settings::load(&dir.path().join("yok.json"));
    assert_eq!(s, Settings::default());
    assert!(warn.is_none());
}

#[test]
fn broken_file_gives_defaults_warning_and_a_copy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kedi_ayarlar.json");
    std::fs::write(&path, "{ bu json değil").unwrap();
    let (s, warn) = Settings::load(&path);
    assert_eq!(s, Settings::default());
    assert!(warn.is_some());
    let kopya = std::fs::read_to_string(dir.path().join("kedi_ayarlar.json.bozuk")).unwrap();
    assert_eq!(kopya, "{ bu json değil");
}

#[test]
fn unknown_profile_name_counts_as_broken_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.json");
    std::fs::write(&path, r#"{"cats":{"hanim":{"profile":"uzaylı"}}}"#).unwrap();
    let (s, warn) = Settings::load(&path);
    assert_eq!(s, Settings::default());
    assert!(warn.is_some());
}

#[test]
fn partial_file_fills_missing_fields_and_ignores_unknown_ones() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.json");
    std::fs::write(
        &path,
        r#"{"scale":4,"yeni_alan":1,"cats":{"refik":{"actions":{"roll":false}}}}"#,
    )
    .unwrap();
    let (s, warn) = Settings::load(&path);
    assert!(warn.is_none());
    assert_eq!(s.scale, 4);
    assert!(!s.cat("refik").actions.roll);
    assert!(s.cat("refik").actions.walk);
    assert_eq!(s.cat("hanim"), Settings::default().cat("hanim"));
}

#[test]
fn out_of_range_scale_is_reset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.json");
    for bad in [0, 1, 5, 99] {
        std::fs::write(&path, format!(r#"{{"scale":{bad}}}"#)).unwrap();
        assert_eq!(Settings::load(&path).0.scale, 3);
    }
}

#[test]
fn unknown_cat_gets_defaults_and_custom_temperament_survives_presets() {
    let mut s = Settings::default();
    assert_eq!(s.cat_mut("yeni").profile, Profile::Dengeli);
    let c = s.cat_mut("hanim");
    c.temperament = Temperament {
        energy: 1,
        sleepiness: 2,
        playfulness: 3,
        neediness: 4,
        sociability: 5,
        zoomies: 6,
    };
    c.profile = Profile::Ozel;
    assert_eq!(c.effective_temperament().energy, 1);
    c.set_profile(Profile::Dengeli);
    assert_eq!(c.effective_temperament(), Temperament::dengeli());
}

#[test]
fn profiles_change_behaviour_numbers() {
    let p = |t: Temperament| Params::from_temperament(&t);
    let tembel = p(Profile::Tembel.preset().unwrap());
    let deli = p(Profile::EnerjikDeli.preset().unwrap());
    let hareketli = p(Profile::Hareketli.preset().unwrap());
    let dengeli = p(Profile::Dengeli.preset().unwrap());
    assert!(tembel.w_sleep > deli.w_sleep);
    assert!(tembel.walk_px_s < dengeli.walk_px_s);
    assert!(dengeli.walk_px_s < hareketli.walk_px_s);
    assert!(hareketli.walk_px_s < deli.walk_px_s);
    assert_eq!(Profile::PRESETS.len(), 5);
}

#[test]
fn moving_a_slider_makes_the_profile_custom_and_keeps_the_other_values() {
    let mut s = Settings::default();
    let before = s.cat("hanim").effective_temperament();
    s.cat_mut("hanim").set_trait(2, 77);
    let c = s.cat("hanim");
    assert_eq!(c.profile, Profile::Ozel);
    let t = c.effective_temperament();
    assert_eq!(t.playfulness, 77);
    assert_eq!(t.energy, before.energy);
    assert_eq!(t.sleepiness, before.sleepiness);
    assert_eq!(t.neediness, before.neediness);
    assert_eq!(t.sociability, before.sociability);
    assert_eq!(t.zoomies, before.zoomies);
}

#[test]
fn slider_values_are_clamped_and_bad_index_is_ignored() {
    let mut s = Settings::default();
    s.cat_mut("refik").set_trait(0, 250);
    assert_eq!(s.cat("refik").effective_temperament().energy, 100);
    let before = s.cat("refik");
    s.cat_mut("refik").set_trait(6, 10);
    s.cat_mut("refik").set_trait(99, 10);
    assert_eq!(s.cat("refik"), before);
}

#[test]
fn custom_character_survives_save_and_load_and_a_preset_replaces_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kedi_ayarlar.json");
    let mut s = Settings::default();
    s.cat_mut("hanim").set_trait(5, 90);
    s.save(&path).unwrap();
    let (mut l, _) = Settings::load(&path);
    assert_eq!(l.cat("hanim").effective_temperament().zoomies, 90);
    l.cat_mut("hanim").set_profile(Profile::Tembel);
    assert_eq!(l.cat("hanim").effective_temperament(), Temperament::tembel());
}

#[test]
fn every_slider_changes_the_behaviour_parameters_or_at_least_not_panics() {
    for i in 0..Temperament::TRAIT_COUNT {
        for v in [0u8, 50, 100] {
            let mut s = Settings::default();
            s.cat_mut("hanim").set_trait(i, v);
            let _ = Params::from_temperament(&s.cat("hanim").effective_temperament());
        }
    }
}

#[test]
fn ball_play_defaults_to_off_and_old_files_still_load() {
    let s = Settings::default();
    assert_eq!(s.ball_play, Frequency::Off);
    // Eski dosyada alan yok: varsayılan gelir.
    let path = std::env::temp_dir().join("kedi_eski_ayar_test.json");
    std::fs::write(&path, r#"{"version":1,"scale":3,"mouse_play":"Rare"}"#).unwrap();
    let (loaded, _) = Settings::load(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(loaded.ball_play, Frequency::Off);
    assert_eq!(loaded.scale, 3);
}

#[test]
fn pets_are_enabled_by_default_and_old_settings_files_stay_enabled() {
    use kedi_core::settings::{CatSettings, Settings};
    assert!(CatSettings::default().enabled);
    let json = r#"{"cats":{"hanim":{"profile":"sakin_nazli"}}}"#;
    let s: Settings = serde_json::from_str(json).expect("eski ayar dosyasi okunur");
    assert!(s.cat("hanim").enabled);
    let mut s = Settings::default();
    s.cat_mut("refik").enabled = false;
    let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert!(!back.cat("refik").enabled);
    assert!(back.cat("hanim").enabled);
}

#[test]
fn old_settings_file_gets_pair_and_care_on() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("a.json");
    std::fs::write(&path, r#"{"version":2,"scale":3,"greet":false}"#).unwrap();
    let (mut s, warn) = kedi_core::settings::Settings::load(&path);
    assert!(warn.is_none(), "{warn:?}");
    assert!(s.pair_play && s.self_care && !s.greet);
    s.pair_play = false;
    s.self_care = false;
    s.save(&path).unwrap();
    let (s, _) = kedi_core::settings::Settings::load(&path);
    assert!(!s.pair_play && !s.self_care);
}

#[test]
fn istege_bagli_karakter_kapali_gelir_var_olan_secim_korunur() {
    let pet = |key: &str| PetInfo {
        key: key.into(), name: key.into(), profile: Profile::Dengeli, icon: IconStyle::default(),
        default_size: None, baslangicta_kapali: true, sniffs: false,
    };
    let mut s = Settings::default();
    s.cat_mut("acik").enabled = true;
    s.ensure_pets(&[pet("acik"), pet("yeni")]);
    assert!(s.cat("acik").enabled);
    assert!(!s.cat("yeni").enabled);
}

#[test]
fn old_settings_file_gets_scenes_and_effects_on() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("a.json");
    std::fs::write(&path, r#"{"version":2,"scale":3}"#).unwrap();
    let (mut s, warn) = kedi_core::settings::Settings::load(&path);
    assert!(warn.is_none(), "{warn:?}");
    assert!(s.scenes && s.effects && s.mood_signs);
    (s.scenes, s.effects, s.mood_signs) = (false, false, false);
    s.save(&path).unwrap();
    let (s, _) = kedi_core::settings::Settings::load(&path);
    assert!(!s.scenes && !s.effects && !s.mood_signs);
}
