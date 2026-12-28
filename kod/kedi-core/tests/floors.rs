//! Standing on the top edge of windows.
use kedi_core::behavior::floors::{update_floors, Ledge};
use kedi_core::behavior::Cat;
use kedi_core::layout::{visible_tops, Rect, Win};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

const PETS: [&str; 5] = ["hanim", "refik", "bal", "ejderya", "berk"];

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler").join(name).join("paketler/temel");
    let mut c = Cat::new(name, Arc::new(Pack::load(&dir).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
    c.set_max_alt(230.0);
    c
}

fn ledge(l: f32, r: f32, h: f32) -> Ledge {
    Ledge { id: 7, l, r, h, room: 300.0, win_l: l, win_w: r - l }
}

/// Height of the feet over the floor of the screen.
fn feet(c: &Cat) -> f32 {
    c.alt() * c.size_ratio() + c.lift() + c.ledge().map_or(0.0, |l| l.h)
}

/// Picks the pet up, holds it over `x` with the feet about `up` high, and lets go.
fn put(c: &mut [Cat], i: usize, ledges: &[Ledge], x: f32, up: f32) {
    let from = c[i].x;
    c[i].grab(from, 40.0);
    for n in 0..80 {
        let p = (n as f32 / 40.0).min(1.0);
        c[i].drag_to(from + (x - from) * p, 40.0 + (up + 40.0) * p);
        update_floors(c, ledges, 16, 56.0, 944.0);
    }
    c[i].let_go();
}

fn run(c: &mut [Cat], ledges: &[Ledge], ms: u32, mut f: impl FnMut(&[Cat]) -> bool) -> bool {
    (0..ms / 20).any(|_| {
        update_floors(c, ledges, 20, 56.0, 944.0);
        f(c)
    })
}

#[test]
fn a_pet_dropped_over_a_window_lands_on_it_and_lives_there() {
    for pet in PETS {
        for size in [1.0, 0.5, 0.33] {
            let l = [ledge(300.0, 700.0, 200.0)];
            let mut c = vec![cat(pet, 200.0, 3)];
            c[0].set_size_ratio(size);
            put(&mut c, 0, &l, 500.0, 300.0);
            assert!(run(&mut c, &l, 12_000, |c| c[0].ledge().is_some() && c[0].clip_name().starts_with("sit")), "{pet} {size}: {} at {}", c[0].clip_name(), feet(&c[0]));
            run(&mut c, &l, 15_000, |c| {
                let k = &c[0];
                assert!(k.ledge().is_none() || (300.0..=700.0).contains(&k.x), "{pet} {size} at {}", k.x);
                false
            });
        }
    }
}

#[test]
fn it_jumps_off_the_end_and_comes_down_without_a_jump_in_the_picture() {
    for pet in PETS {
        let l = [ledge(300.0, 700.0, 200.0)];
        let mut c = vec![cat(pet, 200.0, 5)];
        put(&mut c, 0, &l, 500.0, 260.0);
        assert!(run(&mut c, &l, 12_000, |c| c[0].ledge().is_some()), "{pet}");
        let (mut last, mut worst) = ((c[0].x, feet(&c[0])), 0.0f32);
        assert!(
            run(&mut c, &l, 120_000, |c| {
                let now = (c[0].x, feet(&c[0]));
                worst = worst.max((now.0 - last.0).abs()).max((now.1 - last.1).abs());
                last = now;
                c[0].ledge().is_none() && c[0].clip_name().starts_with("sit")
            }),
            "{pet} never comes down: {}",
            c[0].clip_name()
        );
        println!("{pet}: down at {}, biggest step {worst}", c[0].x);
        assert!(worst < 32.0, "{pet}: {worst} px in one step");
        assert!(!(300.0..=700.0).contains(&c[0].x), "{pet} came down in front of the window at {}", c[0].x);
    }
}

#[test]
fn it_goes_with_the_window_and_falls_when_the_window_goes() {
    let start = [ledge(300.0, 700.0, 200.0)];
    for how in ["slow", "closed", "covered", "pulled", "full"] {
        let mut c = vec![cat("refik", 200.0, 9)];
        put(&mut c, 0, &start, 500.0, 260.0);
        assert!(run(&mut c, &start, 20_000, |c| c[0].ledge().is_some() && c[0].clip_name().starts_with("sit")));
        let x = c[0].x;
        match how {
            "slow" => {
                for n in 1..=50 {
                    let l = [ledge(300.0 + n as f32 * 4.0, 700.0 + n as f32 * 4.0, 200.0 - n as f32)];
                    update_floors(&mut c, &l, 20, 56.0, 944.0);
                    assert_eq!(c[0].ledge(), Some(&l[0]));
                }
                assert!((c[0].x - x - 200.0).abs() < 60.0, "{} to {}", x, c[0].x);
                continue;
            }
            "closed" => update_floors(&mut c, &[], 20, 56.0, 944.0),
            "covered" => update_floors(&mut c, &[Ledge { l: x + 40.0, ..start[0] }], 20, 56.0, 944.0),
            "pulled" => update_floors(&mut c, &[ledge(400.0, 800.0, 200.0)], 20, 56.0, 944.0),
            _ => update_floors(&mut c, &[Ledge { room: 0.0, ..start[0] }], 20, 56.0, 944.0),
        }
        assert!(c[0].ledge().is_none() && feet(&c[0]) > 150.0, "{how}: {}", feet(&c[0]));
        assert!(run(&mut c, &[], 12_000, |c| feet(&c[0]) == 0.0 && c[0].clip_name().starts_with("sit")), "{how}");
    }
}

#[test]
fn those_below_do_not_mind_the_one_above_and_it_can_be_taken_down() {
    let l = [ledge(300.0, 700.0, 200.0)];
    let mut c = vec![cat("hanim", 480.0, 1), cat("refik", 200.0, 2), cat("ejderya", 800.0, 3)];
    put(&mut c, 1, &l, 500.0, 260.0);
    assert!(run(&mut c, &l, 12_000, |c| c[1].ledge().is_some()));
    run(&mut c, &l, 60_000, |c| {
        assert!(c.iter().all(|c| c.is_active()));
        c[1].ledge().is_none()
    });
    put(&mut c, 1, &l, 500.0, 260.0);
    assert!(run(&mut c, &l, 12_000, |c| c[1].ledge().is_some()));
    put(&mut c, 1, &l, 150.0, 60.0);
    assert!(run(&mut c, &l, 12_000, |c| c[1].ledge().is_none() && feet(&c[1]) == 0.0));
}

#[test]
fn a_long_life_with_windows_never_gets_stuck() {
    for seed in 0..6 {
        let mut r = Rng::new(seed + 1);
        let mut c: Vec<Cat> = PETS.iter().enumerate().map(|(i, p)| cat(p, 150.0 + 200.0 * i as f32, seed * 9 + i as u64)).collect();
        let mut l = vec![ledge(200.0, 520.0, 140.0), Ledge { id: 8, ..ledge(560.0, 900.0, 240.0) }];
        let mut up = 0;
        for n in 0..60_000u32 {
            if n % 1500 == 0 {
                let i = r.range_u32(0, 3) as usize;
                let at = l[(n / 1500 % 2) as usize % l.len()];
                put(&mut c, i, &l, (at.l + at.r) / 2.0, at.h + 60.0);
            }
            if n % 7000 == 6999 {
                let d = r.next_f32() * 300.0;
                l[0] = ledge(100.0 + d, 420.0 + d, 100.0 + d / 2.0);
            }
            update_floors(&mut c, &l, 20, 56.0, 944.0);
            up += c.iter().filter(|c| c.ledge().is_some()).count();
            for k in &c {
                assert!((-300.0..=1300.0).contains(&k.x) && feet(k) >= -0.01 && feet(k) < 900.0, "{} at {} {}", k.name, k.x, feet(k));
            }
        }
        assert!(up > 10_000);
        assert!(run(&mut c, &[], 90_000, |c| c.iter().all(|c| feet(c) == 0.0 && c.ledge().is_none())));
    }
}

#[test]
fn only_what_can_be_seen_of_an_edge_counts() {
    let r = |l, t, r, b| Rect { l, t, r, b };
    let screens = [r(0, 0, 1920, 1040), r(1920, 0, 3840, 1040)];
    let w = |id, rect| Win { id, rect };
    // The front one covers the middle of the edge behind it.
    let got = visible_tops(&[w(1, r(400, 100, 900, 800)), w(2, r(100, 300, 1500, 900))], &screens, 100);
    assert_eq!(got, vec![(0, 400, 900, 0), (1, 100, 400, 0), (1, 900, 1500, 0)]);
    // One that begins below the edge does not cover it; a narrow rest is dropped; the other screen has its own floor.
    let got = visible_tops(&[w(1, r(100, 320, 900, 800)), w(2, r(100, 300, 1500, 900)), w(3, r(2000, 50, 2500, 500))], &screens, 100);
    assert_eq!(got, vec![(0, 100, 900, 0), (1, 100, 1500, 0), (2, 2000, 2500, 1)]);
    let got = visible_tops(&[w(1, r(0, 0, 1450, 1040)), w(2, r(100, 300, 1500, 900))], &screens, 100);
    assert_eq!(got.len(), 1);
}

#[test]
fn a_window_near_the_top_of_the_screen_still_holds_a_pet() {
    for pet in PETS {
        let l = [Ledge { room: 110.0, ..ledge(300.0, 700.0, 200.0) }];
        let mut c = vec![cat(pet, 200.0, 3)];
        put(&mut c, 0, &l, 500.0, 300.0);
        assert!(run(&mut c, &l, 12_000, |c| c[0].ledge().is_some() && c[0].clip_name().starts_with("sit")), "{pet}");
    }
}

#[test]
fn a_new_left_edge_of_the_screens_moves_the_window_along() {
    let mut l = [ledge(300.0, 700.0, 200.0)];
    let mut c = vec![cat("refik", 200.0, 3)];
    put(&mut c, 0, &l, 500.0, 300.0);
    assert!(run(&mut c, &l, 12_000, |c| c[0].ledge().is_some()));
    let x = c[0].x;
    c[0].shift_x(640.0);
    (l[0].l, l[0].r, l[0].win_l) = (940.0, 1340.0, 940.0);
    run(&mut c, &l, 40, |_| false);
    assert!(c[0].ledge().is_some() && (c[0].x - x - 640.0).abs() < 10.0);
}
