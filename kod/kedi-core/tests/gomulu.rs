use kedi_core::gomulu::{seed, STAMP_FILE};
use std::fs;
use std::io::Write;

/// A real picture of one pixel.
const PNG: [u8; 70] = [137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 224, 18, 145, 251, 15, 0, 1, 164, 1, 60, 147, 139, 14, 183, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130];

fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opt = zip::write::SimpleFileOptions::default();
    for (n, d) in entries {
        z.start_file(*n, opt).unwrap();
        z.write_all(d).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn two_pets(tag: &str) -> Vec<u8> {
    let kedi = format!("{{\"name\":\"{tag}\"}}");
    make_zip(&[
        ("hanim/kedi.json", kedi.as_bytes()),
        ("hanim/paketler/temel/runtime.json", br#"{"clips":{}}"#),
        ("hanim/paketler/temel/sheets/sit_breath.png", &PNG),
        ("refik/kedi.json", kedi.as_bytes()),
        ("refik/paketler/temel/runtime.json", br#"{"clips":{}}"#),
    ])
}

#[test]
fn ilk_kurulum_ikisini_acar_ve_damga_yazar() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    let r = seed(&two_pets("v1"), &root, "0.1.0");
    assert_eq!(r.installed, vec!["hanim", "refik"]);
    assert!(r.updated.is_empty() && r.failed.is_empty());
    assert!(root.join("hanim/paketler/temel/sheets/sit_breath.png").is_file());
    assert_eq!(fs::read_to_string(root.join(STAMP_FILE)).unwrap(), "0.1.0");
}

#[test]
fn ayni_surumde_hicbir_sey_yapmaz() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    seed(&two_pets("v1"), &root, "0.1.0");
    fs::remove_dir_all(root.join("refik")).unwrap(); // kullanıcı kaldırdı
    let r = seed(&two_pets("v1"), &root, "0.1.0");
    assert_eq!(r, Default::default());
    assert!(!root.join("refik").exists());
}

#[test]
fn guncellemede_yalniz_diskteki_gomulu_karakter_yenilenir() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    seed(&two_pets("eski"), &root, "0.1.0");
    fs::remove_dir_all(root.join("refik")).unwrap(); // kaldırılmış, geri gelmemeli
    fs::create_dir_all(root.join("ejderya/paketler/temel")).unwrap(); // kullanıcının kendi karakteri
    fs::write(root.join("ejderya/kedi.json"), "{}").unwrap();
    let r = seed(&two_pets("yeni"), &root, "0.2.0");
    assert_eq!(r.updated, vec!["hanim"]);
    assert!(r.installed.is_empty() && r.failed.is_empty());
    assert!(fs::read_to_string(root.join("hanim/kedi.json")).unwrap().contains("yeni"));
    assert!(!root.join("refik").exists());
    assert!(root.join("ejderya/kedi.json").is_file());
    assert_eq!(fs::read_to_string(root.join(STAMP_FILE)).unwrap(), "0.2.0");
    // Geçici klasör kalmamalı.
    let kalan: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with('.') && n != STAMP_FILE && n != ".gomulu_bilinen")
        .collect();
    assert!(kalan.is_empty(), "{kalan:?}");
}

#[test]
fn damgasiz_ama_dolu_klasorde_var_olana_dokunmaz() {
    // Eski zip'ten ya da build.bat'ten gelen, damgasız kediler klasörü.
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    fs::create_dir_all(root.join("hanim/paketler/temel")).unwrap();
    fs::write(root.join("hanim/kedi.json"), "ozel").unwrap();
    let r = seed(&two_pets("v1"), &root, "0.1.0");
    assert_eq!(r.installed, vec!["refik"]);
    assert_eq!(fs::read_to_string(root.join("hanim/kedi.json")).unwrap(), "ozel");
}

