//! Warm nights beside the fire breather, the weather, the stretch at the edge and the effects of the old movements.
use kedi_core::ambient::Show;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::fx::Kind;
use kedi_core::objeler::World;
use kedi_core::ortam::Environment;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::{render_key_scene, render_scene_with};
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler").join(name).join("paketler/temel");
    let mut c = Cat::new(name, Arc::new(Pack::load(&dir).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
    c.set_features(true, true, true);
    c
}

fn at(cats: &mut [Cat], hour: u8) {
    for c in cats {
        c.set_environment(Environment { hour: Some(hour), battery_pct: None, charging: false });
    }
}

#[test]
fn at_night_they_sleep_beside_the_warm_one() {
    let mut together = [0, 0];
    for (k, hour) in [1u8, 12].into_iter().enumerate() {
        for seed in 0..12 {
            let mut c = vec![cat("ejderya", 700.0, seed), cat("refik", 300.0, seed + 10), cat("hanim", 1100.0, seed + 20)];
            at(&mut c, hour);
            c[0].request_action("sleep");
            for _ in 0..6000 {
                update_all(&mut c, 20, 0.0, 1400.0);
                if c[0].clip_name().starts_with("sleep") {
                    break;
                }
            }
            c[1].request_action("snuggle");
            c[2].request_action("snuggle");
            let mut both = false;
            for _ in 0..1500 {
                update_all(&mut c, 20, 0.0, 1400.0);
                let near = |i: usize| c[i].clip_name().starts_with("sleep") && (c[i].x - c[0].x).abs() < 130.0;
                both |= (near(1) || near(2)) && c[0].glows();
                assert!(c[0].glows() <= (hour == 1), "glows at noon");
            }
together[k] += both as u32;
        }
    }
    assert!(together[0] >= 8, "{together:?}");
}

#[test]
fn every_show_draws_something_and_ends() {
    let mut c = vec![cat("refik", 200.0, 1)];
    for show in Show::ALL {
        let mut w = World::new();
        w.ambient.request(show, 200.0);
        let blank = render_scene_with(&[], Some(&World::new()), 960, 540, 2.0, 500, 100, 0);
        let (mut drawn, mut t) = (false, 0);
        while !w.ambient.is_quiet() {
            update_all(&mut c, 40, 0.0, 480.0);
            w.air(40, 0.0, 480.0, &c);
            t += 40;
            if t % 1000 == 0 {
                drawn |= render_scene_with(&[], Some(&w), 960, 540, 2.0, 500, 100, 0) != blank;
            }
            assert!(t < 180_000, "{show:?} never ends");
        }
        assert!(drawn, "{show:?}");
        assert_eq!(w.top_px(2.0), 0);
    }
}

#[test]
fn a_quiet_sky_costs_no_pictures_and_the_switch_clears_it() {
    let c = vec![cat("refik", 200.0, 1)];
    let mut w = World::new();
    let key = |w: &World| render_key_scene(&[], Some(w), 960, 540, 2.0, 500, 100);
    let before = key(&w);
    w.air(5000, 0.0, 480.0, &c);
    assert_eq!(before, key(&w));
    w.ambient.request(Show::Rain, 200.0);
    assert_ne!(before, key(&w));
    w.ambient.set_on(false);
    assert_eq!(before, key(&w));
}

#[test]
fn the_edge_of_the_screen_is_a_place_to_stretch() {
    for (x, clip) in [(1100.0, "edge_right"), (200.0, "edge_left")] {
        let mut c = vec![cat("refik", x, 5)];
        c[0].request_scene("edge");
        let mut seen = false;
        for _ in 0..1500 {
            update_all(&mut c, 20, 56.0, 1344.0);
            if c[0].clip_name() == clip {
                seen = true;
                let wall = if clip == "edge_right" { c[0].x + 72.0 } else { c[0].x - 72.0 };
                assert!((wall - 1400.0).abs() < 4.0 || wall.abs() < 4.0, "the wall is at {wall}");
            }
        }
        assert!(seen, "{clip}");
    }
}

#[test]
fn old_movements_have_effects_too() {
    let mut c = vec![cat("refik", 300.0, 2)];
    c[0].request_action("lick");
    let mut shine = false;
    for _ in 0..500 {
        update_all(&mut c, 20, 0.0, 1000.0);
        shine |= c[0].fx().has(Kind::Shine);
    }
    assert!(shine);
}

#[test]
fn two_from_the_same_side_do_not_lie_on_each_other() {
    for seed in 0..6 {
        let mut c = vec![cat("ejderya", 700.0, seed), cat("refik", 300.0, seed + 10), cat("hanim", 200.0, seed + 20)];
        at(&mut c, 1);
        c[0].request_action("sleep");
        for _ in 0..6000 {
            update_all(&mut c, 20, 0.0, 1400.0);
            if c[0].clip_name().starts_with("sleep") {
                break;
            }
        }
        c[1].request_action("snuggle");
        c[2].request_action("snuggle");
        for _ in 0..1500 {
            update_all(&mut c, 20, 0.0, 1400.0);
            let both = [1, 2].iter().all(|i| c[*i].clip_name().starts_with("sleep_") || c[*i].clip_name().starts_with("sleep-"));
            assert!(!both || (c[1].x - c[2].x).abs() > 45.0, "seed {seed}: {} and {}", c[1].x, c[2].x);
        }
    }
}
