use kedi_core::karakter::{import_dir, import_file, key_from_name, ImportStatus};
use std::io::Write;
use std::path::Path;

/// A real picture of one pixel.
const PNG: [u8; 70] = [137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 224, 18, 145, 251, 15, 0, 1, 164, 1, 60, 147, 139, 14, 183, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130];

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
            ("paketler/temel/runtime.json", br#"{"clips":{"sit_breath":{"sheet":"sheets/sit_breath.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#),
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
fn rejects_names_that_leave_the_folder() {
    for bad in [
        "../kacak.png",
        "paketler/temel/sheets/../../../x.png",
        "/mutlak.json",
        "paketler\\temel\\runtime.json",
        "ek/../../x.json",
        "C:/x.png",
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

#[test]
fn export_then_import_round_trips_and_leaves_private_files_out() {
    let d = tempfile::tempdir().unwrap();
    let a = d.path().join("a");
    let b = d.path().join("b");
    let c = a.join("pamuk");
    std::fs::create_dir_all(c.join("paketler/temel/sheets")).unwrap();
    std::fs::create_dir_all(c.join("ozel")).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(c.join("kedi.json"), br#"{"name":"Pamuk"}"#).unwrap();
    std::fs::write(c.join("paketler/temel/runtime.json"), br#"{"clips":{"sit_breath":{"sheet":"sheets/sit_breath.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#).unwrap();
    std::fs::write(c.join("paketler/temel/sheets/sit_breath.png"), PNG).unwrap();
    std::fs::write(c.join("ozel/foto.jpg"), b"gizli").unwrap();
    let out = d.path().join("pamuk.karakter");
    kedi_core::karakter::export(&a, "pamuk", &out).unwrap();
    let names: Vec<String> = {
        let z = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        z.file_names().map(str::to_string).collect()
    };
    assert!(names.contains(&"karakter.json".to_string()));
    assert!(!names.iter().any(|n| n.contains("ozel") || n.contains("foto")));
    assert_eq!(import_file(&out, &b).status, ImportStatus::Imported);
    assert!(b.join("pamuk/paketler/temel/sheets/sit_breath.png").exists());
    assert!(kedi_core::karakter::export(&a, "../x", &out).is_err());
    assert!(kedi_core::karakter::export(&a, "yok", &out).is_err());
}

#[test]
fn remove_moves_the_folder_aside_and_never_overwrites() {
    let d = tempfile::tempdir().unwrap();
    let k = d.path().join("kediler");
    let r = d.path().join("kaldirilan");
    for _ in 0..2 {
        std::fs::create_dir_all(k.join("pamuk/paketler/temel")).unwrap();
        std::fs::write(k.join("pamuk/paketler/temel/runtime.json"), b"{}").unwrap();
        let to = kedi_core::karakter::remove(&k, "pamuk", &r).unwrap();
        assert!(to.join("paketler/temel/runtime.json").exists());
        assert!(!k.join("pamuk").exists());
    }
    assert!(r.join("pamuk").exists() && r.join("pamuk-2").exists());
    assert!(kedi_core::karakter::remove(&k, "pamuk", &r).is_err());
    assert!(kedi_core::karakter::remove(&k, "..", &r).is_err());
}

#[test]
fn removed_character_export_is_moved_aside_and_restore_works() {
    let d = tempfile::tempdir().unwrap();
    let (k, r, ex) = (d.path().join("kediler"), d.path().join("kaldirilan"), d.path().join("karakterler"));
    let pk = k.join("pamuk/paketler/temel");
    std::fs::create_dir_all(&pk).unwrap();
    std::fs::write(pk.join("runtime.json"), "{}").unwrap();
    std::fs::create_dir_all(&ex).unwrap();
    std::fs::write(ex.join("pamuk.karakter"), b"x").unwrap();
    kedi_core::karakter::remove(&k, "pamuk", &r).unwrap();
    let moved = kedi_core::karakter::move_export_aside(&ex, "pamuk", &r).unwrap();
    assert!(moved.exists() && !ex.join("pamuk.karakter").exists());
    assert!(kedi_core::karakter::move_export_aside(&ex, "pamuk", &r).is_none());
    // Açılışta yeniden kurulmaz.
    assert!(import_dir(&ex, &k).is_empty());
    assert_eq!(kedi_core::karakter::list_removed(&r), vec!["pamuk".to_string()]);
    assert_eq!(kedi_core::karakter::restore(&r, "pamuk", &k).unwrap(), "pamuk");
    assert!(k.join("pamuk/paketler/temel/runtime.json").exists());
    assert!(kedi_core::karakter::list_removed(&r).is_empty());
}

#[test]
fn restore_refuses_bad_names_and_installed_keys() {
    let d = tempfile::tempdir().unwrap();
    let (k, r) = (d.path().join("kediler"), d.path().join("kaldirilan"));
    for base in [&k, &r] {
        let pk = base.join("pamuk/paketler/temel");
        std::fs::create_dir_all(&pk).unwrap();
        std::fs::write(pk.join("runtime.json"), "{}").unwrap();
    }
    assert!(kedi_core::karakter::restore(&r, "pamuk", &k).is_err());
    assert!(kedi_core::karakter::restore(&r, "..", &k).is_err());
    assert!(kedi_core::karakter::restore(&r, "yok", &k).is_err());
    assert!(r.join("pamuk").exists(), "başarısız geri alma klasörü bozmaz");
}

fn kimlikli(path: &Path) {
    make_zip(
        path,
        &[
            ("karakter.json", br#"{"ad":"Ejderya","anahtar":"ejderya","bicim":1}"#),
            ("paketler/temel/sheets/sit_breath.png", &PNG),
            ("paketler/temel/runtime.json", br#"{"clips":{"sit_breath":{"sheet":"sheets/sit_breath.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#),
        ],
    );
}

#[test]
fn adi_degisen_dosya_kendi_kimligiyle_kurulur_ve_kaldirilinca_kenara_alinir() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir(&kediler).unwrap();
    let f = d.path().join("ejderya (1).karakter");
    kimlikli(&f);
    let r = import_file(&f, &kediler);
    assert_eq!((r.key.as_str(), r.status), ("ejderya", ImportStatus::Imported));
    let g = d.path().join("baska.karakter");
    kimlikli(&g);
    assert_eq!(import_file(&g, &kediler).status, ImportStatus::AlreadyInstalled);
    std::fs::remove_file(&g).unwrap();
    let kenar = d.path().join("kaldirilan");
    assert!(kedi_core::karakter::move_export_aside(d.path(), "ejderya", &kenar).is_some());
    assert!(!f.exists());
}

#[test]
fn oturma_klibi_olmayan_paket_reddedilir() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir(&kediler).unwrap();
    let f = d.path().join("bos.karakter");
    make_zip(&f, &[("paketler/temel/runtime.json", br#"{"clips":{"walk_left":{}}}"#)]);
    assert!(matches!(import_file(&f, &kediler).status, ImportStatus::Rejected(_)));
    assert_eq!(std::fs::read_dir(&kediler).unwrap().count(), 0);
}

#[test]
fn ayni_karakterin_butun_kurulum_dosyalari_kenara_alinir() {
    let d = tempfile::tempdir().unwrap();
    let (dir, kediler, kenar) = (d.path().join("karakterler"), d.path().join("kediler"), d.path().join("kaldirilan"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&kediler).unwrap();
    kimlikli(&dir.join("ejderya.karakter"));
    kimlikli(&dir.join("ejderya (1).karakter"));
    import_dir(&dir, &kediler);
    kedi_core::karakter::remove(&kediler, "ejderya", &kenar).unwrap();
    kedi_core::karakter::move_export_aside(&dir, "ejderya", &kenar).unwrap();
    assert!(import_dir(&dir, &kediler).is_empty(), "kaldırılan karakter geri geldi");
}

#[test]
fn eski_surumde_dosya_adiyla_kurulan_ikinci_kez_kurulmaz() {
    let d = tempfile::tempdir().unwrap();
    let kediler = d.path().join("kediler");
    std::fs::create_dir_all(kediler.join("boncuk")).unwrap();
    let f = d.path().join("boncuk.karakter");
    kimlikli(&f);
    assert_eq!(import_file(&f, &kediler).status, ImportStatus::AlreadyInstalled);
    assert_eq!(key_from_name("con"), None);
    assert_eq!(key_from_name("com1"), None);
    assert!(key_from_name("coma").is_some());
}

#[test]
fn guncelleme_yalniz_farkli_ve_daha_yeni_surumde_sorulur() {
    use kedi_core::karakter::{update_file, update_info};
    let paket = |yol: &Path, ad: &str, yapim: u64| {
        make_zip(
            yol,
            &[
                ("kedi.json", format!(r#"{{"name":"{ad}"}}"#).as_bytes()),
                ("karakter.json", format!(r#"{{"anahtar":"bal","yapim":{yapim}}}"#).as_bytes()),
                ("paketler/temel/runtime.json", br#"{"clips":{"sit_breath":{"sheet":"sheets/sit_breath.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#),
                ("paketler/temel/sheets/sit_breath.png", &PNG),
            ],
        )
    };
    let d = tempfile::tempdir().unwrap();
    let (kediler, onceki) = (d.path().join("kediler"), d.path().join("onceki"));
    std::fs::create_dir(&kediler).unwrap();
    let f = d.path().join("bal.karakter");
    paket(&f, "Bal", 100);
    assert_eq!(update_info(&f, &kediler), None, "kurulu değil");
    assert_eq!(import_file(&f, &kediler).status, ImportStatus::Imported);
    assert_eq!(update_info(&f, &kediler), None, "aynı dosya");
    paket(&f, "Eski Bal", 50);
    assert_eq!(update_info(&f, &kediler), None, "daha eski");
    paket(&f, "Bal 2", 200);
    let u = update_info(&f, &kediler).unwrap();
    assert_eq!((u.key.as_str(), u.name.as_str(), u.newer), ("bal", "Bal 2", true));
    assert_eq!(update_file(&f, &kediler, &onceki).as_deref(), Ok("bal"));
    let ad = |k: &Path| std::fs::read_to_string(k.join("bal/kedi.json")).unwrap();
    assert!(ad(&kediler).contains("Bal 2") && !ad(&onceki).contains("Bal 2"));
    // Bozuk dosya kurulu olana dokunmaz.
    std::fs::write(&f, b"bozuk").unwrap();
    assert!(update_file(&f, &kediler, &onceki).is_err());
    assert!(ad(&kediler).contains("Bal 2"));
}

const RT: &str = r#"{"clips":{"sit_breath":{"sheet":"sheets/sit_breath.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#;

fn install(d: &Path, entries: &[(&str, &[u8])]) -> (kedi_core::karakter::ImportReport, std::path::PathBuf) {
    let kediler = d.join("kediler");
    std::fs::create_dir_all(&kediler).unwrap();
    let f = d.join("pamuk.karakter");
    make_zip(&f, entries);
    (import_file(&f, &kediler), kediler)
}

#[test]
fn unknown_files_are_left_out_and_reported() {
    let d = tempfile::tempdir().unwrap();
    let foreign = ["paketler/temel/sheets/a.exe", "calistir.bat", "paketler/temel/sheets/alt/a.png", "ek/a.exe"];
    let mut entries: Vec<(&str, &[u8])> = vec![("paketler/temel/runtime.json", RT.as_bytes()), ("paketler/temel/sheets/sit_breath.png", &PNG)];
    entries.extend(foreign.iter().map(|n| (*n, b"zzz".as_slice())));
    let (r, kediler) = install(d.path(), &entries);
    assert_eq!(r.status, ImportStatus::Imported);
    assert_eq!(r.skipped, foreign);
    assert!(foreign.iter().all(|n| !kediler.join("pamuk").join(n).exists()));
}

#[test]
fn files_of_a_later_version_are_kept_and_exported_again() {
    let d = tempfile::tempdir().unwrap();
    let (r, kediler) = install(
        d.path(),
        &[
            ("paketler/temel/runtime.json", RT.as_bytes()),
            ("paketler/temel/sheets/sit_breath.png", &PNG),
            ("ek/card.json", br#"{"legs":2}"#),
            ("ek/face.png", &PNG),
        ],
    );
    assert_eq!((r.status, r.skipped.len()), (ImportStatus::Imported, 0));
    let out = d.path().join("again.karakter");
    kedi_core::karakter::export(&kediler, "pamuk", &out).unwrap();
    let other = d.path().join("other");
    std::fs::create_dir(&other).unwrap();
    assert_eq!(import_file(&out, &other).status, ImportStatus::Imported);
    assert_eq!(std::fs::read(other.join("pamuk/ek/card.json")).unwrap(), br#"{"legs":2}"#);
    assert_eq!(std::fs::read(other.join("pamuk/ek/face.png")).unwrap(), PNG);
}

#[test]
fn a_package_of_a_newer_format_is_not_installed() {
    for (info, ok) in [
        (r#"{"anahtar":"pamuk"}"#, true),
        (r#"{"anahtar":"pamuk","bicim":1}"#, true),
        (r#"{"anahtar":"pamuk","bicim":2}"#, false),
        (r#"{"anahtar":"pamuk","bicim":"x"}"#, false),
    ] {
        let d = tempfile::tempdir().unwrap();
        // It says so even when the newer format breaks other rules.
        let runtime = if ok { RT } else { "[]" };
        let (r, _) = install(d.path(), &[("karakter.json", info.as_bytes()), ("paketler/temel/runtime.json", runtime.as_bytes()), ("paketler/temel/sheets/sit_breath.png", &PNG)]);
        match r.status {
            ImportStatus::Imported => assert!(ok, "{info}"),
            ImportStatus::Rejected(why) => assert!(!ok && why.contains("daha yeni"), "{info}: {why}"),
            s => panic!("{s:?}"),
        }
    }
}

#[test]
fn without_a_sitting_picture_nothing_is_installed_and_the_file_is_named() {
    let d = tempfile::tempdir().unwrap();
    let cut = &PNG[..PNG.len() - 20];
    let cases: [&[(&str, &[u8])]; 2] = [
        &[("paketler/temel/runtime.json", RT.as_bytes())],
        &[("paketler/temel/runtime.json", RT.as_bytes()), ("paketler/temel/sheets/sit_breath.png", cut)],
    ];
    for entries in cases {
        let (r, kediler) = install(d.path(), entries);
        assert!(matches!(&r.status, ImportStatus::Rejected(w) if w.contains("sheets/sit_breath.png")), "{r:?}");
        assert_eq!(std::fs::read_dir(&kediler).unwrap().count(), 0);
    }
}

#[test]
fn one_damaged_clip_does_not_take_the_others_with_it() {
    let d = tempfile::tempdir().unwrap();
    let rt = r#"{"clips":{"sit_breath":{"sheet":"sheets/sit_breath.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100},"yawn":{"sheet":"a"},"walk_left":{"sheet":"sheets/w.png","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}}"#;
    let (r, kediler) = install(d.path(), &[("paketler/temel/runtime.json", rt.as_bytes()), ("paketler/temel/sheets/sit_breath.png", &PNG)]);
    assert_eq!(r.status, ImportStatus::Imported);
    assert_eq!(r.lost_clips.len(), 2, "{r:?}");
    assert!(r.remark().is_some_and(|t| t.starts_with('2')));
    let (pack, _) = kedi_core::pack::Pack::load(&kediler.join("pamuk/paketler/temel"));
    assert!(pack.has("sit_breath") && pack.clips.len() == 1);
}

#[test]
fn a_damaged_update_leaves_the_installed_character_alone_and_says_why() {
    let d = tempfile::tempdir().unwrap();
    let (r, kediler) = install(d.path(), &[("paketler/temel/runtime.json", RT.as_bytes()), ("paketler/temel/sheets/sit_breath.png", &PNG)]);
    assert_eq!(r.status, ImportStatus::Imported);
    let (r, _) = install(d.path(), &[("kedi.json", br#"{"name":"New"}"#), ("paketler/temel/runtime.json", RT.as_bytes())]);
    assert!(matches!(&r.status, ImportStatus::Rejected(w) if w.contains("sit_breath.png")), "{r:?}");
    assert!(kedi_core::karakter::update_file(&d.path().join("pamuk.karakter"), &kediler, &d.path().join("old")).is_err());
    assert!(kediler.join("pamuk/paketler/temel/sheets/sit_breath.png").exists());
    assert!(!kediler.join("pamuk/kedi.json").exists());
}

/// The biggest pet with room to grow: 0.18 stopped at 120 files.
#[test]
fn a_real_pet_with_many_more_sheets_goes_out_and_in() {
    let d = tempfile::tempdir().unwrap();
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/refik/paketler/temel");
    let to = d.path().join("a/refik/paketler/temel");
    std::fs::create_dir_all(to.join("sheets")).unwrap();
    std::fs::copy(from.join("runtime.json"), to.join("runtime.json")).unwrap();
    for e in std::fs::read_dir(from.join("sheets")).unwrap().flatten() {
        std::fs::copy(e.path(), to.join("sheets").join(e.file_name())).unwrap();
    }
    (0..200).for_each(|i| std::fs::write(to.join(format!("sheets/more_{i}.png")), PNG).unwrap());
    let (out, b) = (d.path().join("refik.karakter"), d.path().join("b"));
    std::fs::create_dir(&b).unwrap();
    kedi_core::karakter::export(&d.path().join("a"), "refik", &out).unwrap();
    let r = import_file(&out, &b);
    assert_eq!((&r.status, r.lost_clips.len()), (&ImportStatus::Imported, 0), "{r:?}");
}

#[test]
fn pictures_outside_the_package_and_cut_pictures_are_lost_clips() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("outside.png"), PNG).unwrap();
    let clip = |sheet: &str| format!(r#"{{"sheet":"{sheet}","frame_w":1,"frame_h":1,"frame_count":1,"ground_y":0,"frame_ms":100}}"#);
    let abs = d.path().join("outside.png").to_string_lossy().replace('\\', "/");
    let rt = RT.replacen("}}", &format!("}},\"a\":{},\"b\":{},\"c\":{},\"d\":{}}}", clip("../../../../outside.png"), clip(&abs), clip("sheets/cut.png"), clip("sheets/aux.png")), 1);
    let cut = &PNG[..PNG.len() - 12];
    let (r, kediler) = install(
        d.path(),
        &[
            ("paketler/temel/runtime.json", rt.as_bytes()),
            ("paketler/temel/sheets/sit_breath.png", &PNG),
            ("paketler/temel/sheets/cut.png", cut),
            ("paketler/temel/sheets/aux.png", &PNG),
        ],
    );
    assert_eq!((&r.status, r.lost_clips.len(), r.skipped.len()), (&ImportStatus::Imported, 4, 1), "{r:?}");
    let (pack, _) = kedi_core::pack::Pack::load(&kediler.join("pamuk/paketler/temel"));
    assert!(!pack.has("a") && !pack.has("b"), "nothing from outside is opened");
}
