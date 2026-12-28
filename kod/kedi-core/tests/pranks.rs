//! The toy rocket, the red button and the duel, with the real packs.
use kedi_core::behavior::together::{Status, Together};
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::{Arc, OnceLock};

const PETS: [&str; 4] = ["refik", "hanim", "ejderya", "bal"];

fn cats(seed: u64, size: f32) -> Vec<Cat> {
    static P: OnceLock<Vec<Arc<Pack>>> = OnceLock::new();
    let packs = P.get_or_init(|| PETS.iter().map(|p| Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{p}/paketler/temel"))).0)).collect());
    let mut r = Rng::new(seed);
    PETS.iter()
        .zip(packs)
        .enumerate()
        .map(|(i, (n, p))| {
            let mut c = Cat::new(n, p.clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed * 40 + i as u64), 60.0 + r.next_f32() * 520.0);
            c.set_max_alt(200.0);
            c.set_size_ratio(size);
            c.set_effects(true, true);
            c
        })
        .collect()
}

/// Plays the scene and then lives on for `secs`; `see` looks at every tick.
fn play(c: &mut [Cat], root: &str, secs: u32, mut see: impl FnMut(&[Cat])) {
    let mut w = World::new();
    let mut show = Some(Together::new(c, root, None, 56.0, 584.0).unwrap());
    let mut left = secs * 50;
    while left > 0 {
        if let Some(s) = show.as_mut() {
            match s.tick(c, &mut w, &mut None, 20, 56.0, 584.0) {
                Status::Over => show = None,
                Status::Failed(r) => panic!("{root}: {r:?}"),
                _ => {}
            }
        } else {
            left -= 1;
        }
        update_all(c, 20, 56.0, 584.0);
        see(c);
    }
}

#[test]
fn the_rocket_is_blown_up_or_hits_and_both_go_on_as_they_should() {
    let (mut hit, mut chased, mut n) = (0, 0, 0);
    for size in [1.0, 0.4] {
        for seed in 1..=15 {
            let mut c = cats(seed, size);
            let (mut flew, mut bang, mut flag, mut fire, mut panic) = (false, false, false, false, false);
            play(&mut c, "aim", 45, |c| {
                flew |= c[0].sky().rocket.is_some();
                bang |= !c[0].sky().bangs.is_empty();
                flag |= c[2].clip_name().starts_with("flag");
                fire |= c[2].clip_name().starts_with("dive");
                panic |= c[0].clip_name().starts_with("panic");
            });
            assert!(flew && bang, "size {size} seed {seed}: flew {flew}, bang {bang}");
            assert!(c[0].sky().is_empty() && !c[0].needs_full_height(), "size {size} seed {seed}: something stays in the air");
            assert!(flag || fire, "size {size} seed {seed}: neither flag nor chase");
            n += 1;
            hit += flag as u32;
            chased += (fire && panic) as u32;
        }
    }
    println!("{hit} hits, {chased} chases of {n}");
    assert!(hit >= n / 5 && chased >= n / 4 && hit + chased >= n * 9 / 10, "{hit} hits, {chased} chases of {n}");
}

#[test]
fn the_red_button_brings_parcels_that_somebody_opens() {
    use kedi_core::props::Pic;
    for seed in 1..=10 {
        let mut c = cats(seed, 1.0);
        let (mut jets, mut parcel, mut gift, mut parachute) = (false, false, false, false);
        play(&mut c, "button", 90, |c| {
            jets |= !c[0].sky().jets.is_empty();
            let seen = |of: &[Pic]| c.iter().any(|c| c.sky().props.iter().any(|p| of.contains(&p.pic)));
            parcel |= seen(&[Pic::Parcel, Pic::Carton]);
            parachute |= seen(&[Pic::Canopy]);
            gift |= seen(&[Pic::Fish, Pic::Mouse, Pic::Bone, Pic::Stick, Pic::Corn, Pic::Chili, Pic::HeadBox, Pic::Carton]);
        });
        assert!(jets && parcel && parachute && gift, "seed {seed}: jets {jets}, parcel {parcel}, parachute {parachute}, gift {gift}");
        assert!(c[0].sky().is_empty() && c.iter().all(|c| c.soot() == 0), "seed {seed}");
    }
}

#[test]
fn the_duel_lasts_long_enough() {
    let mut c = cats(4, 1.0);
    let mut ms = 0;
    play(&mut c, "duel", 25, |c| ms += 20 * c[1].clip_name().starts_with("duel") as u32);
    assert!((10_000..=20_000).contains(&ms), "{ms}");
}

#[test]
fn a_prank_survives_the_hand_and_the_switch() {
    for what in 0..3 {
        for when in [150, 400, 600] {
            let mut c = cats(7, 1.0);
            let mut n = 0;
            let mut w = World::new();
            let mut s = Together::new(&mut c, "aim", None, 56.0, 584.0).unwrap();
            for _ in 0..4000 {
                if c[0].clip_name().starts_with("aim") || n > 0 {
                    n += 1;
                }
                if n == 0 {
                    s.tick(&mut c, &mut w, &mut None, 20, 56.0, 584.0);
                }
                if n == when {
                    match what {
                        0 => c[2].set_active(false),
                        1 => {
                            let x = c[2].x;
                            c[2].grab(x, 60.0);
                            c[2].let_go();
                        }
                        _ => c[0].set_active(false),
                    }
                }
                update_all(&mut c, 20, 56.0, 584.0);
            }
            assert!(c.iter().all(|c| c.sky().is_empty()), "{what} at {when}");
            assert!(c.iter().all(|c| !c.is_active() || (0.0..=640.0).contains(&c.x)));
        }
    }
}

#[test]
fn everything_plays_on_a_phone_too() {
    // Walking ranges of 1080 px at scale 2, 1440 at 3, 1080 at 3, 1080 at 4.
    for hi in [500.0, 440.0, 320.0, 300.0] {
        for root in ["aim", "button", "duel"] {
            for seed in 1..=8 {
                let mut c = cats(seed, 0.7);
                c.iter_mut().for_each(|c| c.x = c.x.min(hi - 10.0));
                let mut w = World::new();
                let mut s = Together::new(&mut c, root, None, 40.0, hi).unwrap_or_else(|r| panic!("{root} {hi}: {r:?}"));
                let (mut over, mut flag, mut fire, mut ran) = (false, false, false, false);
                for _ in 0..6000 {
                    over = over || matches!(s.tick(&mut c, &mut w, &mut None, 20, 40.0, hi), Status::Over);
                    update_all(&mut c, 20, 40.0, hi);
                    flag |= c[2].clip_name().starts_with("flag");
                    fire |= ["dive", "breath"].iter().any(|n| c[2].clip_name().starts_with(n));
                    ran |= c[0].clip_name().starts_with("panic");
                    let melted = fire && ran;
                    if over && (root != "aim" || flag || melted) {
                        break;
                    }
                }
                assert!(over && (root != "aim" || flag || fire && ran), "{root} {hi} seed {seed}: over {over}");
            }
        }
    }
}

#[test]
fn a_scene_asked_for_in_the_middle_of_a_ride_leaves_nobody_stuck() {
    for seed in 1..=5 {
        let mut c = cats(seed, 1.0);
        let mut w = World::new();
        let ride = c[2].pack.clips.iter().find(|(_, k)| k.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("ride") && s.label.is_some())).map(|(n, _)| n.replace("_right", "").replace("_left", "")).unwrap();
        let mut s = Together::new(&mut c, &ride, None, 56.0, 584.0).unwrap();
        for _ in 0..4000 {
            s.tick(&mut c, &mut w, &mut None, 20, 56.0, 584.0);
            update_all(&mut c, 20, 56.0, 584.0);
            if c[0].is_hidden() && c[2].alt() > 60.0 {
                break;
            }
        }
        assert!(c[0].is_hidden(), "seed {seed}: no ride");
        let mut s = Together::new(&mut c, "button", None, 56.0, 584.0).unwrap();
        let over = (0..4000).any(|_| {
            let r = s.tick(&mut c, &mut w, &mut None, 20, 56.0, 584.0);
            update_all(&mut c, 20, 56.0, 584.0);
            matches!(r, Status::Over)
        });
        assert!(over, "seed {seed}");
        c[0].dene("yawn");
        assert!((0..500).any(|_| {
            update_all(&mut c, 20, 56.0, 584.0);
            c[0].clip_name().starts_with("yawn")
        }));
    }
}

