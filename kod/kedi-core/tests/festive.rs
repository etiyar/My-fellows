//! The festive mode: one switch, a room that is cheap while nothing moves, hats that fit, one show per year.
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::{render_key_scene, render_scene_with};
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::path::PathBuf;
use std::sync::Arc;

const PETS: [&str; 5] = ["hanim", "refik", "bal", "ejderya", "berk"];

fn pack(name: &str) -> Pack {
    Pack::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{name}/paketler/temel"))).0
}

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    Cat::new(name, Arc::new(pack(name)), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x)
}

fn room(on: bool) -> World {
    let mut w = World::new();
    w.sync(&Settings { festive: on, ambient: false, ..Settings::default() }, true, 56.0, 700.0);
    w
}

fn picture(c: &[Cat], w: &World) -> Vec<u8> {
    render_scene_with(&c.iter().collect::<Vec<_>>(), Some(w), 1512, 440, 2.0, 436, 100, 0)
}

fn key(c: &[Cat], w: &World) -> u64 {
    render_key_scene(&c.iter().collect::<Vec<_>>(), Some(w), 1512, 440, 2.0, 436, 100)
}

#[test]
fn it_is_off_by_default_and_the_switch_takes_everything_away() {
    assert!(!Settings::default().festive);
    let off = room(false);
    let mut w = room(true);
    assert_eq!(off.top_px(2.0), 0);
    assert!(w.top_px(2.0) >= 2 * 133, "the tree needs room");
    assert_ne!(picture(&[], &off), picture(&[], &w));
    w.sync(&Settings { ambient: false, ..Settings::default() }, true, 56.0, 700.0);
    assert_eq!(picture(&[], &off), picture(&[], &w));
    // A mode that hides the objects hides the room as well.
    w.sync(&Settings { festive: true, ambient: false, ..Settings::default() }, false, 56.0, 700.0);
    assert_eq!((w.top_px(2.0), key(&[], &w) == key(&[], &w)), (0, true));
}

#[test]
fn the_same_key_is_the_same_picture_and_a_still_room_is_cheap() {
    let mut w = room(true);
    let mut seen = std::collections::HashMap::new();
    let mut changes = 0;
    let mut last = 0;
    for _ in 0..500 {
        w.air(20, 56.0, 700.0, &[]);
        let k = key(&[], &w);
        changes += (k != last) as u32;
        if k != last {
            let p = picture(&[], &w);
            assert_eq!(*seen.entry(k).or_insert_with(|| p.clone()), p);
        }
        last = k;
    }
    assert!(changes <= 9, "{changes} pictures in 10 s without snowfall");
}

#[test]
fn turning_it_on_shows_something_at_once_and_midnight_only_once() {
    let mut w = World::new();
    w.festive.greet();
    let s = Settings { festive: true, ambient: false, ..Settings::default() };
    w.sync(&s, true, 56.0, 700.0);
    assert!(w.festive.celebrating());
    let run = |w: &mut World, ms: u32| (0..ms / 50).for_each(|_| w.air(50, 56.0, 700.0, &[]));
    run(&mut w, 12_000);
    assert!(!w.festive.celebrating());
    w.sync(&s, true, 56.0, 700.0);
    assert!(!w.festive.celebrating(), "only when it is turned on");
    for (y, m, d, min) in [(2026, 12, 31, 1439), (2027, 1, 2, 0), (2027, 1, 1, 600)] {
        w.festive.set_date(y, m, d, min);
        assert!(!w.festive.celebrating(), "{y}-{m}-{d} {min}");
    }
    w.festive.set_date(2027, 1, 1, 0);
    assert!(w.festive.celebrating());
    let calm = w.top_px(2.0);
    run(&mut w, 100_000);
    w.festive.set_date(2027, 1, 1, 2);
    assert!(!w.festive.celebrating(), "once a year");
    assert!(w.top_px(2.0) < calm, "the sky is given back");
    let mut off = room(false);
    off.festive.set_date(2027, 1, 1, 0);
    assert!(!off.festive.celebrating());
}

