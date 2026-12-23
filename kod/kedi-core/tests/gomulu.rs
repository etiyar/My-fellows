use kedi_core::gomulu::{seed, STAMP_FILE};
use std::fs;
use std::io::Write;

const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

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
