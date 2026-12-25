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
fn the_red_button_brings_jets_and_the_pet_gets_its_own_bomb() {
    for seed in 1..=10 {
        let mut c = cats(seed, 1.0);
        let (mut jets, mut bangs, mut black) = (false, 0, false);
        play(&mut c, "button", 40, |c| {
            jets |= !c[0].sky().jets.is_empty();
            bangs = bangs.max(c[0].sky().bangs.len());
            black |= c[0].soot() == 100;
        });
        assert!(jets && bangs > 0 && black, "seed {seed}: jets {jets}, bangs {bangs}, soot {black}");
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
