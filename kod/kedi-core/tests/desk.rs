//! The desk without a window: what a new shell gets for free.
use kedi_core::desk::{Desk, Input};
use kedi_core::dene::Note;
use kedi_core::panel::{Panel, PanelEvent};
use kedi_core::settings::{Frequency, Settings};
use std::path::Path;

fn desk() -> Desk {
    let mut s = Settings::default();
    s.scenes = false; // nobody comes in from the edge: they are there at once
    Desk::new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler"), s, 1920, 1040, 7)
}

fn input(x: i32, y: i32, down: bool) -> Input {
    Input { cursor: (x, y), down, minute: 700, weekday: 2, date: (2026, 12, 26), ..Default::default() }
}

fn run(d: &mut Desk, ms: u32, i: &Input) {
    for _ in 0..ms / 40 {
        d.tick(40, i);
    }
}

/// Somewhere on the pet, in screen pixels.
fn on(d: &Desk, k: usize) -> (i32, i32) {
    (d.cats[k].x as i32, 1040 - 30)
}

#[test]
fn it_draws_the_floor_and_only_when_something_has_changed() {
    let mut d = desk();
    d.tick(40, &input(0, 0, false));
    let p = d.picture().expect("the first picture");
    assert_eq!((p.x, p.w, p.y + p.h), (0, 1920, 1040));
    assert!(p.bgra.chunks(4).any(|c| c[3] == 255));
    assert!(d.picture().is_none(), "the same again");
    run(&mut d, 60_000, &input(0, 0, false));
    assert!(d.picture().is_some());
    d.resize(1280, 700);
    assert_eq!(d.picture().map(|p| (p.w, p.y + p.h)), Some((1280, 700)));
}

#[test]
fn a_pet_is_clicked_carried_and_let_go() {
    let mut d = desk();
    d.tick(40, &input(0, 0, false));
    let k = d.cats.iter().position(|c| c.name == "hanim").unwrap();
    let (x, y) = on(&d, k);
    d.tick(40, &input(x, y, false));
    assert!(d.touchable(), "the mouse is on it");
    run(&mut d, 400, &input(x, y, true));
    d.tick(40, &input(x + 60, y - 500, true));
    run(&mut d, 1500, &input(x + 60, y - 500, true));
    assert!(d.cats[k].is_held() && d.is_lively());
    assert_eq!(d.picture().map(|p| p.h), Some(1040), "it may be anywhere on the screen");
    run(&mut d, 9000, &input(0, 0, false));
    assert!(!d.cats[k].is_held() && !d.touchable());
}

#[test]
fn every_scene_for_several_plays_with_the_sizes_they_come_with() {
    // The same world on a full HD screen, a 4K one at 150 %, and with everything three times as big.
    for (w, h, screen, size_pct) in [(1920, 1040, 1.0, 100), (3840, 2080, 1.5, 100), (3000, 1040, 1.0, 300)] {
        scenes_play(w, h, Settings { screen, size_pct, ..Settings::default() });
    }
}

fn scenes_play(w: i32, h: i32, s: Settings) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut d = Desk::new(&root, s, w, h, 7);
    let mut s = d.settings.clone();
    s.cats.values_mut().for_each(|c| c.enabled = true);
    d.on_event(PanelEvent::Enabled(0, true), &s);
    for root in ["hello", "rough", "backnap", "pile", "welcome"] {
        d.on_event(PanelEvent::Together(root.into()), &s);
        let mut played = false;
        for _ in 0..60_000 / 40 {
            d.tick(40, &input(0, 0, false));
            if let Some(Note::Failed(why)) = &d.note {
                panic!("{root}: {why:?}");
            }
            played |= d.note == Some(Note::Playing);
            if played {
                break;
            }
        }
        assert!(played, "{root}");
    }
    // Stopped halfway: the text about it goes away.
    d.on_event(PanelEvent::TestCycle(Vec::new()), &s);
    d.tick(40, &input(0, 0, false));
    assert_eq!(d.note, Some(Note::Over));
}

#[test]
fn another_size_leaves_everybody_where_it_is() {
    let mut d = desk();
    run(&mut d, 3000, &input(0, 0, false));
    let at = |d: &Desk, k: f32| d.cats.iter().map(|c| c.x * k).collect::<Vec<_>>();
    let before = at(&d, 1.0);
    let mut s = d.settings.clone();
    s.size_pct = 300;
    d.on_event(PanelEvent::GeneralSize(300), &s);
    let after = at(&d, 3.0);
    assert!(before.iter().zip(&after).all(|(a, b)| (a - b).abs() < 1.0), "{before:?} {after:?}");
    assert!(d.cats.iter().all(|c| c.size_ratio() == c.proportion), "everybody has grown with the world");
    d.set_screen_scale(2.0);
    assert_eq!(d.settings.world_scale(), 6.0);
    // The settings window knows nothing about the screen.
    d.on_event(PanelEvent::GeneralSize(300), &Settings { screen: 1.0, ..s });
    assert_eq!(d.settings.world_scale(), 6.0);
}

#[test]
fn the_panel_and_the_desk_agree() {
    let mut d = desk();
    let mut p = Panel::new(&d.settings, &d.infos(), false);
    assert!(d.thumbs().iter().all(Option::is_some));
    let mut s = p.settings().clone();
    s.ball_play = Frequency::Often;
    s.cat_mut("bal").enabled = true;
    p.sync(&s, false);
    assert_eq!(d.on_event(PanelEvent::BallPlay(Frequency::Often), p.settings()), None);
    d.tick(40, &input(0, 0, false));
    assert!(d.ball_picture().is_some());
    assert!(d.cats.iter().find(|c| c.name == "bal").unwrap().is_active());
    // Only the shell can open folders.
    assert_eq!(d.on_event(PanelEvent::AddCharacter, p.settings()), Some(PanelEvent::AddCharacter));
    let i = d.cats.iter().position(|c| c.name == "hanim").unwrap();
    d.on_event(PanelEvent::Test(vec![(i, "stretch")]), p.settings());
    let mut seen = false;
    for _ in 0..500 {
        d.tick(40, &input(0, 0, false));
        seen |= d.cats[i].clip_name().starts_with("stretch");
    }
    assert!(seen);
}