#[test]
fn tehlikeli_yol_reddedilir_ve_damga_yazilmaz() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    let kotu = make_zip(&[("hanim/../../kacak.txt", b"x")]);
    let r = seed(&kotu, &root, "0.1.0");
    assert_eq!(r.failed.len(), 1);
    assert!(!root.join(STAMP_FILE).exists());
    assert!(!d.path().join("kacak.txt").exists());
}

#[test]
fn izin_verilmeyen_dosya_turu_reddedilir() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    let kotu = make_zip(&[("hanim/foto.jpg", b"x")]);
    assert_eq!(seed(&kotu, &root, "0.1.0").failed.len(), 1);
}

#[test]
fn eski_karakter_dosyasi_gomulu_karakterin_guncellemesi_sayilmaz() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    seed(&two_pets("yeni"), &root, "0.1.0");
    let eski = d.path().join("hanim.karakter");
    fs::write(&eski, make_zip(&[
        ("kedi.json", br#"{"name":"eski"}"#),
        ("karakter.json", br#"{"anahtar":"hanim","yapim":1}"#),
        ("paketler/temel/runtime.json", br#"{"clips":{}}"#),
    ]))
    .unwrap();
    // Açılışta yalnız "kesin yeni" sorulur; eski dosya ne yeni ne de sorulacak bir güncelleme.
    assert!(kedi_core::karakter::update_info(&eski, &root).is_none_or(|u| !u.newer));
}

#[test]
fn guncelleme_yuklenen_karakteri_korur_yeni_geleni_kurar() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("kediler");
    seed(&two_pets("v1"), &root, "1");
    // Hanım kullanıcının dosyasından yüklenmiş.
    fs::write(root.join("hanim/karakter.json"), br#"{"anahtar":"hanim","yapim":5}"#).unwrap();
    fs::write(root.join("hanim/kedi.json"), "benim").unwrap();
    let yeni = make_zip(&[
        ("hanim/kedi.json", br#"{"name":"v2"}"#),
        ("hanim/paketler/temel/runtime.json", br#"{"clips":{}}"#),
        ("yeni/kedi.json", br#"{"baslangicta_kapali":true}"#),
        ("yeni/paketler/temel/runtime.json", br#"{"clips":{}}"#),
    ]);
    let r = seed(&yeni, &root, "2");
    assert_eq!(r.installed, vec!["yeni"]);
    assert!(r.updated.is_empty());
    assert_eq!(fs::read_to_string(root.join("hanim/kedi.json")).unwrap(), "benim");
}

#[test]
fn kullanicinin_karakterine_yeni_cizim_gelirse_guncelleme_onerilir() {
    const RT: &[u8] = br#"{"clips":{"sit_breath":{"sheet":"sheets/fly.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#;
    const RT2: &[u8] = br#"{"clips":{"sit_breath":{"sheet":"sheets/fly.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100},"dive":{}}}"#;
    let tmp = std::env::temp_dir().join(format!("kedi_oneri_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let root = tmp.join("kediler");
    let sheets = root.join("ejder/paketler/temel/sheets");
    std::fs::create_dir_all(&sheets).unwrap();
    std::fs::write(root.join("ejder/karakter.json"), r#"{"anahtar":"ejder","yapim":5}"#).unwrap();
    std::fs::write(root.join("ejder/paketler/temel/runtime.json"), RT).unwrap();
    std::fs::write(sheets.join("fly.png"), PNG).unwrap();
    std::fs::write(root.join(".gomulu_surum"), "1.0.0").unwrap();
    let dosya = tmp.join("karakterler/ejder.karakter");

    // Yeni sayfa yoksa öneri yok.
    let ayni = make_zip(&[("ejder/paketler/temel/runtime.json", RT), ("ejder/paketler/temel/sheets/fly.png", &PNG)]);
    kedi_core::gomulu::seed(&ayni, &root, "1.0.1");
    assert!(!dosya.exists());

    let yeni = make_zip(&[
        ("ejder/paketler/temel/runtime.json", RT2),
        ("ejder/paketler/temel/sheets/fly.png", &PNG),
        ("ejder/paketler/temel/sheets/dive.png", &PNG),
    ]);
    let r = kedi_core::gomulu::seed(&yeni, &root, "1.0.2");
    assert!(r.failed.is_empty(), "{:?}", r.failed);
    assert!(!sheets.join("dive.png").exists(), "kurulu karakter kendiliğinden değişmez");
    assert!(kedi_core::karakter::update_info(&dosya, &root).is_some_and(|u| u.newer));
    kedi_core::karakter::update_file(&dosya, &root, &tmp.join("onceki")).unwrap();
    assert!(sheets.join("dive.png").exists());
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A character installed from a file, one built-in zip that brings a new sheet, and a stale
/// update file already waiting: the stale file must not be what "Update" installs (0.10.1 bug).
fn installed_by_user(tmp: &std::path::Path) -> std::path::PathBuf {
    let root = tmp.join("kediler");
    let sheets = root.join("ejder/paketler/temel/sheets");
    fs::create_dir_all(&sheets).unwrap();
    fs::write(root.join("ejder/karakter.json"), r#"{"anahtar":"ejder","yapim":5}"#).unwrap();
    fs::write(root.join("ejder/kedi.json"), r#"{"name":"Ejder"}"#).unwrap();
    fs::write(root.join("ejder/paketler/temel/runtime.json"), br#"{"clips":{}}"#).unwrap();
    fs::write(sheets.join("fly.png"), PNG).unwrap();
    fs::write(root.join(".gomulu_surum"), "1").unwrap();
    root
}

fn with_dive() -> Vec<u8> {
    make_zip(&[
        ("ejder/kedi.json", br#"{"name":"Ejder"}"#),
        ("ejder/paketler/temel/runtime.json", br#"{"clips":{"sit_breath":{"sheet":"sheets/fly.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100},"dive":{}}}"#),
        ("ejder/paketler/temel/sheets/fly.png", &PNG),
        ("ejder/paketler/temel/sheets/dive.png", &PNG),
    ])
}

#[test]
fn stale_update_file_is_set_aside_and_replaced() {
    let d = tempfile::tempdir().unwrap();
    let root = installed_by_user(d.path());
    let pending = d.path().join("karakterler/ejder.karakter");
    fs::create_dir_all(pending.parent().unwrap()).unwrap();
    let stale = make_zip(&[
        ("karakter.json", br#"{"anahtar":"ejder","bicim":1,"yapim":9}"#),
        ("kedi.json", br#"{"name":"Ejder"}"#),
        ("paketler/temel/runtime.json", br#"{"clips":{"glide":{}}}"#),
        ("paketler/temel/sheets/fly.png", &PNG),
    ]);
    fs::write(&pending, &stale).unwrap();
    let r = seed(&with_dive(), &root, "2");
    assert!(r.failed.is_empty(), "{:?}", r.failed);
    assert_eq!(fs::read(d.path().join("onceki/ejder.karakter")).unwrap(), stale, "nothing is lost");
    kedi_core::karakter::update_file(&pending, &root, &d.path().join("onceki")).unwrap();
    assert!(root.join("ejder/paketler/temel/sheets/dive.png").exists());
}

#[test]
fn new_pet_information_is_offered_even_without_new_sheets() {
    let d = tempfile::tempdir().unwrap();
    let root = installed_by_user(d.path());
    let zip = make_zip(&[
        ("ejder/kedi.json", br#"{"name":"Ejder","koklama":true}"#),
        ("ejder/paketler/temel/runtime.json", br#"{"clips":{}}"#),
        ("ejder/paketler/temel/sheets/fly.png", &PNG),
    ]);
    seed(&zip, &root, "2");
    assert!(d.path().join("karakterler/ejder.karakter").exists());
}
