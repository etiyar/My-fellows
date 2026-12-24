//! A character near flames on the ground flinches, runs off and grooms at a distance.
use kedi_core::behavior::{update_all, Cat};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

const FLAME: f32 = 600.0;

fn pet(name: &str, x: f32) -> Cat {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler").join(name).join("paketler/temel");
    let params = Params::from_temperament(&Temperament::dengeli());
    Cat::new(name, Arc::new(Pack::load(&dir).0), params, Rng::new(7), x)
}

/// Runs for `ms` with one flame burning and returns the clips of the first character in order.
fn watch(cats: &mut [Cat], ms: u32) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..ms / 50 {
        update_all(cats, 50, 56.0, 1900.0);
        let clip = cats[0].clip_name().to_string();
        if seen.last() != Some(&clip) {
            seen.push(clip);
        }
    }
    seen
}

fn burning(mut victim: Cat) -> [Cat; 2] {
    victim.set_features(true, true, false);
    let mut dragon = pet("ejderya", 1500.0);
    dragon.light_fire(FLAME);
    [victim, dragon]
}

fn place(seen: &[String], prefix: &str) -> usize {
    seen.iter().position(|c| c.starts_with(prefix)).unwrap_or_else(|| panic!("no {prefix} in {seen:?}"))
}

#[test]
fn a_cat_near_a_flame_flinches_runs_and_grooms_far_away() {
    let mut cats = burning(pet("hanim", FLAME - 40.0));
    let seen = watch(&mut cats, 9000);
    assert!(place(&seen, "shock_") < place(&seen, "run_left"), "{seen:?}");
    assert!(place(&seen, "run_left") < place(&seen, "lick_left"), "{seen:?}");
    assert!(FLAME - cats[0].x > 180.0, "x = {}", cats[0].x);
}

#[test]
fn a_pet_without_the_flinch_clip_still_runs_and_grooms() {
    let mut cats = burning(pet("bal", FLAME + 40.0));
    let seen = watch(&mut cats, 9000);
    assert!(place(&seen, "run_right") < place(&seen, "lick_right"), "{seen:?}");
}

#[test]
fn at_the_edge_of_the_screen_it_escapes_the_other_way() {
    let mut victim = pet("hanim", 60.0);
    victim.set_features(true, true, false);
    let mut dragon = pet("ejderya", 1500.0);
    dragon.light_fire(100.0);
    let mut cats = [victim, dragon];
    watch(&mut cats, 6000);
    assert!(cats[0].x > 200.0, "x = {}", cats[0].x);
}

#[test]
fn a_distant_cat_does_not_care() {
    let mut cats = burning(pet("hanim", FLAME - 400.0));
    let seen = watch(&mut cats, 600);
    assert!(!seen.iter().any(|c| c.starts_with("shock_") || c.starts_with("run_")), "{seen:?}");
}
