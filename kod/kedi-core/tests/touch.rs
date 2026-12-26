//! A hand on a pet: the answer is on the screen in the same frame, whatever it does.
mod common;
use common::{Desk, PETS};
use kedi_core::etkilesim::{apply, Gesture, Taps};

/// Every pet, a thousand moments of its life.
#[test]
fn every_touch_is_answered_at_once() {
    let mut seen = [0u32; 4];
    for seed in 0..5 {
        let mut d = Desk::with_objects(900.0, 30, seed);
        for _ in 0..240 {
            (0..23).for_each(|_| {
                d.tick(None);
            });
            for i in 0..4 {
                let c = &mut d.cats[i];
                if c.is_hidden() || c.current_clip().is_none() {
                    continue;
                }
                seen[i] += 1;
                let (before, lift) = (c.fx().list.len(), c.lift());
                let signs = c.fx().list.iter().any(|p| p.kind.is_mood());
                c.nudge();
                let answered = c.is_nudged() && c.lift() > lift || c.fx().list.len() > before || signs;
                assert!(answered, "{} in {}", PETS[i], c.clip_name());
            }
        }
    }
    assert!(seen.iter().all(|n| *n >= 1000), "{seen:?}");
}

/// The hop alone, for who has switched the signs off, and it leaves nothing behind.
#[test]
fn the_hop_is_short_and_needs_no_signs() {
    let mut d = Desk::new(900.0, 30, 3);
    let c = d.cats.iter_mut().find(|c| !c.is_airborne() && !c.is_hidden()).unwrap();
    c.set_effects(false, false);
    let lift = c.lift();
    c.nudge();
    assert!(c.lift() > lift);
    let mut top = 0.0f32;
    for _ in 0..20 {
        c.update(16, 56.0, 844.0);
        top = top.max(c.lift() - lift);
    }
    assert!((2.0..=4.0).contains(&top), "{top}");
    assert_eq!(c.lift(), lift);
}

/// Stroking itself: at once for who sleeps or walks, within a second for the others.
#[test]
fn stroking_begins_within_a_second() {
    let (mut n, mut late) = (0, Vec::new());
    for seed in 0..40 {
        for i in 0..4 {
            let mut d = Desk::new(900.0, 30, seed);
            let c = &d.cats[i];
            let clip = c.clip_name().to_string();
            // Drawings with others, flights and falls end first.
            if c.is_hidden() || c.is_airborne() || c.is_carried() || c.current_clip().is_none_or(|k| k.scene.is_some()) {
                continue;
            }
            n += 1;
            d.cats[i].pet();
            let ms = (0..100).find(|_| {
                let there = d.cats[i].is_stroked();
                if !there {
                    d.tick(None);
                }
                there
            });
            match ms.map(|t| t * 40) {
                Some(t) if t <= 1000 => {}
                t => late.push((PETS[i], clip, t)),
            }
        }
    }
    assert!(n > 60, "{n}");
    assert!(late.is_empty(), "{} of {n}: {late:?}", late.len());
}

#[test]
fn one_tap_lets_it_sleep_two_wake_it() {
    for two in [false, true] {
        let mut d = Desk::new(900.0, 30, 1);
        d.cats[1].dene("sleep");
        for _ in 0..600 {
            d.tick(None);
            if d.cats[1].clip_name().starts_with("sleep_") {
                break;
            }
        }
        assert!(d.cats[1].clip_name().starts_with("sleep_"));
        let mut taps = Taps::default();
        let g = taps.tap(0);
        apply(&mut d.cats[1], g);
        if two {
            let g = taps.tap(200);
            assert_eq!(g, Gesture::Play);
            apply(&mut d.cats[1], g);
        }
        (0..75).for_each(|_| {
            d.tick(None);
        });
        assert_eq!(d.cats[1].is_asleep(), !two);
    }
}
