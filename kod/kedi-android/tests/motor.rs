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
