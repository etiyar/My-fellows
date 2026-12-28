//! The ball in the mouth and between the paws, the jump at the butterfly, and poses that melt.
use kedi_core::ball::Ball;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::{Frequency, Settings};
use kedi_core::objeler::{ObjEvent, World};
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler").join(name).join("paketler/temel");
    let mut c = Cat::new(name, Arc::new(Pack::load(&dir).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
    c.set_ball_play(Frequency::Normal);
    c
}

/// One tick as the shell does it.
fn tick(c: &mut [Cat], b: &mut Ball) {
    b.update(20, 20.0, 1380.0);
    for k in c.iter_mut() {
        k.feed_ball(Some(b.info()), true);
    }
    update_all(c, 20, 0.0, 1400.0);
    b.follow(c.iter().find_map(|k| k.ball_hold()), 20);
}

#[test]
fn the_dog_fetches_and_the_dragon_hoards() {
    for (who, scene, start, ball) in [("bal", "fetch", 300.0, 500.0), ("bal", "fetch", 900.0, 600.0), ("ejderya", "hoard", 300.0, 500.0)] {
        let mut c = vec![cat(who, start, 1)];
        let mut b = Ball::new(ball);
        tick(&mut c, &mut b);
        c[0].request_scene(scene);
        let (mut held, mut high, mut last) = (0, 0.0f32, b.x());
        for _ in 0..2000 {
            tick(&mut c, &mut b);
            if c[0].ball_hold().is_some() {
                held += 1;
                high = high.max(b.info().h);
                assert!((b.x() - last).abs() < 30.0, "{who}: the ball jumps from {last} to {} in {}", b.x(), c[0].clip_name());
            }
            last = b.x();
        }
        assert!(held > 50, "{who}: held for {held} ticks");
        assert!(!b.info().held && b.info().h < 1.0, "{who} never lets go");
        if who == "bal" {
            assert!(high > 80.0 && (b.x() - ball).abs() > 60.0, "carried to {} at {high}", b.x());
        }
    }
}

#[test]
fn a_ball_that_is_gone_or_taken_ends_the_play() {
    for how in ["gone", "rolled", "grab", "off"] {
        let mut c = vec![cat("bal", 300.0, 1)];
        let mut b = Ball::new(500.0);
        tick(&mut c, &mut b);
        c[0].request_scene("fetch");
        let mut done = false;
        for _ in 0..1500 {
            tick(&mut c, &mut b);
            if !done && (how == "rolled" && c[0].clip_name().starts_with("walk") || c[0].ball_hold().is_some()) {
                done = true;
                match how {
                    "gone" => {
                        for _ in 0..1500 {
                            c[0].feed_ball(None, false);
                            update_all(&mut c, 20, 0.0, 1400.0);
                            assert!(c[0].ball_hold().is_none());
                        }
                        break;
                    }
                    "rolled" => b.kick(1.0, 400.0),
                    "grab" => c[0].grab(300.0, 90.0),
                    _ => c[0].set_active(false),
                }
            }
            assert!(!done || how != "grab" && how != "off" || c[0].ball_hold().is_none(), "{how}");
        }
        assert!(done, "{how}");
        assert!(!b.info().held || how == "gone", "{how}");
    }
}

#[test]
fn the_hand_takes_the_ball_out_of_the_mouth() {
    for wait in [1, 60, 120, 150] {
        let mut c = vec![cat("bal", 300.0, 1)];
        let mut b = Ball::new(500.0);
        tick(&mut c, &mut b);
        c[0].request_scene("fetch");
        let mut held = 0;
        for _ in 0..2000 {
            if held < wait {
                assert!(!b.is_held(), "the mouth is not the hand");
            } else {
                b.hold(b.x(), 150.0, 20);
            }
            tick(&mut c, &mut b);
            held += (c[0].ball_hold().is_some() || held >= wait) as i32;
            if held > wait + 1 {
                assert!(c[0].ball_hold().is_none() && b.is_held(), "after {wait}");
            }
        }
        assert!(held > wait);
        b.release();
        assert!(!b.info().held);
    }
}

#[test]
fn a_butterfly_in_reach_is_worth_a_jump_and_gets_away() {
    for pet in ["refik", "hanim"] {
        let (mut jumped, mut fled) = (0, 0);
        for seed in 0..12 {
            let mut s = Settings::default();
            s.ensure_objects();
            for o in s.objects.iter_mut() {
                o.enabled = o.id.starts_with("kelebek");
                o.x = 0.5;
            }
            let mut w = World::new();
            w.sync(&s, true, 0.0, 700.0);
            let mut c = vec![cat(pet, 330.0, seed)];
            let mut last = String::new();
            for n in 0..9000 {
                if n % 900 == 0 {
                    c[0].request_action("butterfly");
                }
                w.update(20, 0.0, 700.0);
                c[0].feed_objects(&w.infos());
                update_all(&mut c, 20, 0.0, 700.0);
                if c[0].clip_name().starts_with("catch") && !last.starts_with("catch") {
                    jumped += 1;
                }
                last = c[0].clip_name().to_string();
                for e in c[0].take_object_events() {
                    match e {
                        ObjEvent::Startle(id, x) => {
                            fled += last.starts_with("catch") as u32;
                            w.startle(&id, x as f32);
                        }
                        ObjEvent::Rise(id, x) => w.rise(&id, x as f32),
                        ObjEvent::Ignite(id) => w.ignite(&id),
                        ObjEvent::Douse(x) => w.douse(x as f32),
                        _ => {}
                    }
                }
            }
        }
        assert!(jumped > 0 && fled == jumped, "{pet}: {jumped} jumps, {fled} got away");
    }
}

#[test]
fn an_old_pose_melts_and_then_costs_nothing() {
    let mut c = vec![cat("refik", 300.0, 1)];
    c[0].request_scene("tailchase");
    let mut seen = 0;
    for _ in 0..800 {
        update_all(&mut c, 20, 0.0, 1000.0);
        if let Some((clip, frame, percent)) = c[0].melting() {
            assert!(frame < clip.frame_count && percent <= 100);
            seen += 1;
        }
    }
    assert!((4..=20).contains(&seen), "{seen}");
}

/// The audit of the branch found these: a creeping pet walked backwards, and a ball was carried off the screen.
#[test]
fn a_creeping_pet_never_goes_backwards() {
    for pet in ["refik", "hanim"] {
        for seed in 0..16 {
            let mut s = Settings::default();
            s.ensure_objects();
            for o in s.objects.iter_mut() {
                o.enabled = o.id.starts_with("kelebek");
                o.x = 0.5;
            }
            let mut w = World::new();
            w.sync(&s, true, 0.0, 700.0);
            let mut c = vec![cat(pet, 330.0, seed)];
            for n in 0..6000 {
                if n % 700 == 0 {
                    c[0].request_action("butterfly");
                }
                w.update(20, 0.0, 700.0);
                c[0].feed_objects(&w.infos());
                let (before, clip) = (c[0].x, c[0].clip_name().to_string());
                update_all(&mut c, 20, 0.0, 700.0);
                if clip.starts_with("stalk") && c[0].clip_name() == clip {
                    let d = if clip.ends_with("left") { -1.0 } else { 1.0 };
                    assert!((c[0].x - before) * d >= -0.01, "{pet} {seed}: {before} to {} in {clip}", c[0].x);
                }
                for e in c[0].take_object_events() {
                    match e {
                        ObjEvent::Startle(id, x) => w.startle(&id, x as f32),
                        ObjEvent::Rise(id, x) => w.rise(&id, x as f32),
                        ObjEvent::Ignite(id) => w.ignite(&id),
                        ObjEvent::Douse(x) => w.douse(x as f32),
                        _ => {}
                    }
                }
            }
        }
    }
}

#[test]
fn a_carried_ball_stays_on_the_screen_and_rests_where_it_is_put() {
    for seed in 0..20 {
        for (start, ball) in [(1000.0, 1250.0), (400.0, 150.0)] {
            let mut c = vec![cat("bal", start, seed)];
            let mut b = Ball::new(ball);
            tick(&mut c, &mut b);
            c[0].request_scene("fetch");
            let (mut had, mut put) = (false, None);
            for _ in 0..1500 {
                tick(&mut c, &mut b);
                let has = c[0].ball_hold();
                if let Some((x, _)) = has {
                    assert!((0.0..=1400.0).contains(&x), "seed {seed}: the ball is at {x}");
                }
                if had && has.is_none() && put.is_none() {
                    put = Some((b.x(), 0));
                }
                if let Some((x, n)) = &mut put {
                    *n += 1;
                    if *n < 150 {
                        assert!((b.x() - *x).abs() < 12.0, "seed {seed}: put down at {x}, now at {}", b.x());
                    }
                }
                had = has.is_some();
            }
        }
    }
}

#[test]
fn a_ball_with_a_pet_does_not_keep_the_shell_at_full_speed() {
    let mut c = vec![cat("ejderya", 300.0, 1)];
    let mut b = Ball::new(500.0);
    tick(&mut c, &mut b);
    c[0].request_scene("hoard");
    let mut held = 0;
    for _ in 0..2000 {
        tick(&mut c, &mut b);
        if c[0].ball_hold().is_some() {
            held += 1;
            assert!(!b.needs_smooth());
        }
    }
    assert!(held > 50);
    b.kick(1.0, 300.0);
    assert!(b.needs_smooth());
    b.follow(None, 20);
    b.hold(400.0, 30.0, 20);
    assert!(b.needs_smooth());
}

#[test]
fn a_jump_at_the_butterfly_does_not_land_on_somebody() {
    let mut jumps = 0;
    for seed in 0..60 {
        let mut s = Settings::default();
        s.ensure_objects();
        for o in s.objects.iter_mut() {
            o.enabled = o.id.starts_with("kelebek");
            o.x = 0.5;
        }
        let mut w = World::new();
        w.sync(&s, true, 0.0, 700.0);
        let mut c = vec![cat("refik", 230.0, seed), cat("hanim", 430.0, seed + 100)];
        // (who jumps, where the other one was)
        let mut air: Option<(usize, f32)> = None;
        for n in 0..6000 {
            if n % 900 == 0 {
                c[0].request_action("butterfly");
            }
            w.update(20, 0.0, 700.0);
            for i in 0..2 {
                c[i].feed_objects(&w.infos());
            }
            let before: Vec<bool> = c.iter().map(|k| k.clip_name().starts_with("catch")).collect();
            update_all(&mut c, 20, 0.0, 700.0);
            for i in 0..2 {
                let now = c[i].clip_name().starts_with("catch");
                if now && !before[i] {
                    air = Some((i, c[1 - i].x));
                    jumps += 1;
                }
                if let Some((who, other)) = air.filter(|a| a.0 == i && now && c[i].frame_index() >= 4) {
                    let gap = (c[who].x - other).abs();
                    assert!(gap >= kedi_core::behavior::MIN_GAP - 1.0, "seed {seed}: lands {gap} px from the other one");
                    air = None;
                }
                for e in c[i].take_object_events() {
                    match e {
                        ObjEvent::Startle(id, x) => w.startle(&id, x as f32),
                        ObjEvent::Rise(id, x) => w.rise(&id, x as f32),
                        ObjEvent::Ignite(id) => w.ignite(&id),
                        ObjEvent::Douse(x) => w.douse(x as f32),
                        _ => {}
                    }
                }
            }
        }
    }
    assert!(jumps > 10, "{jumps} jumps");
}
