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
fn dropped_ball_falls_bounces_and_comes_to_rest() {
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
    assert!(b.bounces() >= 2, "az sekti: {}", b.bounces());
    assert!(max_after_first > 20.0);
    assert_eq!(b.h(), 0.0);
}

#[test]
fn higher_drops_bounce_higher() {
    let low = first_apex(drop_from(40.0));
    let high = first_apex(drop_from(240.0));
    assert!(high > low * 3.0, "alçak {low}, yüksek {high}");
    // Sekme, düşüş yüksekliğinin yaklaşık 0,3 katı (0,55 karesi).
    assert!((high / 240.0 - 0.3).abs() < 0.08, "oran {}", high / 240.0);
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
    for _ in 0..1000 {
        b.update(16, 0.0, 2000.0);
        if b.is_resting() {
            stopped = true;
            break;
        }
    }
    assert!(stopped);
    assert!(b.x() > 130.0 && b.x() < 600.0, "{}", b.x());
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