#[test]
fn every_pet_wears_the_hat_sitting_asleep_and_on_its_way() {
    for name in PETS {
        let p = pack(name);
        let hat = p.hat.as_ref().unwrap_or_else(|| panic!("{name} has no hat"));
        for need in ["sit_breath", "sit_blink", "sleep_right", "sleep_left"] {
            assert!(hat.clips.contains_key(need), "{name}: {need}");
        }
        for (clip, at) in &hat.clips {
            let c = p.get(clip).unwrap_or_else(|| panic!("{name}: no clip {clip}"));
            assert_eq!(at.len(), c.frame_count as usize, "{name}: {clip}");
            for (i, [dx, up]) in at.iter().enumerate().filter(|a| a.1[1] >= 0.0) {
                // The hat covers a part of the head: its lower half lies over drawn pixels.
                let (x, y) = (c.frame_w as f32 / 2.0 + dx, c.ground_y as f32 - up);
                let (half, high) = (18.0 * hat.size, 14.0 * hat.size);
                let on = (0..c.frame_w)
                    .flat_map(|px| (0..c.frame_h).map(move |py| (px, py)))
                    .filter(|&(px, py)| (px as f32 - x).abs() < half && py as f32 <= y && py as f32 > y - high && c.pixel(i as u32, px, py)[3] > 0)
                    .count() as f32;
                assert!(on > 0.3 * 2.0 * half * high, "{name}: the hat of {clip} {i} hangs in the air");
            }
        }
        // On the screen: it drops on after a moment and stays on when the pet walks off.
        let mut w = room(true);
        let mut c = vec![cat(name, 300.0, 2)];
        let red = |c: &[Cat], w: &World| {
            let (with, without) = (picture(c, w), {
                let mut plain = w.clone();
                plain.festive = Default::default();
                plain.festive.set_on(true, 56.0, 700.0);
                picture(c, &plain)
            });
            with.chunks(4).zip(without.chunks(4)).enumerate().filter(|(i, (a, b))| a != b && i % 1512 < 1100 && a[2] > 180 && a[1] < 90).count()
        };
        for _ in 0..60 {
            update_all(&mut c, 20, 56.0, 700.0);
            w.air(20, 56.0, 700.0, &c);
        }
        assert!(c[0].clip_name().starts_with("sit") && red(&c, &w) > 100, "{name}: {} px of red", red(&c, &w));
        c[0].request_action("walk");
        for _ in 0..3000 {
            update_all(&mut c, 20, 56.0, 700.0);
            w.air(20, 56.0, 700.0, &c);
            assert!(red(&c, &w) > 60, "{name}: no hat in {} {}", c[0].clip_name(), c[0].frame_index());
            if c[0].clip_name().starts_with("walk") && c[0].frame_index() > 3 {
                break;
            }
        }
        assert!(c[0].clip_name().starts_with("walk"), "{name}");
    }
}

/// Snow pixels on the lowest rows between two places (game px).
fn snow_between(w: &World, a: u32, b: u32) -> usize {
    let p = picture(&[], w);
    (a * 2..b * 2).filter(|x| (430..436).any(|y| p[((y * 1512 + x) * 4) as usize..][..3].iter().all(|v| *v > 195))).count()
}

#[test]
fn fire_melts_the_snow_and_new_snow_covers_it() {
    for action in ["fire", "strafe"] {
        let mut w = room(true);
        let mut c = vec![cat("ejderya", 300.0, 4)];
        c[0].set_max_alt(130.0);
        let full = snow_between(&w, 0, 600);
        c[0].set_snow(true);
        c[0].request_action(action);
        let (mut least, mut seen) = (full, std::collections::HashMap::new());
        for n in 0..3000 {
            update_all(&mut c, 20, 56.0, 700.0);
            w.air(20, 56.0, 700.0, &c);
            if n % 10 == 0 {
                least = least.min(snow_between(&w, 0, 600));
                let p = picture(&[], &w);
                assert_eq!(*seen.entry(key(&[], &w)).or_insert_with(|| p.clone()), p);
            }
            if n > 700 {
                c[0].set_active(false);
            }
        }
        assert!(least + 50 < full, "{action}: {least} of {full} px of snow");
        assert_eq!(snow_between(&w, 0, 600), full, "{action}: covered again");
    }
}

#[test]
fn the_button_starts_the_party_on_any_day_and_it_ends_by_itself() {
    for ((y, m), number) in [((2026, 12), 2027), ((2027, 1), 2027)] {
        let mut w = room(true);
        w.festive.set_date(y, m, 5, 900);
        assert!(!w.festive.celebrating());
        w.festive.celebrate();
        assert_eq!(w.festive.year_shown(), Some(number));
        (0..620).for_each(|_| w.air(50, 56.0, 700.0, &[]));
        assert!(!w.festive.celebrating());
        w.festive.celebrate();
        assert!(w.festive.celebrating(), "as often as you like");
    }
    let mut off = room(false);
    off.festive.celebrate();
    assert!(!off.festive.celebrating());
}

