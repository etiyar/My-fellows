use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};

#[test]
fn same_seed_same_sequence() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    for _ in 0..100 {
        assert_eq!(a.range_u32(0, 1000), b.range_u32(0, 1000));
    }
    let f = a.next_f32();
    assert!((0.0..1.0).contains(&f));
}
#[test]
fn energetic_walks_faster_and_idles_shorter() {
    let calm = Params::from_temperament(&Temperament::sakin_nazli());
    let wild = Params::from_temperament(&Temperament::enerjik_deli());
    assert!(wild.walk_px_s > calm.walk_px_s);
    assert!(wild.idle_ms.1 < calm.idle_ms.1);
}
#[test]
fn sleepy_prefers_yawn_and_roll() {
    let calm = Params::from_temperament(&Temperament::sakin_nazli());
    let wild = Params::from_temperament(&Temperament::enerjik_deli());
    assert!(calm.w_yawn + calm.w_roll > wild.w_yawn + wild.w_roll);
}
