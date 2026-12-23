//! Ateş geçişi: karakter yere konmadan alçalır, alevler yerde kalır, sonra söner.
use kedi_core::behavior::Cat;
use kedi_core::gecis;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

fn ejder(seed: u64) -> Cat {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/ejderya/paketler/temel");
    let (pack, warnings) = Pack::load(&dir);
    assert!(warnings.is_empty(), "{warnings:?}");
    let params = Params::from_temperament(&Temperament::dengeli());
    let mut c = Cat::new("ejderya", Arc::new(pack), params, Rng::new(seed), 300.0);
    c.set_size_ratio(0.5);
    c.set_max_alt(200.0);
    c
}

#[test]
fn fire_pass_stays_airborne_burns_the_ground_and_dies_out() {
    for seed in 1..6 {
        let mut c = ejder(seed);
        c.dene("strafe");
        let (mut started, mut most, mut min_alt, mut fire_ms) = (false, 0usize, f32::MAX, 0u32);
        for _ in 0..2000 {
            c.update(30, 0.0, 700.0);
            if c.ates_akisi().is_some() {
                started = true;
                fire_ms += 30;
                min_alt = min_alt.min(c.alt());
                assert!(c.clip_name().starts_with("dive_") || c.clip_name().starts_with("strafe_"), "{}", c.clip_name());
            }
            most = most.max(c.yangin().yamalar.len());
            if started && c.ates_akisi().is_none() && !c.yangin().yaniyor() {
                break;
            }
        }
        assert!(started, "seed {seed}: geçiş başlamadı");
        assert!(min_alt > 5.0, "seed {seed}: yere kondu ({min_alt})");
        assert!(most >= 4, "seed {seed}: {most} alev");
        assert!((900..=4000).contains(&fire_ms), "seed {seed}: {fire_ms} ms");
        assert!(!c.yangin().yaniyor(), "seed {seed}: alevler sönmedi");
    }
}

#[test]
fn a_low_ceiling_shortens_the_flame_and_no_room_means_no_pass() {
    let c = ejder(1);
    let mut rng = Rng::new(3);
    let (_, boy_high) = gecis::alcak_yukseklik(&c.pack, "right", 500.0, &mut rng).unwrap();
    let (low, boy_low) = gecis::alcak_yukseklik(&c.pack, "right", 40.0, &mut rng).unwrap();
    assert!(boy_low < boy_high && low <= 40.0);
    assert!(gecis::alcak_yukseklik(&c.pack, "right", 0.0, &mut rng).is_none());
}

#[test]
fn a_pack_without_the_clips_never_offers_it() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/hanim/paketler/temel");
    let pack = Pack::load(&dir).0;
    assert!(!kedi_core::panel::can_do(&pack, "strafe"));
}
