//! The "Together" buttons: whatever everybody does at the moment, the scene plays.
mod common;
use common::{packs, Desk};
use kedi_core::behavior::together::{offers, Reason, Status, Together};
use kedi_core::settings::FlightArea;

impl Desk {
    /// (did the drawing come, after how many seconds)
    fn play(&mut self, root: &str) -> (Result<(), Reason>, f32) {
        let mut show = match Together::new(&mut self.cats, root, None, 56.0, self.hi) {
            Ok(s) => s,
            Err(e) => return (Err(e), 0.0),
        };
        let (mut seen, mut t) = (None, 0.0);
        loop {
            t += 0.04;
            let st = self.tick(Some(&mut show)).unwrap();
            if seen.is_none() && self.cats.iter().any(|c| c.clip_name().starts_with(root)) {
                seen = Some(t);
            }
            match st {
                Status::Over => return (seen.map(|_| ()).ok_or(Reason::Stuck), seen.unwrap_or(t)),
                Status::Failed(r) => return (seen.map(|_| ()).ok_or(r), t),
                _ => assert!(t < 200.0, "{root} never ends"),
            }
        }
    }
}

fn roots() -> Vec<String> {
    let mut v: Vec<String> = packs().iter().flat_map(|p| offers(p)).map(|o| o.root).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn every_button_plays_nearly_every_time() {
    assert_eq!(roots().len(), 14, "{:?}", roots());
    let mut bad = Vec::new();
    // Full size on a full HD screen, small pets, and a bigger screen.
    for (width, size) in [(640.0, 30u8), (640.0, 10), (853.0, 20), (1920.0, 30)] {
        for root in roots() {
            let n = 6;
            let (mut ok, mut longest, mut sum, mut why) = (0, 0.0f32, 0.0, Vec::new());
            for seed in 1..=n {
                let (r, t) = Desk::new(width, size, seed).play(&root);
                match r {
                    Ok(()) => {
                        ok += 1;
                        sum += t;
                        longest = longest.max(t);
                    }
                    Err(e) => why.push(e),
                }
            }
            println!("{width} {size} {root}: {ok}/{n}, mean {:.0} s, longest {longest:.0} s {why:?}", sum / ok.max(1) as f32);
            // The butterfly has a will of its own.
            if ok * 100 < n * if root == "catch" { 80 } else { 95 } {
                bad.push(format!("{width} {size} {root} {ok}/{n}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn it_says_why_it_cannot_play() {
    let mut d = Desk::new(640.0, 30, 3);
    d.cats[1].set_active(false);
    assert_eq!(d.play("mount").0, Err(Reason::Absent("refik".into())));
    d.cats[1].set_active(true);
    d.cats[1].set_size_ratio(0.5);
    assert_eq!(d.play("yinyang").0, Err(Reason::Sizes("hanim".into(), "refik".into())));
    d.cats[1].set_size_ratio(1.0);
    assert_eq!(FlightArea::default(), FlightArea::Low);
    d.cats[3].set_max_alt(0.0);
    assert_eq!(d.play("mount").0, Err(Reason::Flight("ejderya".into())));
    d.cats.iter_mut().for_each(|c| c.set_scenes(false));
    assert_eq!(d.play("yinyang").0, Err(Reason::ScenesOff));
}

#[test]
fn what_was_brought_for_the_show_goes_away_again() {
    let mut d = Desk::new(640.0, 30, 5);
    let before = d.world.objs.len();
    d.play("snatch").0.unwrap();
    assert!(d.ball.is_none());
    d.play("catch").0.unwrap();
    for _ in 0..1600 {
        d.tick(None);
    }
    assert_eq!(d.world.objs.len(), before);
}

#[test]
fn every_label_has_its_english() {
    let en: std::collections::HashMap<String, String> = serde_json::from_str(include_str!("../data/dil/en.json")).unwrap();
    for o in packs().iter().flat_map(|p| offers(p)) {
        assert!(en.contains_key(&o.label), "{}", o.label);
    }
}
