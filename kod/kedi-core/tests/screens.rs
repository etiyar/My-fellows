use kedi_core::layout::{strip, Monitor, Rect};

fn mon(l: i32, t: i32, w: i32, h: i32, primary: bool) -> Monitor {
    Monitor { bounds: Rect { l, t, r: l + w, b: t + h }, work: Rect { l, t, r: l + w, b: t + h - 40 }, primary }
}

#[test]
fn neighbours_on_both_sides_form_one_strip_left_to_right() {
    let s = strip(&[mon(0, 0, 1920, 1080, true), mon(1920, 0, 1280, 1024, false), mon(-1600, 100, 1600, 900, false)], true);
    assert_eq!((s.left(), s.right(), s.primary), (-1600, 3200, 1));
    assert_eq!(s.screens.iter().map(|r| r.b).collect::<Vec<_>>(), vec![960, 1040, 984]);
}

#[test]
fn stacked_and_detached_screens_are_left_out() {
    let s = strip(&[mon(0, 0, 1920, 1080, true), mon(0, -1080, 1920, 1080, false), mon(4000, 0, 800, 600, false)], true);
    assert_eq!(s.screens.len(), 1);
}

#[test]
fn switched_off_keeps_the_primary_only() {
    let s = strip(&[mon(-800, 0, 800, 600, false), mon(0, 0, 1920, 1080, true)], false);
    assert_eq!((s.left(), s.right(), s.screens.len()), (0, 1920, 1));
}

#[test]
fn a_point_belongs_to_its_screen_or_the_nearest_one() {
    let s = strip(&[mon(0, 0, 1920, 1080, true), mon(1920, 0, 1280, 1024, false)], true);
    assert_eq!((s.at(-50), s.at(0), s.at(1919), s.at(1920), s.at(9999)), (0, 0, 0, 1, 1));
}

#[test]
fn no_monitor_information_gives_a_default_screen() {
    let s = strip(&[], true);
    assert_eq!((s.left(), s.right(), s.screens.len()), (0, 1920, 1));
}

#[test]
fn a_screen_gets_its_own_columns_of_the_wide_picture() {
    // 4 x 2 pixels, one byte per pixel channel set: column index in every channel.
    let buf: Vec<u8> = (0..2).flat_map(|_| (0u8..4).flat_map(|x| [x; 4])).collect();
    let part = kedi_core::layout::columns(&buf, 4, 1, 2);
    assert_eq!(part, [[1u8; 4], [2; 4], [1; 4], [2; 4]].concat());
    assert_eq!(kedi_core::layout::columns(&buf, 4, 3, 5).len(), 5 * 2 * 4);
}
