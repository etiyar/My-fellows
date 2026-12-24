use kedi_core::screens::{Screen, Strip};

const LAPTOP: Screen = Screen { left: 0, top: 0, right: 1920, bottom: 1040 };
const RIGHT: Screen = Screen { left: 1920, top: 0, right: 4480, bottom: 1400 };
const LEFT: Screen = Screen { left: -1280, top: 200, right: 0, bottom: 1184 };

#[test]
fn one_screen_is_the_old_behaviour() {
    let s = Strip::new(LAPTOP, &[LAPTOP], true);
    assert_eq!((s.left(), s.width()), (0, 1920));
    assert_eq!(s.home_game(2), (0.0, 960.0));
}

#[test]
fn screens_side_by_side_make_one_walk() {
    let s = Strip::new(LAPTOP, &[RIGHT, LAPTOP, LEFT], true);
    assert_eq!((s.left(), s.width()), (-1280, 5760));
    assert_eq!(s.screens(), &[LEFT, LAPTOP, RIGHT]);
    // Saved object places are a share of the primary screen, so they do not move.
    assert_eq!(s.home_game(2), (640.0, 1600.0));
}

#[test]
fn every_screen_has_its_own_floor() {
    let s = Strip::new(LAPTOP, &[LAPTOP, RIGHT, LEFT], true);
    assert_eq!(s.floor_at(-10), 1184);
    assert_eq!(s.floor_at(0), 1040);
    assert_eq!(s.floor_at(1920), 1400);
    assert_eq!(s.floor_at(-9999), 1184);
    assert_eq!(s.floor_at(9999), 1400);
}

#[test]
fn switched_off_stays_on_the_primary_screen() {
    let s = Strip::new(LAPTOP, &[LAPTOP, RIGHT], false);
    assert_eq!(s.screens(), &[LAPTOP]);
}

#[test]
fn a_screen_above_or_below_is_left_out() {
    let above = Screen { left: 100, top: -1080, right: 2020, bottom: 0 };
    let s = Strip::new(LAPTOP, &[above, LAPTOP], true);
    assert_eq!(s.screens(), &[LAPTOP]);
}

#[test]
fn a_new_screen_on_the_left_keeps_pets_where_they_are() {
    let one = Strip::new(LAPTOP, &[LAPTOP], true);
    let two = Strip::new(LAPTOP, &[LAPTOP, LEFT], true);
    assert_eq!(two.shift_from(&one, 2), 640.0);
    assert_eq!(one.shift_from(&two, 2), -640.0);
}

#[test]
fn each_window_gets_its_own_columns() {
    let a = Screen { left: 0, top: 0, right: 2, bottom: 100 };
    let b = Screen { left: 2, top: 0, right: 5, bottom: 90 };
    let s = Strip::new(a, &[a, b], true);
    // 5 x 2 pixels, every pixel carries its column number.
    let buf: Vec<u8> = (0..2).flat_map(|_| (0..5u8).flat_map(|x| [x; 4])).collect();
    let cols = |v: Vec<u8>| v.chunks(4).map(|p| p[0]).collect::<Vec<_>>();
    assert_eq!(cols(s.slice(&buf, 0)), vec![0, 1, 0, 1]);
    assert_eq!(cols(s.slice(&buf, 1)), vec![2, 3, 4, 2, 3, 4]);
}
