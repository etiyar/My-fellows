//! A character near flames on the ground flinches, runs off (in panic, if it has the drawings) and grooms at a distance.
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
    assert!(place(&seen, "shock_") < place(&seen, "panic_left"), "{seen:?}");
    assert!(place(&seen, "panic_left") < place(&seen, "lick_left"), "{seen:?}");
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
    assert!(!seen.iter().any(|c| ["shock_", "run_", "panic_"].iter().any(|p| c.starts_with(p))), "{seen:?}");
}

#[test]
fn it_does_not_stay_in_fire_that_spreads_to_where_it_fled() {
    let mut cats = burning(pet("hanim", FLAME - 40.0));
    watch(&mut cats, 3500);
    let rest = cats[0].x;
    cats[1].light_fire(rest);
    watch(&mut cats, 4000);
    assert!((cats[0].x - rest).abs() > 100.0, "still at {} with a flame at {rest}", cats[0].x);
}

#[test]
fn it_runs_past_no_other_flame_to_rest() {
    let mut cats = burning(pet("hanim", FLAME - 40.0));
    cats[1].light_fire(FLAME - 300.0);
    watch(&mut cats, 2000);
    let target = cats[0].dest_x();
    assert!((target - FLAME).abs() >= 110.0 && (target - (FLAME - 300.0)).abs() >= 110.0, "rests at {target}");
}

#[test]
fn a_sitting_cat_is_off_within_two_seconds() {
    let mut cats = burning(pet("hanim", FLAME - 40.0));
    let seen = watch(&mut cats, 2200);
    assert!(seen.iter().any(|c| c.starts_with("panic_")), "{seen:?}");
}

#[test]
fn moving_the_origin_does_not_turn_a_walk_around() {
    for seed in 0..20 {
        let mut c = [pet("hanim", 300.0 + seed as f32)];
        c[0].request_action("walk");
        let mut last = c[0].x;
        for _ in 0..100 {
            update_all(&mut c, 50, 56.0, 1900.0);
            if c[0].clip_name().starts_with("walk_") && c[0].x != last {
                break;
            }
            last = c[0].x;
        }
        let left = c[0].clip_name() == "walk_left";
        c[0].shift_x(700.0);
        let from = c[0].x;
        update_all(&mut c, 200, 56.0, 1900.0);
        assert!(if left { c[0].x <= from } else { c[0].x >= from }, "seed {seed}: {from} -> {}", c[0].x);
    }
}
