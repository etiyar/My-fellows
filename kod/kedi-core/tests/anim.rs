use kedi_core::anim::Player;

#[test]
fn advances_after_frame_ms() {
    let mut p = Player::new(3, 100, true);
    p.tick(100);
    assert_eq!(p.frame(), 1);
}
#[test]
fn loops_back() {
    let mut p = Player::new(3, 100, true);
    p.tick(300);
    assert_eq!(p.frame(), 0);
}
#[test]
fn non_loop_stops_on_last() {
    let mut p = Player::new(3, 100, false);
    p.tick(1000);
    assert_eq!(p.frame(), 2);
    assert!(p.finished());
}
#[test]
fn large_dt_does_not_panic() {
    let mut p = Player::new(3, 100, true);
    p.tick(u32::MAX / 2);
    p.tick(u32::MAX / 2);
    assert!(p.frame() < 3);
}

#[test]
fn reversed_plays_last_to_first() {
    let mut p = Player::new(4, 100, false).reversed(true);
    assert_eq!(p.frame(), 3);
    p.tick(100);
    assert_eq!(p.frame(), 2);
    p.tick(1000);
    assert_eq!(p.frame(), 0);
    assert!(p.finished());
}

#[test]
fn cycle_remaining_counts_to_next_loop() {
    let mut p = Player::new(8, 100, true);
    assert_eq!(p.cycle_remaining_ms(), 0);
    p.tick(300);
    assert_eq!(p.cycle_remaining_ms(), 500);
}
