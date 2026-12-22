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

#[test]
fn kare_basina_sure_ileri_ve_ters() {
    use kedi_core::anim::Player;
    let d = [100, 300, 50];
    let kareler = |ters: bool| {
        let mut p = Player::new(3, 999, false).with_durations(&d).reversed(ters);
        let mut v = Vec::new();
        for _ in 0..9 {
            v.push(p.frame());
            p.tick(50);
        }
        assert!(p.finished());
        v.push(p.frame());
        v
    };
    assert_eq!(kareler(false), [0, 0, 1, 1, 1, 1, 1, 1, 2, 2]);
    assert_eq!(kareler(true), [2, 1, 1, 1, 1, 1, 1, 0, 0, 0]);
    // Uzunluk uymuyorsa sabit süre kullanılır.
    assert_eq!(Player::new(3, 100, true).with_durations(&[1, 2]).cycle_ms(), 300);
}
