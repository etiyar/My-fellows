//! The flying disc: it glides, a pet with a mouth for it catches it in the air or picks it up, and nobody loses it.
use kedi_core::ball::Ball;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::{ball_image, BallLook};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::Frequency;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler").join(name).join("paketler/temel");
    let mut c = Cat::new(name, Arc::new(Pack::load(&dir).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
    c.set_ball_play(Frequency::Normal);
    c
}

fn tick(c: &mut [Cat], b: &mut Ball) {
    b.update(20, 20.0, 780.0);
    for k in c.iter_mut() {
        k.feed_ball(Some(b.info()), true);
    }
    update_all(c, 20, 56.0, 744.0);
    b.follow(c.iter().find_map(|k| k.ball_hold()), 20);
}

/// Holds the disc for a moment, throws it. (caught in the air, picked up from the floor)
fn throw(dog: f32, from: f32, vx: f32, seed: u64) -> (bool, bool) {
    let mut c = vec![cat("bal", dog, seed)];
    let mut b = Ball::disc(from);
    for n in 0..70 {
        b.hold(from + vx * 0.02 * (n - 65).max(0) as f32, 180.0, 20);
        tick(&mut c, &mut b);
    }
    b.release();
    let (mut caught, mut picked, mut had, mut last) = (false, false, false, (b.x(), b.h()));
    for _ in 0..900 {
        let (x, clip) = (c[0].x, c[0].clip_name().to_string());
        tick(&mut c, &mut b);
        assert!((c[0].x - x).abs() < 20.0, "the dog jumps from {x} to {} between {clip} and {}", c[0].x, c[0].clip_name());
        if c[0].ball_hold().is_some() {
            caught |= c[0].clip_name().starts_with("snatch");
            picked |= c[0].clip_name().starts_with("fetch");
            assert!(had || (b.x() - last.0).abs() < 34.0 && (b.h() - last.1).abs() < 34.0, "it jumps from {last:?} to {:?} in {}", (b.x(), b.h()), c[0].clip_name());
        }
        assert!((0.0..=800.0).contains(&b.x()) && b.h() >= 0.0);
        (had, last) = (c[0].ball_hold().is_some(), (b.x(), b.h()));
    }
    assert!(!b.info().held && b.h() < 1.0, "never lets go");
    (caught, picked)
}

#[test]
fn a_disc_glides_farther_and_longer_than_a_ball() {
    let fly = |mut b: Ball| {
        b.hold(100.0, 180.0, 20);
        for i in 1..6 {
            b.hold(100.0 + 8.0 * i as f32, 180.0, 20);
        }
        b.release();
        let mut ms = 0;
        while b.h() > 0.0 {
            b.update(10, 0.0, 5000.0);
            ms += 10;
        }
        (ms, b.x())
    };
    let ((ball_ms, ball_x), (disc_ms, disc_x)) = (fly(Ball::new(100.0)), fly(Ball::disc(100.0)));
    assert!(disc_ms > 2 * ball_ms && disc_x > ball_x + 100.0, "ball {ball_ms} ms to {ball_x}, disc {disc_ms} ms to {disc_x}");
}

#[test]
fn different_throws_land_in_different_places() {
    let far = |v: f32| {
        let mut b = Ball::disc(0.0);
        (0..8).for_each(|i| b.hold(v * 0.02 * i as f32, 180.0, 20));
        b.release();
        (0..500).for_each(|_| b.update(20, -5000.0, 5000.0));
        b.x()
    };
    assert!(far(150.0) + 60.0 < far(300.0) && far(300.0) + 60.0 < far(500.0) && far(-300.0) < 0.0);
}

#[test]
fn the_dog_catches_many_throws_and_brings_nearly_all() {
    let (mut caught, mut got, mut all) = (0, 0, 0);
    for seed in 0..4 {
        for (dog, from, vx) in [(300.0, 100.0, 300.0), (400.0, 100.0, 450.0), (600.0, 100.0, 500.0), (200.0, 700.0, -500.0), (500.0, 700.0, -350.0), (300.0, 420.0, 300.0), (400.0, 380.0, 250.0), (500.0, 480.0, -400.0)] {
            let r = throw(dog, from, vx, seed + 1);
            println!("dog {dog} from {from} at {vx}: {r:?}");
            all += 1;
            caught += r.0 as i32;
            got += (r.0 || r.1) as i32;
        }
    }
    println!("{caught} caught, {got} of {all}");
    assert!(caught * 3 >= all && got * 10 >= all * 8, "{caught} caught, {got} brought, {all} throws");
}

#[test]
fn every_look_of_the_disc_is_a_picture() {
    for lean in -1..=1 {
        for step in 0..4 {
            for scale in [2, 3, 4] {
                let i = ball_image(scale as f32, 1.0, BallLook { step, tail_left: false, squash_pct: 100, disc: Some(lean) }).unwrap();
                assert!(i.bgra.chunks(4).filter(|p| p[3] > 0).count() > 80 * (scale * scale) as usize);
                assert!(i.w > i.h * 2);
            }
        }
    }
}

#[test]
fn it_picks_the_disc_up_even_when_somebody_sits_there() {
    for (sitter, vx) in [(700.0, 480.0), (700.0, 520.0), (640.0, 520.0), (560.0, 400.0), (760.0, 560.0)] {
        for seed in 1..4 {
            let mut c = vec![cat("bal", 200.0, seed), cat("refik", sitter, seed)];
            c[1].set_ball_play(Frequency::Off);
            let mut b = Ball::disc(260.0);
            for n in 0..70 {
                b.hold(260.0 + vx * 0.02 * (n - 65).max(0) as f32, 180.0, 20);
                tick(&mut c, &mut b);
            }
            b.release();
            let had = (0..320).any(|_| {
                tick(&mut c, &mut b);
                c[0].ball_hold().is_some()
            });
            assert!(had, "somebody at {sitter}, thrown at {vx}, seed {seed}: disc {} dog {} in {}", b.x(), c[0].x, c[0].clip_name());
        }
    }
}

#[test]
fn a_throw_is_answered_whatever_it_does_and_whatever_its_size() {
    for size in [1.0f32, 0.67, 0.5, 0.33] {
        let (mut went, mut brought, n) = (0, 0, 40);
        for seed in 1..=n {
            let mut c = vec![cat("bal", 100.0 + (seed * 83 % 600) as f32, seed)];
            c[0].set_size_ratio(size);
            let mut b = Ball::disc(400.0);
            // It lives its life: sits, walks, sleeps, yawns.
            for _ in 0..1000 + seed * 137 {
                tick(&mut c, &mut b);
            }
            let dir = if c[0].x < 400.0 { 1.0 } else { -1.0 };
            let from = c[0].x - dir * 30.0;
            for t in 0..40 {
                b.hold(from + dir * 8.0 * (t - 34).max(0) as f32, 60.0 + 100.0 * size, 20);
                tick(&mut c, &mut b);
            }
            b.release();
            let (mut ran, mut had) = (false, false);
            for _ in 0..600 {
                tick(&mut c, &mut b);
                ran |= ["run", "walk", "fetch", "snatch"].iter().any(|k| c[0].clip_name().starts_with(k));
                had |= c[0].ball_hold().is_some();
            }
            went += ran as u32;
            brought += had as u32;
        }
        println!("size {size}: went {went}, brought {brought} of {n}");
        assert!(went * 100 >= 85 * n as u32 && brought * 100 >= 60 * n as u32, "size {size}: went {went}, brought {brought} of {n}");
    }
}
