//! Uygulama içi güncelleme: yalnız özeti tutan paket kurulur.
#![cfg(not(target_os = "android"))]
use kedi_core::guncelleme::kurulum::{eski_adi, kur};
use sha2::{Digest, Sha256};
use std::io::Write;

fn paket() -> (Vec<u8>, String) {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file("MyFellows/MyFellows.exe", zip::write::SimpleFileOptions::default()).unwrap();
    z.write_all(b"yeni").unwrap();
    let v = z.finish().unwrap().into_inner();
    let o: String = Sha256::digest(&v).iter().map(|b| format!("{b:02x}")).collect();
    (v, format!("{o}  MyFellows-windows-x64.zip\r\n"))
}

#[test]
fn dogru_ozetle_exe_degisir_eskisi_saklanir() {
    let d = tempfile::tempdir().unwrap();
    let exe = d.path().join("MyFellows.exe");
    std::fs::write(&exe, b"eski").unwrap();
    let (z, o) = paket();
    kur(&z, &o, &exe).unwrap();
    assert_eq!(std::fs::read(&exe).unwrap(), b"yeni");
    assert_eq!(std::fs::read(eski_adi(&exe)).unwrap(), b"eski");
}

#[test]
fn yanlis_ozet_hicbir_seye_dokunmaz() {
    let d = tempfile::tempdir().unwrap();
    let exe = d.path().join("MyFellows.exe");
    std::fs::write(&exe, b"eski").unwrap();
    let (z, _) = paket();
    assert!(kur(&z, "00  MyFellows-windows-x64.zip", &exe).is_err());
    assert_eq!(std::fs::read(&exe).unwrap(), b"eski");
    assert!(!eski_adi(&exe).exists());
}
