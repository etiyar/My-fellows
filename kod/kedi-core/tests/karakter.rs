use kedi_core::karakter::{import_dir, import_file, key_from_name, ImportStatus};
use std::io::Write;
use std::path::Path;

const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let f = std::fs::File::create(path).unwrap();
    let mut z = zip::ZipWriter::new(f);
    let opt = zip::write::SimpleFileOptions::default();
    for (n, d) in entries {
        z.start_file(*n, opt).unwrap();
        z.write_all(d).unwrap();
    }
    z.finish().unwrap();
}

fn good(path: &Path) {
    make_zip(
        path,
        &[
            ("kedi.json", br#"{"name":"Pamuk"}"#),
            ("paketler/temel/runtime.json", br#"{"clips":{}}"#),
            ("paketler/temel/sheets/sit_breath.png", &PNG),
        ],
    );
}

#[test]
fn key_rules() {
    assert_eq!(key_from_name("Pamuk").as_deref(), Some("pamuk"));
    assert_eq!(key_from_name("a b"), None);
    assert_eq!(key_from_name("../x"), None);
    assert_eq!(key_from_name(""), None);
    assert_eq!(key_from_name("-x"), None);
}

#[test]
fn imports_a_valid_package() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir(&kediler).unwrap();
    let f = d.path().join("pamuk.karakter");
    good(&f);
    let r = import_file(&f, &kediler);
    assert_eq!(r.status, ImportStatus::Imported, "{r:?}");
    assert!(kediler.join("pamuk/paketler/temel/runtime.json").exists());
    assert!(kediler.join("pamuk/paketler/temel/sheets/sit_breath.png").exists());
    assert!(!kediler.join(".pamuk.yeni").exists());
}

#[test]
fn never_overwrites_an_existing_character() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir_all(kediler.join("pamuk")).unwrap();
    std::fs::write(kediler.join("pamuk/dokunma.txt"), b"x").unwrap();
    let f = d.path().join("pamuk.karakter");
    good(&f);
    assert_eq!(import_file(&f, &kediler).status, ImportStatus::AlreadyInstalled);
    assert!(kediler.join("pamuk/dokunma.txt").exists());
    assert!(!kediler.join("pamuk/kedi.json").exists());
}

#[test]
fn rejects_path_traversal_and_foreign_files() {
    for bad in [
        "../kacak.png",
        "paketler/temel/sheets/../../../x.png",
        "/mutlak.json",
        "paketler\\temel\\runtime.json",
        "paketler/temel/sheets/a.exe",
        "calistir.bat",
        "paketler/temel/sheets/alt/a.png",
    ] {
        let d = tempfile::tempdir().unwrap();
        let kediler = d.path().join("kediler");
        std::fs::create_dir(&kediler).unwrap();
        let f = d.path().join("x.karakter");
        make_zip(&f, &[("paketler/temel/runtime.json", br#"{"clips":{}}"#), (bad, b"zzz")]);
        let r = import_file(&f, &kediler);
        assert!(matches!(r.status, ImportStatus::Rejected(_)), "{bad}: {r:?}");
        assert_eq!(std::fs::read_dir(&kediler).unwrap().count(), 0, "{bad}");
        assert!(!d.path().join("kacak.png").exists());
    }
}

#[test]
fn rejects_fake_png_bad_json_and_missing_runtime() {
    let cases: Vec<Vec<(&str, &[u8])>> = vec![
        vec![("paketler/temel/runtime.json", br#"{"clips":{}}"#), ("paketler/temel/sheets/a.png", b"not a png")],
        vec![("paketler/temel/runtime.json", b"{bozuk")],
        vec![("kedi.json", br#"{"name":"x"}"#)],
        vec![("paketler/temel/runtime.json", br#"{"baska":1}"#)],
    ];
    for (i, entries) in cases.iter().enumerate() {
        let d = tempfile::tempdir().unwrap();
        let kediler = d.path().join("kediler");
        std::fs::create_dir(&kediler).unwrap();
        let f = d.path().join("x.karakter");
        make_zip(&f, entries);
        assert!(matches!(import_file(&f, &kediler).status, ImportStatus::Rejected(_)), "case {i}");
        assert_eq!(std::fs::read_dir(&kediler).unwrap().count(), 0, "case {i}");
    }
}

#[test]
fn rejects_non_zip_and_bad_names() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir(&kediler).unwrap();
    let f = d.path().join("x.karakter");
    std::fs::write(&f, b"merhaba").unwrap();
    assert!(matches!(import_file(&f, &kediler).status, ImportStatus::Rejected(_)));
    let g = d.path().join("Bos Luk.karakter");
    good(&g);
    assert!(matches!(import_file(&g, &kediler).status, ImportStatus::Rejected(_)));
}

#[test]
fn import_dir_handles_missing_dir_and_only_karakter_files() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir(&kediler).unwrap();
    assert!(import_dir(&d.path().join("yok"), &kediler).is_empty());
    let kar = d.path().join("karakterler");
    std::fs::create_dir(&kar).unwrap();
    good(&kar.join("pamuk.karakter"));
    std::fs::write(kar.join("notlar.txt"), b"x").unwrap();
    let r = import_dir(&kar, &kediler);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].status, ImportStatus::Imported);
}
