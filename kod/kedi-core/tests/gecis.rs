//! Ateş geçişi: karakter yere konmadan alçalır, alevler yerde kalır, sonra söner.
use kedi_core::behavior::Cat;
use kedi_core::gecis;
use kedi_core::pack::{Facing, Pack};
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

fn hanim(x: f32) -> Cat {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/hanim/paketler/temel");
    let params = Params::from_temperament(&Temperament::dengeli());
    Cat::new("hanim", Arc::new(Pack::load(&dir).0), params, Rng::new(7), x)
}

/// Clip name prefixes in the order they first appear.
fn story(cats: &mut [Cat], i: usize, frames: u32) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..frames {
        kedi_core::behavior::update_all(cats, 30, 0.0, 900.0);
        let k = cats[i].clip_name().split('_').next().unwrap_or("").to_string();
        if !seen.contains(&k) {
            seen.push(k);
        }
    }
    seen
}

fn order(seen: &[String], names: &[&str]) -> bool {
    let at: Vec<Option<usize>> = names.iter().map(|n| seen.iter().position(|s| s == n)).collect();
    at.iter().all(Option::is_some) && at.windows(2).all(|w| w[0] < w[1])
}

#[test]
fn a_singed_pet_starts_runs_away_and_licks_over_there() {
    let mut cats = [hanim(450.0)];
    cats[0].singe(430.0);
    let seen = story(&mut cats, 0, 500);
    assert!(order(&seen, &["shock", "run", "lick"]), "{seen:?}");
    assert!(cats[0].x > 600.0, "x={}", cats[0].x);
}

#[test]
fn the_dragon_fire_reaches_a_pet_on_the_ground() {
    let mut burned = 0;
    for seed in 1..8 {
        let mut cats = [ejder(seed), hanim(450.0)];
        cats[0].dene("strafe");
        let mut hit = false;
        for _ in 0..2000 {
            kedi_core::behavior::update_all(&mut cats, 30, 0.0, 900.0);
            // Keep her in the path until the fire gets there.
            let x = cats[1].x;
            let near = cats[0].yangin().yamalar.iter().any(|y| (y.x - x).abs() < 60.0);
            if !hit && !near && cats[0].ates_akisi().is_some() {
                cats[1].x = cats[0].x + if cats[0].facing() == Facing::Right { 90.0 } else { -90.0 };
            }
            if cats[1].clip_name().starts_with("shock") {
                hit = true;
                break;
            }
        }
        burned += hit as u32;
        assert!(cats[0].clip_name().starts_with("shock") == false, "the dragon does not react to fire");
    }
    assert!(burned >= 4, "{burned}");
}
