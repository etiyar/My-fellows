use kedi_core::pet::{seed_for, start_fraction, IconStyle, PetInfo};
use kedi_core::settings::{CatSettings, Profile, Settings};
use kedi_core::temperament::Temperament;
use std::fs;
use std::path::Path;

fn make_pack(root: &Path, key: &str, json: Option<&str>) {
    let dir = root.join(key).join("paketler").join("temel");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("runtime.json"), r#"{"clips":{}}"#).unwrap();
    if let Some(j) = json {
        fs::write(root.join(key).join("kedi.json"), j).unwrap();
    }
}

#[test]
fn discover_finds_every_pack_sorted_by_key() {
    let d = tempfile::tempdir().unwrap();
    make_pack(d.path(), "zeytin", None);
    make_pack(d.path(), "ada", None);
    fs::create_dir_all(d.path().join("not_a_pack")).unwrap();
    fs::write(d.path().join("readme.txt"), "x").unwrap();
    let keys: Vec<String> = PetInfo::discover(d.path()).into_iter().map(|p| p.key).collect();
    assert_eq!(keys, vec!["ada", "zeytin"]);
}

#[test]
fn discover_on_missing_folder_is_empty() {
    assert!(PetInfo::discover(Path::new("/yok/boyle/bir/klasor")).is_empty());
}

#[test]
fn defaults_without_a_json_file() {
    let d = tempfile::tempdir().unwrap();
    make_pack(d.path(), "pamuk", None);
    let p = PetInfo::load(d.path(), "pamuk");
    assert_eq!(p.name, "Pamuk");
    assert_eq!(p.profile, Profile::Dengeli);
    assert_eq!(p.icon, IconStyle::default());
}

#[test]
fn reads_name_profile_and_icon_from_json() {
    let d = tempfile::tempdir().unwrap();
    make_pack(
        d.path(),
        "hanim",
        Some(r#"{"name":"Hanım","profile":"sakin_nazli","icon":{"body":[252,248,240],"mark":[112,86,72],"marks":[[2,2],[3,2]]}}"#),
    );
    let p = PetInfo::load(d.path(), "hanim");
    assert_eq!(p.name, "Hanım");
    assert_eq!(p.profile, Profile::SakinNazli);
    assert_eq!(p.icon.body, (252, 248, 240));
    assert_eq!(p.icon.mark, (112, 86, 72));
    assert_eq!(p.icon.marks, vec![(2, 2), (3, 2)]);
}

#[test]
fn broken_or_odd_json_never_fails() {
    let d = tempfile::tempdir().unwrap();
    make_pack(d.path(), "a", Some("{kırık"));
    make_pack(d.path(), "b", Some(r#"{"profile":"ozel","name":""}"#));
    make_pack(d.path(), "c", Some(r#"{"profile":"uzaylı","icon":{"body":[1,2]}}"#));
    for k in ["a", "b", "c"] {
        let p = PetInfo::load(d.path(), k);
        assert_eq!(p.profile, Profile::Dengeli, "{k}");
        assert_eq!(p.name, k.to_uppercase(), "{k}");
        assert_eq!(p.icon, IconStyle::default(), "{k}");
    }
}

#[test]
fn ensure_pets_adds_missing_pets_with_their_profile_and_keeps_existing_ones() {
    let d = tempfile::tempdir().unwrap();
    make_pack(d.path(), "hanim", Some(r#"{"profile":"sakin_nazli"}"#));
    make_pack(d.path(), "refik", Some(r#"{"profile":"enerjik_deli"}"#));
    let pets = PetInfo::discover(d.path());
    let mut s = Settings::default();
    s.cat_mut("refik").set_profile(Profile::Tembel);
    s.ensure_pets(&pets);
    assert_eq!(s.cat("hanim").profile, Profile::SakinNazli);
    assert_eq!(s.cat("hanim").effective_temperament(), Temperament::sakin_nazli());
    assert_eq!(s.cat("refik").profile, Profile::Tembel, "kullanıcının seçimi korunur");
}

#[test]
fn unknown_pet_gets_the_balanced_profile() {
    assert_eq!(Settings::default().cat("bilinmeyen").profile, Profile::Dengeli);
    assert_eq!(CatSettings::for_profile(Profile::Tembel).profile, Profile::Tembel);
}

#[test]
fn start_positions_and_seeds_keep_the_old_two_cat_layout() {
    assert!((start_fraction(0) - 0.30).abs() < 1e-6);
    assert!((start_fraction(1) - 0.62).abs() < 1e-6);
    assert_eq!(seed_for(0), 11);
    assert_eq!(seed_for(1), 23);
}

#[test]
fn many_pets_stay_inside_the_screen_and_apart() {
    let f: Vec<f32> = (0..6).map(start_fraction).collect();
    assert!(f.iter().all(|x| (0.05..=0.95).contains(x)), "{f:?}");
    for i in 0..f.len() {
        for j in i + 1..f.len() {
            assert!((f[i] - f[j]).abs() > 0.02, "{f:?}");
        }
    }
}

#[test]
fn every_portrait_shows_the_whole_first_picture() {
    use kedi_core::pack::Pack;
    use kedi_core::pet::portrait;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    for p in PetInfo::discover(&root) {
        let pack = Pack::load(&root.join(&p.key).join("paketler/temel")).0;
        let clip = pack.get("sit_breath").unwrap();
        let t = portrait(&pack).unwrap();
        let solid = |x: u32, y: u32| t.rgba[((y * t.w + x) * 4 + 3) as usize] > 0;
        // Something on all four edges, and not one pixel lost.
        assert!((0..t.w).any(|x| solid(x, 0)) && (0..t.w).any(|x| solid(x, t.h - 1)), "{}", p.key);
        assert!((0..t.h).any(|y| solid(0, y)) && (0..t.h).any(|y| solid(t.w - 1, y)), "{}", p.key);
        let drawn = (0..clip.frame_h).flat_map(|y| (0..clip.frame_w).map(move |x| (x, y))).filter(|(x, y)| clip.pixel(0, *x, *y)[3] > 0).count();
        assert_eq!(t.rgba.chunks(4).filter(|c| c[3] > 0).count(), drawn, "{}", p.key);
        let s = t.square();
        assert!(s.w == s.h && s.w == t.w.max(t.h));
    }
    assert!(portrait(&Pack::default()).is_none());
}
