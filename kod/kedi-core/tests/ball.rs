use kedi_core::ball::{sprite, Ball};

fn drop_from(h: f32) -> Ball {
    let mut b = Ball::new(300.0);
    b.hold(300.0, h, 16);
    b.release();
    b
}

/// İlk sekmenin zirvesi (ilk çarpmadan sonra ulaşılan en yüksek h).
fn first_apex(mut b: Ball) -> f32 {
    let mut hit = false;
    let mut apex = 0.0f32;
    for _ in 0..2000 {
        b.update(8, 0.0, 800.0);
        if b.bounces() >= 1 {
            hit = true;
        }
        if hit {
            apex = apex.max(b.h());
            if b.bounces() >= 2 {
                break;
            }
        }
    }
    apex
}

#[test]
fn new_ball_rests_on_the_ground() {
    let b = Ball::new(100.0);
    assert!(b.is_resting());
    assert_eq!(b.h(), 0.0);
}

#[test]
fn held_ball_follows_and_does_not_fall() {
    let mut b = Ball::new(100.0);
    b.hold(200.0, 150.0, 16);
    for _ in 0..100 {
        b.update(16, 0.0, 800.0);
    }
    assert!(b.is_held());
    assert_eq!((b.x(), b.h()), (200.0, 150.0));
}

#[test]
fn a_dropped_ball_bounces_lower_and_lower_and_comes_to_rest() {
    let mut b = drop_from(200.0);
    let mut max_after_first = 0.0f32;
    for i in 0..6000 {
        b.update(16, 0.0, 800.0);
        if b.bounces() >= 1 {
            max_after_first = max_after_first.max(b.h());
        }
        if b.is_resting() {
            assert!(i > 20);
            break;
        }
    }
    assert!(b.is_resting(), "top durmadı");
    assert!((3..=9).contains(&b.bounces()), "{} bounces", b.bounces());
    assert!(max_after_first > 60.0 && max_after_first < 120.0, "{max_after_first}");
    assert_eq!(b.h(), 0.0);
}

#[test]
fn higher_drops_bounce_higher() {
    let low = first_apex(drop_from(40.0));
    let high = first_apex(drop_from(240.0));
    assert!(high > low * 2.0, "alçak {low}, yüksek {high}");
    // A light rubber ball: not quite half as high as it fell from.
    assert!((0.3..0.5).contains(&(high / 240.0)), "oran {}", high / 240.0);
}

#[test]
fn a_tiny_drop_does_not_bounce_at_all() {
    let mut b = drop_from(4.0);
    for _ in 0..200 {
        b.update(16, 0.0, 800.0);
    }
    assert_eq!(b.bounces(), 0);
    assert!(b.is_resting());
}

#[test]
fn thrown_ball_keeps_the_hand_speed() {
    let mut b = Ball::new(100.0);
    let mut x = 100.0;
    for _ in 0..8 {
        x += 8.0; // 16 ms'de 8 piksel: 500 px/sn
        b.hold(x, 60.0, 16);
    }
    b.release();
    let start = b.x();
    for _ in 0..30 {
        b.update(16, 0.0, 2000.0);
    }
    assert!(b.x() > start + 100.0, "fırlamadı: {} -> {}", start, b.x());
}

#[test]
fn rolling_ball_slows_down_and_stops() {
    let mut b = Ball::new(100.0);
    b.kick(1.0, 200.0);
    let mut stopped = false;
    for _ in 0..2000 {
        b.update(16, 0.0, 2000.0);
        if b.is_resting() {
            stopped = true;
            break;
        }
    }
    assert!(stopped);
    assert!(b.x() > 150.0 && b.x() < 620.0, "it rolls a good way, not for ever: {}", b.x());
}

