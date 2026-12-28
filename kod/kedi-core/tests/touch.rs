//! A hand on a pet: the answer is on the screen in the same frame, whatever it does.
mod common;
use common::{Desk, PETS};
use kedi_core::etkilesim::{apply, is_near, Button, Gesture, Taps};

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
            // Drawings with others, flights and falls end first, and nobody is stroked beside a fire.
            if d.cats.iter().any(|o| o.yangin().yaniyor()) || c.is_hidden() || c.is_airborne() || c.is_carried() || clip.starts_with("pounce") || c.current_clip().is_none_or(|k| k.scene.is_some()) {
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

/// The loop looks every 50 ms, the click is over after 10: it counts once, and one that the system shows too is not counted twice.
#[test]
fn a_short_click_is_not_lost_and_not_doubled() {
    let clicks = |turns: &[(&[bool], bool)]| {
        let (mut b, mut was, mut n) = (Button::default(), false, 0);
        for (messages, system) in turns {
            messages.iter().for_each(|m| b.report(*m));
            let down = b.look(*system);
            n += (was && !down) as u32;
            was = down;
        }
        (n, b.is_waiting() || was)
    };
    let quick: &[bool] = &[true, false];
    assert_eq!(clicks(&[(&[], false), (quick, false), (&[], false), (&[], false)]), (1, false), "short");
    assert_eq!(clicks(&[(&[true, false, true, false], false), (&[], false), (&[], false), (&[], false)]), (2, false), "double");
    assert_eq!(clicks(&[(&[true], true), (&[], true), (&[], true), (&[false], false), (&[], false)]), (1, false), "long");
    assert_eq!(clicks(&[(&[], true), (quick, false), (&[], false), (&[], false)]), (1, false), "seen before the message came");
    assert_eq!(clicks(&[(&[true], true), (&[], true), (&[], false), (&[], false)]), (1, false), "let go over another program");
}

#[test]
fn near_is_around_the_pet_and_nowhere_else() {
    let d = Desk::new(900.0, 30, 2);
    let c = d.cats.iter().find(|c| !c.is_airborne() && !c.is_hidden()).unwrap();
    assert!(is_near(&d.cats, c.x + 40.0, 30.0));
    assert!(!is_near(&d.cats, c.x, 700.0));
    assert!(!is_near(&d.cats, 5000.0, 30.0));
}

/// Nobody is stroked with a paw in the air: the cats rise into their first step, the others have a real stand.
#[test]
fn who_is_stroked_on_its_feet_stands_firmly() {
    for (i, clip) in [(0, "walk_"), (1, "walk_"), (2, "stand_"), (3, "stand_")] {
        let mut d = Desk::new(900.0, 30, 4);
        d.cats[i].dene("walk");
        for _ in 0..200 {
            d.tick(None);
            if d.cats[i].clip_name().starts_with("walk_") {
                break;
            }
        }
        d.cats[i].pet();
        let c = &d.cats[i];
        assert!(c.is_stroked() && c.clip_name().starts_with(clip), "{}: {}", PETS[i], c.clip_name());
        assert!(clip == "stand_" || c.current_clip().unwrap().footing(c.frame_index()) >= 20, "{}", PETS[i]);
    }
}

fn until(d: &mut Desk, i: usize, clip: &str) -> bool {
    (0..700).any(|_| {
        d.tick(None);
        d.cats[i].clip_name().starts_with(clip)
    })
}

/// It lies down and counts as asleep already: two taps must still keep it awake.
#[test]
fn two_taps_also_wake_who_is_only_lying_down() {
    for seed in 0..8 {
        let mut d = Desk::new(900.0, 30, seed);
        d.cats[1].dene("sleep");
        assert!(until(&mut d, 1, "lie_"), "seed {seed}");
        let mut taps = Taps::default();
        for t in [0, 200] {
            let g = taps.tap(t);
            apply(&mut d.cats[1], g);
        }
        (0..125).for_each(|_| {
            d.tick(None);
        });
        assert!(!d.cats[1].is_asleep(), "seed {seed}: {}", d.cats[1].clip_name());
    }
}

/// On the way to its bed it stops for a hand like on every other way, and then goes to sleep.
#[test]
fn who_walks_to_its_bed_stops_too() {
    let mut tried = 0;
    for seed in 0..12 {
        let mut d = Desk::with_objects(900.0, 30, seed);
        d.cats[0].dene("bed");
        if !until(&mut d, 0, "walk_") || !d.cats[0].is_asleep() {
            continue;
        }
        tried += 1;
        d.cats[0].pet();
        let x = d.cats[0].x;
        (0..20).for_each(|_| {
            d.tick(None);
        });
        assert_eq!(d.cats[0].x, x, "seed {seed}");
        assert!(d.cats[0].is_stroked());
    }
    assert!(tried > 3, "{tried}");
}

/// Called away or annoyed while it stands to be stroked: nothing of the stroking stays behind.
#[test]
fn a_stop_leaves_nothing_behind() {
    for annoyed in [false, true] {
        let mut d = Desk::new(900.0, 30, 4);
        d.cats[1].dene("walk");
        assert!(until(&mut d, 1, "walk_"));
        d.cats[1].pet();
        assert!(d.cats[1].is_stroked());
        if annoyed {
            d.cats[1].annoy(8000);
            d.tick(None);
            d.tick(None);
            assert!(!d.cats[1].is_stroked() && d.cats[1].clip_name().starts_with("walk_"));
        } else {
            d.cats[1].dene("yawn");
            d.cats[1].pet();
            d.tick(None);
            assert!(!d.cats[1].clip_name().is_empty());
            assert!((0..50).any(|_| {
                d.tick(None);
                d.cats[1].is_stroked()
            }));
        }
    }
}
