//! Koşabilen karakter arada bir kendiliğinden hızlı tur atar; koşamayan atmaz.
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};

fn tur_sayisi(ad: &str, dakika: u32) -> u32 {
    let kok = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let paket = Pack::load(&kok.join(ad).join("paketler/temel")).0;
    let p = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new(ad, std::sync::Arc::new(paket), p, Rng::new(1), 500.0);
    let (mut n, mut onceki) = (0, false);
    for _ in 0..dakika * 600 {
        c.update(100, 0.0, 1000.0);
        n += u32::from(c.hizli_turda() && !onceki);
        onceki = c.hizli_turda();
    }
    n
}

#[test]
fn kedi_saatte_birkac_tur_atar() {
    let n = tur_sayisi("hanim", 60);
    assert!((3..=15).contains(&n), "{n}");
}

#[test]
fn kosu_klibi_olmayan_atmaz() {
    assert_eq!(tur_sayisi("bal", 60), 0);
}