#[test]
fn ball_bounces_off_the_walls_and_stays_inside() {
    let mut b = Ball::new(790.0);
    b.kick(1.0, 600.0);
    for _ in 0..400 {
        b.update(16, 50.0, 800.0);
        assert!(b.x() >= 50.0 && b.x() <= 800.0);
    }
    let mut c = Ball::new(60.0);
    c.kick(-1.0, 600.0);
    for _ in 0..50 {
        c.update(16, 50.0, 800.0);
        assert!(c.x() >= 50.0);
    }
}

#[test]
fn huge_frame_steps_do_not_tunnel() {
    let mut b = drop_from(300.0);
    for _ in 0..40 {
        b.update(250, 0.0, 800.0);
        assert!(b.h() >= 0.0);
    }
}

#[test]
fn sprite_is_a_filled_round_ball() {
    let (px, n) = sprite();
    assert_eq!(px.len(), n * n * 4);
    let opaque = px.chunks(4).filter(|p| p[3] == 255).count();
    assert!(opaque > 80 && opaque < 120, "{opaque}");
    assert_eq!(px[3], 0, "köşe saydam olmalı");
}

#[test]
fn the_ball_turns_exactly_as_far_as_it_rolls() {
    let mut b = Ball::new(100.0);
    b.set_radius(1000.0); // bir turu geçmesin: açı doğrudan yolla karşılaştırılabilsin
    b.kick(1.0, 300.0);
    for _ in 0..600 {
        b.update(16, 0.0, 5000.0);
    }
    assert!(b.is_resting());
    assert!((b.angle() * 1000.0 - (b.x() - 100.0)).abs() < 0.5, "açı {} yol {}", b.angle(), b.x() - 100.0);
    let durdu = b.angle();
    b.update(500, 0.0, 5000.0);
    assert_eq!(b.angle(), durdu, "a ball that lies still does not turn");
}

#[test]
fn it_knows_which_way_it_rolled() {
    let mut b = Ball::new(400.0);
    b.kick(1.0, 200.0);
    b.update(100, 0.0, 800.0);
    assert!(b.tail() < 0.0, "sağa giderken ip solda");
    b.kick(-1.0, 200.0);
    b.update(100, 0.0, 800.0);
    assert!(b.tail() > 0.0, "sola giderken ip sağda");
}

#[test]
fn the_ball_squashes_only_on_a_real_landing() {
    let mut b = drop_from(200.0);
    let mut en_ezik = 1.0f32;
    for _ in 0..200 {
        b.update(16, 0.0, 800.0);
        en_ezik = en_ezik.min(b.squash());
    }
    assert!(en_ezik < 0.9);
    assert_eq!(b.squash(), 1.0, "sonunda yine yuvarlak");
    let mut c = drop_from(4.0);
    for _ in 0..60 {
        c.update(16, 0.0, 800.0);
        assert_eq!(c.squash(), 1.0);
    }
}

#[test]
fn every_look_has_the_same_size_and_a_full_body() {
    use kedi_core::objeler::{ball_image, BallLook, BALL_STEPS};
    let ilk = ball_image(3.0, 1.0, BallLook::DURGUN).unwrap();
    let dolu = |v: &[u8]| v.chunks(4).filter(|p| p[3] > 0).count() as f32;
    for step in 0..BALL_STEPS {
        for tail_left in [false, true] {
            let r = ball_image(3.0, 1.0, BallLook { step, tail_left, squash_pct: 100, disc: None }).unwrap();
            assert_eq!((r.w, r.h), (ilk.w, ilk.h));
            let oran = dolu(&r.bgra) / dolu(&ilk.bgra);
            assert!((oran - 1.0).abs() < 0.04, "adım {step}: {oran}");
        }
    }
}

#[test]
fn a_squashed_ball_is_round_again_when_picked_up() {
    let mut b = drop_from(200.0);
    while b.squash() == 1.0 {
        b.update(8, 0.0, 800.0);
    }
    b.hold(300.0, 50.0, 16);
    assert_eq!(b.squash(), 1.0);
}
