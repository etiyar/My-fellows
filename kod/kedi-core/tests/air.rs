//! Parachute, ride on the back of a flying pet, and the welcome on the floor.
use kedi_core::behavior::{update_all, Cat};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler").join(name).join("paketler/temel");
    let mut c = Cat::new(name, Arc::new(Pack::load(&dir).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
    c.set_max_alt(230.0);
    c
}

/// Runs until `f` says stop, at most `secs`. Returns whether it did.
fn until(c: &mut [Cat], secs: u32, mut f: impl FnMut(&[Cat]) -> bool) -> bool {
    (0..secs * 50).any(|_| {
        update_all(c, 20, 0.0, 1400.0);
        f(c)
    })
}

fn riding() -> Vec<Cat> {
    let mut c = vec![cat("ejderya", 200.0, 1), cat("refik", 170.0, 2)];
    c[0].request_scene("mount");
    assert!(until(&mut c, 12, |c| c[0].clip_name().starts_with("ridefly") && c[0].alt() > 150.0), "{}", c[0].clip_name());
    assert!(c[1].is_hidden());
    c
}

#[test]
fn the_test_menu_starts_a_ride() {
    let mut c = vec![cat("ejderya", 200.0, 1), cat("refik", 170.0, 2)];
    until(&mut c, 2, |_| false);
    c[0].try_action("ride");
    assert!(until(&mut c, 20, |c| c[0].clip_name().starts_with("ridefly")), "{}", c[0].clip_name());
}

#[test]
fn a_ride_ends_with_a_parachute() {
    let mut c = riding();
    assert!(until(&mut c, 12, |c| !c[1].is_hidden()));
    assert!(c[1].chute().is_some() && c[1].alt() > 60.0, "alt {}", c[1].alt());
    let (mut t, mut fastest, mut last) = (0, 0.0f32, c[1].alt());
    assert!(until(&mut c, 10, |c| {
        t += 20;
        fastest = fastest.max((last - c[1].alt()) * 50.0);
        last = c[1].alt();
        c[1].clip_name().starts_with("landing") || c[1].clip_name().starts_with("pounce")
    }));
    assert!(t > 900, "on the floor after {t} ms, fastest {fastest}");
    assert!(until(&mut c, 20, |c| c[1].clip_name().starts_with("sit")));
    assert!(until(&mut c, 20, |c| c[1].chute().is_none()));
    assert!(until(&mut c, 20, |c| c[0].clip_name().starts_with("sit") && c[0].alt() == 0.0));
}

#[test]
fn whatever_ends_the_ride_the_guest_comes_down() {
    for how in ["off", "grab", "scenes", "gone"] {
        let mut c = riding();
        match how {
            "off" => c[0].set_active(false),
            "grab" => {
                let x = c[0].x;
                c[0].grab(x, 200.0);
            }
            "scenes" => c.iter_mut().for_each(|c| c.set_scenes(false)),
            _ => {
                c.remove(0);
            }
        }
        let j = c.len() - 1;
        // With the scenes switched off the ride still ends the drawn way.
        assert!(until(&mut c, if how == "scenes" { 15 } else { 1 }, |c| !c[j].is_hidden()), "{how}");
        assert!(c[j].alt() > 60.0, "{how}: {}", c[j].alt());
        assert!(until(&mut c, 20, |c| c[j].alt() == 0.0 && c[j].clip_name().starts_with("sit")), "{how}: {}", c[j].clip_name());
        if how != "off" && how != "gone" && how != "grab" {
            assert!(until(&mut c, 40, |c| c[0].alt() == 0.0 && !c[0].is_carried()), "{how}: the carrier stays up");
        }
    }
}

#[test]
fn a_friend_welcomes_the_one_that_came_down() {
    let mut c = vec![cat("refik", 500.0, 3), cat("bal", 900.0, 4)];
    let mut met = false;
    for _ in 0..8 {
        c[0].grab(500.0, 60.0);
        for _ in 0..80 {
            c[0].drag_to(500.0, 330.0);
            update_all(&mut c, 20, 0.0, 1400.0);
        }
        c[0].let_go();
        if c[0].chute().is_none() {
            until(&mut c, 8, |_| false);
            continue;
        }
        met |= until(&mut c, 25, |c| c[1].clip_name().starts_with("welcome"));
        if met {
            break;
        }
    }
    assert!(met);
}

#[test]
fn the_winged_need_no_parachute_and_low_falls_neither() {
    for (who, h) in [("ejderya", 330.0), ("refik", 120.0)] {
        for seed in 0..6 {
            let mut c = vec![cat(who, 500.0, seed)];
            c[0].grab(500.0, 60.0);
            for _ in 0..80 {
                c[0].drag_to(500.0, h);
                update_all(&mut c, 20, 0.0, 1400.0);
            }
            c[0].let_go();
            assert!(c[0].chute().is_none(), "{who}");
        }
    }
}

#[test]
fn switching_off_in_the_air_leaves_nothing_behind() {
    for who in ["rider", "chute"] {
        let mut c = riding();
        if who == "chute" {
            assert!(until(&mut c, 12, |c| c[1].chute().is_some()));
            until(&mut c, 1, |_| false);
        }
        c[1].set_active(false);
        until(&mut c, 2, |_| false);
        c[1].set_active(true);
        assert!(!c[1].is_hidden() && c[1].chute().is_none() && c[1].tilt().is_none() && c[1].alt() == 0.0, "{who}");
        assert!(!c[1].clip_name().is_empty());
        assert!(until(&mut c, 20, |c| c.iter().all(|c| !c.needs_full_height() && c.alt() == 0.0)), "{who}");
    }
}

#[test]
fn a_guest_that_leaves_before_the_start_is_not_drawn_on_the_back() {
    let mut c = vec![cat("ejderya", 200.0, 1), cat("refik", 170.0, 2)];
    c[0].request_scene("mount");
    assert!(until(&mut c, 12, |c| c[1].clip_name().starts_with("stand")));
    c[1].grab(170.0, 60.0);
    assert!(!until(&mut c, 6, |c| c[0].clip_name().starts_with("ride") || c[0].clip_name().starts_with("mount")));
    assert!(until(&mut c, 20, |c| c[0].clip_name().starts_with("sit")));
}

#[test]
fn a_smaller_flight_area_ends_the_ride_without_a_jump() {
    for area in [0.0, 60.0] {
        let mut c = riding();
        c[0].set_max_alt(area);
        let mut last = c[0].alt();
        assert!(until(&mut c, 20, |c| {
            assert!((last - c[0].alt()).abs() < 25.0, "{last} to {}", c[0].alt());
            last = c[0].alt();
            c[0].alt() == 0.0
        }));
    }
}

#[test]
fn a_repeated_switch_does_not_freeze_a_waiting_host() {
    let mut c = vec![cat("ejderya", 200.0, 1), cat("refik", 170.0, 2)];
    c[0].request_scene("mount");
    let mut flew = false;
    for _ in 0..3000 {
        c[0].set_active(true);
        c[1].set_active(true);
        update_all(&mut c, 20, 0.0, 1400.0);
        flew |= c[0].clip_name().starts_with("ridefly");
    }
    assert!(flew);
}

#[test]
fn small_pets_have_parachutes_too() {
    let mut c = vec![cat("ejderya", 200.0, 1), cat("refik", 180.0, 2)];
    c.iter_mut().for_each(|c| c.set_size_ratio(0.5));
    c[0].request_scene("mount");
    assert!(until(&mut c, 40, |c| c[1].chute().is_some()));
}

#[test]
fn a_second_drop_leaves_the_first_canopy_in_the_air() {
    // Not every drop opens a parachute, so several pets try.
    let mut most = 0;
    for seed in 0..12 {
        let mut c = vec![cat("refik", 400.0 + seed as f32, seed)];
        until(&mut c, 1, |_| false);
        for _ in 0..2 {
            c[0].grab(400.0, 90.0);
            for up in 0..30 {
                c[0].drag_to(400.0, 90.0 + up as f32 * 13.0);
                update_all(&mut c, 20, 0.0, 1400.0);
            }
            c[0].let_go();
            until(&mut c, 1, |c| {
                most = most.max(c[0].chutes().count());
                false
            });
        }
        assert!(until(&mut c, 30, |c| c[0].chutes().count() == 0));
    }
    assert_eq!(most, 2);
}
