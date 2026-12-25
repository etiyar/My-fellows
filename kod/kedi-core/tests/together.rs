//! The "Together" buttons: whatever everybody does at the moment, the scene plays.
use kedi_core::ball::Ball;
use kedi_core::behavior::together::{offers, Reason, Status, Together};
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::{ObjEvent, World};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::{CatSettings, FlightArea, Settings};
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::{Arc, OnceLock};

const PETS: [&str; 4] = ["hanim", "refik", "bal", "ejderya"];

fn packs() -> &'static Vec<Arc<Pack>> {
    static P: OnceLock<Vec<Arc<Pack>>> = OnceLock::new();
    P.get_or_init(|| PETS.iter().map(|p| Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{p}/paketler/temel"))).0)).collect())
}

struct Desk {
    cats: Vec<Cat>,
    world: World,
    ball: Option<Ball>,
    hi: f32,
}

impl Desk {
    /// All four with the settings of a new user, but this size (30 = as big as the world), after some life of their own.
    fn new(width: f32, size: u8, seed: u64) -> Desk {
        let mut s = Settings::default();
        s.ensure_objects();
        let mut r = Rng::new(seed * 7919 + 1);
        for p in PETS {
            s.cats.insert(p.into(), CatSettings { size: Some(size), ..CatSettings::default() });
        }
        let mut cats: Vec<Cat> = PETS
            .iter()
            .zip(packs())
            .enumerate()
            .map(|(i, (n, p))| Cat::new(n, p.clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed * 31 + i as u64), 60.0 + r.next_f32() * (width - 120.0)))
            .collect();
        kedi_core::uygula::apply(&mut cats, &s, &s.effective(&kedi_core::modlar::Context { minute: 720, weekday: 1, app: None }), 1040);
        let mut world = World::new();
        world.sync(&s, true, 56.0, width - 56.0);
        let mut d = Desk { cats, world, ball: None, hi: width - 56.0 };
        for _ in 0..500 + seed * 77 {
            d.tick(None);
        }
        d
    }

    fn tick(&mut self, show: Option<&mut Together>) -> Option<Status> {
        let dt = 40;
        let hand = show.as_ref().is_some_and(|s| s.holds_ball());
        let st = show.map(|s| s.tick(&mut self.cats, &mut self.world, &mut self.ball, dt, 56.0, self.hi));
        if let Some(b) = self.ball.as_mut().filter(|_| !hand) {
            b.update(dt, 20.0, self.hi + 36.0);
        }
        let near = self.ball.as_ref().and_then(|b| (0..self.cats.len()).min_by(|i, j| (self.cats[*i].x - b.x()).abs().total_cmp(&(self.cats[*j].x - b.x()).abs())));
        self.world.update(dt, 56.0, self.hi);
        let infos = self.world.infos();
        for (i, c) in self.cats.iter_mut().enumerate() {
            c.feed_ball(self.ball.as_ref().map(|b| b.info()), Some(i) == near);
            c.feed_objects(&infos);
        }
        update_all(&mut self.cats, dt, 56.0, self.hi);
        for c in self.cats.iter_mut() {
            for e in c.take_object_events() {
                match e {
                    ObjEvent::Consumed(id) => self.world.consume(&id),
                    ObjEvent::Startle(id, x) => self.world.startle(&id, x as f32),
                    ObjEvent::Rise(id, x) => self.world.rise(&id, x as f32),
                }
            }
        }
        if let Some(b) = self.ball.as_mut() {
            b.follow(self.cats.iter().find_map(|c| c.ball_hold()), dt);
        }
        st
    }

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
    assert_eq!(roots().len(), 11, "{:?}", roots());
    let mut bad = Vec::new();
    // Full size on a full HD screen, small pets, and a bigger screen.
    for (width, size) in [(640.0, 30u8), (640.0, 10), (853.0, 20)] {
        for root in roots() {
            let n = 25;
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
