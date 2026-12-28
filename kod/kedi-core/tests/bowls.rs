//! Eating and drinking happen where the food is: the mouth is over the middle of the bowl.
use kedi_core::behavior::Cat;
use kedi_core::objeler::{ObjInfo, World};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::{Arc, OnceLock};

const PETS: [&str; 5] = ["hanim", "refik", "bal", "ejderya", "berk"];
const LO: f32 = 56.0;
const HI: f32 = 1864.0;
/// So many px of the world the mouth may be beside the middle.
const NEAR: f32 = 3.5;

fn packs() -> &'static Vec<Arc<Pack>> {
    static P: OnceLock<Vec<Arc<Pack>>> = OnceLock::new();
    P.get_or_init(|| PETS.iter().map(|p| Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{p}/paketler/temel"))).0)).collect())
}

struct Table {
    c: Cat,
    id: &'static str,
    clip: &'static str,
    size: f32,
    at: f32,
}

impl Table {
    /// Pet `i` of this size at `x`, one bowl (food or water) of that size at `at`.
    fn new(i: usize, pet: f32, x: f32, water: bool, size: f32, at: f32, seed: u64) -> Table {
        let mut c = Cat::new(PETS[i], packs()[i].clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
        c.set_size_ratio(pet * if PETS[i] == "bal" { 25.0 / 30.0 } else { 1.0 });
        let (id, clip) = if water { ("su", "drink") } else { ("mama", "eat") };
        c.request_action(clip);
        Table { c, id, clip, size, at }
    }

    /// The bowl as the shells tell it.
    fn bowl(&self) -> Vec<ObjInfo> {
        let mut s = Settings::default();
        s.ensure_objects();
        for o in s.objects.iter_mut() {
            o.enabled = o.id == self.id;
            o.x = (self.at - LO) / (HI - LO);
            o.size_pct = Some((self.size * 100.0) as u16);
        }
        let mut w = World::new();
        w.sync(&s, true, LO, HI);
        w.infos()
    }

    /// Something is different: the frame on the screen may end, but there is no other bite.
    fn lifts_its_head(&mut self) {
        let before = self.c.clip_name().to_string();
        let bowl = self.bowl();
        self.c.feed_objects(&bowl);
        for _ in 0..14 {
            self.c.update(20, LO, HI);
        }
        assert_ne!(self.c.clip_name(), before);
    }

    /// Lives on for so long, and until it eats if `until`. The mouth has to be right in every frame of eating.
    fn run(&mut self, ms: u32, until: bool) -> bool {
        let bowl = self.bowl();
        for _ in 0..ms / 20 {
            self.c.feed_objects(&bowl);
            self.c.update(20, LO, HI);
            if self.c.clip_name().starts_with(self.clip) {
                let c = &self.c;
                let mouth = c.x + c.current_clip().unwrap().bite.expect("measured")[0] * c.size_ratio();
                assert!((mouth - self.at).abs() <= NEAR, "{} {} at {}: the mouth is {:.1} px beside the bowl", c.name, c.clip_name(), self.at, mouth - self.at);
                if until {
                    return true;
                }
            }
        }
        false
    }
}

#[test]
fn the_mouth_is_measured_the_same_on_both_sides() {
    for p in packs() {
        for clip in ["eat", "drink"] {
            let [l, r] = ["left", "right"].map(|s| p.get(&format!("{clip}_{s}")).unwrap().bite.unwrap());
            assert!(r[0] > 20.0 && (l[0] + r[0]).abs() <= 1.0 && r[1] < 30.0, "{clip} {l:?} {r:?}");
        }
    }
}

#[test]
fn every_pet_eats_out_of_the_bowl_whatever_the_sizes() {
    for i in 0..PETS.len() {
        for pet in [0.5, 0.75, 1.0, 1.5, 2.0, 3.0] {
            for size in [0.5, 1.0, 1.5, 3.0] {
                // From far, from close by, and standing in the middle of the bowl; on both sides.
                for (n, off) in [-500.0f32, -60.0, -20.0, 0.0, 9.0, 45.0, 700.0].into_iter().enumerate() {
                    let water = n % 2 == 0;
                    let mut t = Table::new(i, pet, 900.0 + off, water, size, 900.0, n as u64 + 1);
                    assert!(t.run(60_000, true), "{} {pet} bowl {size} from {off}: {}", PETS[i], t.c.clip_name());
                }
            }
        }
    }
}

#[test]
fn also_where_the_screen_ends() {
    for i in 0..PETS.len() {
        for pet in [0.5, 1.0, 3.0] {
            for at in [LO, LO + 25.0, HI - 25.0, HI] {
                for from in [LO, 300.0, HI] {
                    let mut t = Table::new(i, pet, from, at > 900.0, 1.0, at, 3);
                    // A small dragon has a long way.
                    assert!(t.run(150_000, true), "{} {pet} at {at} from {from}: {}", PETS[i], t.c.clip_name());
                }
            }
        }
    }
}

#[test]
fn a_bowl_that_moves_is_followed() {
    for i in 0..PETS.len() {
        for (n, to) in [905.0f32, 930.0, 1200.0, 500.0].into_iter().enumerate() {
            // On the way to it.
            let mut t = Table::new(i, 1.0, 300.0, n % 2 == 0, 1.0, 900.0, 5);
            t.run(2500, false);
            t.at = to;
            assert!(t.run(60_000, true), "{} on the way, to {to}", PETS[i]);
            // And while it eats: the head comes up before the next bite is taken.
            t.at = to + 40.0;
            t.lifts_its_head();
            assert!(t.run(60_000, true), "{} from the bowl, to {}", PETS[i], t.at);
            // It grows while it eats.
            t.c.set_size_ratio(1.5);
            t.lifts_its_head();
            assert!(t.run(60_000, true), "{} bigger", PETS[i]);
            // Taken away: nobody eats from nothing.
            let clip = t.clip;
            for _ in 0..500 {
                t.c.feed_objects(&[]);
                t.c.update(20, LO, HI);
            }
            assert!(!t.c.clip_name().starts_with(clip));
        }
    }
}
