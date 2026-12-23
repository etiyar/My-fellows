//! Büyük köpek kedi boyundaki yatağa ve kutuya gitmez; kediler etkilenmez.
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};

#[test]
fn yalniz_bal_buyuk_sayilir() {
    let kok = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    for (ad, buyuk) in [("hanim", false), ("refik", false), ("bal", true)] {
        let paket = Pack::load(&kok.join(ad).join("paketler/temel")).0;
        let p = Params::from_temperament(&Temperament::sakin_nazli());
        let c = Cat::new(ad, std::sync::Arc::new(paket), p, Rng::new(1), 0.0);
        assert_eq!(c.buyuk(), buyuk, "{ad}");
    }
}