#[test]
fn the_fire_breather_warms_its_place_and_sleeps_in_it() {
    let mut w = room(true);
    let mut c = vec![cat("ejderya", 380.0, 4)];
    let full = snow_between(&w, 100, 600);
    c[0].request_action("warmbed");
    let (mut sides, mut slept, mut before) = (std::collections::BTreeSet::new(), false, String::new());
    for _ in 0..4000 {
        c[0].set_snow(true);
        update_all(&mut c, 20, 56.0, 700.0);
        w.air(20, 56.0, 700.0, &c);
        let clip = c[0].clip_name().to_string();
        if clip.starts_with("warmbed") {
            sides.insert(clip.clone());
        }
        if clip.starts_with("sleep_") && !slept {
            slept = true;
            assert!(before.starts_with("beddown"), "falls asleep after {before}");
            assert!(snow_between(&w, 100, 600) + 120 < full, "the snow is still there");
            // The place stays free while the snow around it comes back.
            for _ in 0..1000 {
                update_all(&mut c, 20, 56.0, 700.0);
                w.air(20, 56.0, 700.0, &c);
                if !c[0].clip_name().starts_with("sleep") {
                    break;
                }
                assert!(snow_between(&w, 370, 390) < 5);
            }
        }
        before = clip;
    }
    assert!(slept && sides.len() == 2, "{sides:?}");
    assert_eq!(snow_between(&w, 100, 600), full, "in the end the snow is back");
}

#[test]
fn it_warms_the_floor_only_sometimes_and_only_on_snow() {
    let warm = |snow: bool| {
        (1..60)
            .filter(|seed| {
                let mut c = vec![cat("ejderya", 380.0, *seed)];
                c[0].set_snow(snow);
                c[0].request_action("sleep");
                (0..200).any(|_| {
                    update_all(&mut c, 20, 56.0, 700.0);
                    c[0].clip_name().starts_with("warmbed")
                })
            })
            .count()
    };
    assert_eq!(warm(false), 0);
    assert!((8..36).contains(&warm(true)), "{} of 59", warm(true));
}

#[test]
fn the_snow_melts_where_and_when_the_fire_touches_it() {
    for seed in 0..6 {
        let mut w = room(true);
        let mut c = vec![cat("ejderya", 300.0, seed)];
        c[0].set_snow(true);
        c[0].request_action("fire");
        let full = snow_between(&w, 0, 600);
        let mut hit: Option<(u32, f32, f32)> = None;
        for n in 0..900 {
            update_all(&mut c, 20, 56.0, 700.0);
            w.air(20, 56.0, 700.0, &c);
            assert!(!c[0].clip_name().starts_with("breath"), "with snow on the floor it blows down");
            if let Some((x, half)) = c[0].burning_floor() {
                assert!((40.0..130.0).contains(&(x - c[0].x).abs()) && half < 60.0);
                hit.get_or_insert((n, x, half));
            }
            match hit {
                None => assert_eq!(snow_between(&w, 0, 600), full, "nothing melts before the fire is there"),
                Some((t, x, half)) if n == t + 45 => {
                    let (a, b) = ((x - half * 0.6) as u32, (x + half * 0.6) as u32);
                    assert!(snow_between(&w, a, b) < 6, "the floor under the fire is bare");
                    break;
                }
                _ => {}
            }
        }
        assert!(hit.is_some(), "seed {seed}");
    }
    // Without snow it is the old, playful flame.
    let mut c = vec![cat("ejderya", 300.0, 1)];
    c[0].request_action("fire");
    assert!((0..300).any(|_| {
        update_all(&mut c, 20, 56.0, 700.0);
        c[0].clip_name().starts_with("breath")
    }));
}

/// The hat stays on the head: whoever has a place for it when it sits has one in everything it does alone, picture by picture.
#[test]
fn the_hat_has_a_place_in_every_movement() {
    // Upside down, a hat falls off. In a drawing with two pets there is no place for it.
    let off = ["roll", "bellyroll", "tumble", "rideroll", "rollout", "tailchase", "drop"];
    let common = ["walk", "run", "turn", "stand", "lie", "sleepin", "sleep", "eat", "drink", "yawn", "stretch", "lick", "tail", "ear", "fly", "takeoff", "land", "held", "lift", "about", "breath", "swat", "pounce", "stalk"];
    for pet in ["hanim", "refik", "bal", "ejderya", "berk"] {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{pet}/paketler/temel"));
        let p = kedi_core::pack::Pack::load(&dir).0;
        let hat = p.hat.as_ref().unwrap();
        for (name, clip) in &p.clips {
            let root = name.trim_end_matches("_right").trim_end_matches("_left");
            if off.contains(&root) || !common.contains(&root) {
                continue;
            }
            let at = hat.clips.get(name).unwrap_or_else(|| panic!("{pet} {name}: no hat"));
            let drawn = clip.frame_count as usize;
            assert!(at.len() == drawn || at.len() == 1 || name.starts_with("sleep"), "{pet} {name}: {} places for {drawn} pictures", at.len());
        }
    }
}
