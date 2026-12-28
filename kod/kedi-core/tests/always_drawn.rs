//! A pet that is on the screen is always drawn: by itself, or in the drawing of the pet it plays with.
mod common;
use common::{packs, Desk, PETS};
use kedi_core::behavior::together::offers;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::dene::Tryout;
use kedi_core::pack::Pack;
use kedi_core::panel::CatInfo;
use kedi_core::rng::Rng;
use kedi_core::settings::CatSettings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

/// Who is on the screen and nowhere to be seen.
fn vanished(d: &Desk) -> Option<usize> {
    (0..d.cats.len()).find(|&i| {
        let c = &d.cats[i];
        let half = c.sit_w() as f32 / 2.0 * c.size_ratio();
        let on_screen = c.is_active() && c.x + half > 0.0 && c.x - half < d.hi + 56.0;
        let by_host = || d.cats.iter().any(|h| h.name != c.name && h.is_active() && h.current_clip().is_some() && h.scene_guests().contains(&c.name));
        on_screen && c.current_clip().is_none() && !by_host()
    })
}

/// Presses one button and watches everybody until it is over.
fn watch(width: f32, size: u8, seed: u64, what: &str, press: &dyn Fn(&mut Tryout, &mut Desk)) -> Option<String> {
    let mut d = Desk::with_objects(width, size, seed);
    let mut t = Tryout::default();
    press(&mut t, &mut d);
    let mut after = 0;
    for n in 0..1500 {
        d.try_tick(&mut t);
        if let Some(i) = vanished(&d) {
            return Some(format!("{what}, width {width}, size {size}, seed {seed}: {} is gone after {:.2} s", PETS[i], n as f32 * 0.04));
        }
        after += !t.is_busy() as u32;
        if after > 100 {
            break;
        }
    }
    None
}

fn every_button(width: f32, size: u8) {
    let mut bad = Vec::new();
    for (i, pet) in PETS.iter().enumerate() {
        for seed in 1..=3 {
            for o in offers(&packs()[i]) {
                let press = |t: &mut Tryout, d: &mut Desk| t.ask_scene(&o.root, Some(pet.to_string()), &mut d.ball);
                bad.extend(watch(width, size, seed, &format!("together {pet} {}", o.root), &press));
            }
            for (_, a) in CatInfo::from_pack(pet, pet, &packs()[i]).tests {
                if a != "weather" {
                    bad.extend(watch(width, size, seed, &format!("{pet} {a}"), &|t, d| t.ask(&[(i, a)], &mut d.ball)));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} times somebody vanished: {bad:#?}", bad.len());
}

#[test]
fn nobody_vanishes_full_hd() {
    every_button(640.0, 30);
}

#[test]
fn nobody_vanishes_full_hd_small() {
    every_button(640.0, 10);
}

#[test]
fn nobody_vanishes_at_100_percent() {
    every_button(1920.0, 30);
}

#[test]
fn nobody_vanishes_narrow() {
    every_button(455.0, 30);
}

#[test]
fn nobody_vanishes_narrow_small() {
    every_button(455.0, 10);
}

/// A pack may have its sitting clips for one side only, or none without a side.
#[test]
fn a_sitting_clip_for_one_side_is_enough() {
    let full = &packs()[0];
    for keep in ["left", "right"] {
        let mut p = Pack::default();
        p.clips = full.clips.clone();
        for name in ["sit_breath", "sit_blink"] {
            let clip = p.clips.remove(name).expect(name);
            p.clips.insert(format!("{name}_{keep}"), clip);
        }
        let new = |x: f32| Cat::new("a", Arc::new(p.clone()), Params::from_temperament(&Temperament::dengeli()), Rng::new(3), x);
        let mut cats = vec![new(200.0)];
        assert!(cats[0].current_clip().is_some(), "only {keep}: after the start");
        for a in ["walk", "yawn", "stretch", "walk"] {
            cats[0].try_action(a);
            assert!(cats[0].current_clip().is_some(), "only {keep}: {a}");
            for _ in 0..200 {
                update_all(&mut cats, 40, 56.0, 584.0);
                assert!(cats[0].current_clip().is_some(), "only {keep}: during {a}");
            }
        }
        // Switched off and on again.
        for on in [false, true] {
            cats[0].apply_settings(&CatSettings { enabled: on, ..CatSettings::default() });
        }
        assert!(cats[0].current_clip().is_some(), "only {keep}: switched on again");
    }
}