#[test]
fn the_red_button_is_pressed_now_and_then() {
    let (mut raids, mut rockets, mut was) = (0, 0, false);
    for seed in 1..=4 {
        let mut c = cats(seed, 1.0);
        // Four hours without anybody asking for anything.
        for _ in 0..4 * 3600 * 10 {
            update_all(&mut c, 100, 56.0, 584.0);
            let now = c.iter().any(|c| !c.sky().jets.is_empty());
            raids += (now && !was) as u32;
            was = now;
            rockets += c[0].clip_name().starts_with("aim") as u32;
        }
    }
    println!("{raids} raids in 16 hours");
    assert!((3..=80).contains(&raids) && rockets > 0, "{raids} raids, {rockets} rockets");
}

/// After a miss the angry one stays in the air, comes from behind, and never gets beside the one that runs. A hit is danced at
/// once. Now and then a second rocket follows the first one.
#[test]
fn the_chase_comes_from_behind_and_a_hit_is_danced_at_once() {
    let (mut chases, mut dances, mut second) = (0, 0, 0);
    for seed in 1..=40 {
        for hi in [584.0, 1344.0] {
            let mut c = cats(seed, 1.0);
            let mut w = World::new();
            let mut show = Together::new(&mut c, "aim", None, 56.0, hi).unwrap();
            let (mut melted, mut dived, mut hit, mut danced, mut shots, mut was, mut away) = (false, false, None, None, 0, false, false);
            for t in 0..2200 {
                show.tick(&mut c, &mut w, &mut None, 20, 56.0, hi);
                update_all(&mut c, 20, 56.0, hi);
                let (runs, hunts) = (c[0].clip_name().starts_with("panic"), c[2].ates_akisi().is_some());
                let rocket = c[0].sky().rocket.is_some();
                shots += (rocket && !was) as u32;
                melted |= was && !rocket && !c[2].clip_name().starts_with("soot");
                was = rocket;
                if c[2].clip_name().starts_with("sootfall") {
                    hit.get_or_insert(t);
                }
                if hit.is_some() && c[0].clip_name().starts_with("cheer") {
                    danced.get_or_insert(t);
                }
                if melted && !dived && hit.is_none() {
                    dived = c[2].clip_name().starts_with("dive");
                    assert!(dived || c[2].is_airborne(), "seed {seed} {hi}: it lands before it attacks");
                }
                away |= !(56.0..=hi).contains(&c[0].x);
                // Both are on the screen: the fire is behind the one that runs.
                if hunts && runs && !away {
                    let d = if c[0].clip_name().ends_with("right") { 1.0 } else { -1.0 };
                    let gap = (c[0].x - c[2].x) * d;
                    assert!(gap > 60.0, "seed {seed} {hi}: {gap:.0} px behind it");
                    chases += 1;
                }
            }
            second += (shots > 1) as u32;
            if let Some(h) = hit {
                // It may still lie there from the recoil.
                assert!(danced.is_some_and(|t| t - h <= 90), "seed {seed} {hi}: hit {h}, danced {danced:?}");
                dances += 1;
            }
        }
    }
    println!("{chases} ticks of chase, {dances} dances, {second} second rockets");
    assert!(chases > 300 && dances > 10 && second > 5, "{chases} {dances} {second}");
}
