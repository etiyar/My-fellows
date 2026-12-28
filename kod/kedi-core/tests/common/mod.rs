//! A desk with all pets, as a new user has it.
#![allow(dead_code)]
use kedi_core::ball::Ball;
use kedi_core::behavior::together::{Status, Together};
use kedi_core::behavior::{update_all, Cat};
use kedi_core::dene::{Note, Tryout};
use kedi_core::objeler::{ObjEvent, World};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::{CatSettings, Settings};
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub const PETS: [&str; 5] = ["hanim", "refik", "bal", "ejderya", "berk"];

pub fn packs() -> &'static Vec<Arc<Pack>> {
    static P: OnceLock<Vec<Arc<Pack>>> = OnceLock::new();
    P.get_or_init(|| PETS.iter().map(|p| Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{p}/paketler/temel"))).0)).collect())
}

const DT: u32 = 40;

pub struct Desk {
    pub cats: Vec<Cat>,
    pub world: World,
    pub ball: Option<Ball>,
    pub hi: f32,
}

impl Desk {
    /// All with the settings of a new user, but this size (30 = as big as the world), after some life of their own.
    pub fn new(width: f32, size: u8, seed: u64) -> Desk {
        Desk::made(width, size, seed, false)
    }

    /// With every object switched on.
    pub fn with_objects(width: f32, size: u8, seed: u64) -> Desk {
        Desk::made(width, size, seed, true)
    }

    fn made(width: f32, size: u8, seed: u64, objects: bool) -> Desk {
        let mut s = Settings { screen: 3.0, ..Settings::default() };
        s.ensure_objects();
        for o in s.objects.iter_mut() {
            o.enabled |= objects;
        }
        let mut r = Rng::new(seed * 7919 + 1);
        for p in PETS {
            s.cats.insert(p.into(), CatSettings { size_pct: Some((size as f32 * 10.0 / 3.0).round() as u16), ..CatSettings::default() });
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

    pub fn tick(&mut self, show: Option<&mut Together>) -> Option<Status> {
        let hand = show.as_ref().is_some_and(|s| s.holds_ball());
        let st = show.map(|s| s.tick(&mut self.cats, &mut self.world, &mut self.ball, DT, 56.0, self.hi));
        self.go_on(hand);
        st
    }

    pub fn try_tick(&mut self, t: &mut Tryout) -> Option<Note> {
        let hand = t.holds_ball();
        let note = t.tick(&mut self.cats, &mut self.world, &mut self.ball, DT, 56.0, self.hi);
        self.go_on(hand);
        note
    }

    fn go_on(&mut self, hand: bool) {
        let dt = DT;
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
                    ObjEvent::Ignite(id) => self.world.ignite(&id),
                    ObjEvent::Douse(x) => self.world.douse(x as f32),
                }
            }
        }
        if let Some(b) = self.ball.as_mut() {
            b.follow(self.cats.iter().find_map(|c| c.ball_hold()), dt);
        }
    }
}
