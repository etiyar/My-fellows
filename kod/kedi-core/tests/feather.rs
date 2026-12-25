//! The feather with the real packs: the clip fits its height and the paw is on it in the hit frame.
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

fn pack(name: &str) -> Arc<Pack> {
    Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{name}/paketler/temel"))).0)
}

/// Sends the pet to a feather that hangs still. Returns the hit clip and whether the paw touched it.
fn hit(name: &str, from: f32, lift: f32, size: f32) -> (String, bool) {
    let mut c = Cat::new(name, pack(name), Params::from_temperament(&Temperament::dengeli()), Rng::new(5), from);
    c.set_size_ratio(size);
    c.set_prey(Some((500.0, lift)));
    c.bat(500.0);
    let (mut clip, mut touched) = (String::new(), false);
    for _ in 0..1500 {
        c.set_prey(Some((500.0, lift)));
        c.update(10, 0.0, 1000.0);
        let root = c.clip_name().split('_').next().unwrap().to_string();
        if ["bat", "pin", "reach", "ballhit", "swat"].contains(&root.as_str()) {
            clip = root;
            touched |= c.paw_hits(500.0, lift);
        } else if !clip.is_empty() {
            break;
        }
    }
    (clip, touched)
}

#[test]
fn the_height_of_the_feather_picks_the_clip_and_the_paw_meets_it() {
    for pet in ["refik", "hanim"] {
        for size in [0.7, 1.0, 1.5] {
            for from in [250.0, 750.0] {
                for (lift, want) in [(5.0, "pin"), (50.0, "bat")] {
                    let got = hit(pet, from, lift * size, size);
                    assert_eq!(got, (want.to_string(), true), "{pet} size {size} from {from} lift {lift}");
                }
            }
        }
        assert_eq!(hit(pet, 250.0, 180.0, 1.0).0, "reach", "{pet}: high up it stands");
    }
}

#[test]
fn a_feather_right_at_the_chest_is_hit_with_the_older_clips() {
    let got = hit("refik", 485.0, 5.0, 1.0);
    assert_eq!(got, ("ballhit".to_string(), true));
}

#[test]
fn a_pet_without_the_new_clips_still_plays() {
    let got = hit("bal", 250.0, 5.0, 1.0).0;
    assert!(got != "pin" && got != "bat", "{got}");
}

#[test]
fn the_pin_goes_through_the_half_risen_frame() {
    let mut c = Cat::new("refik", pack("refik"), Params::from_temperament(&Temperament::dengeli()), Rng::new(5), 250.0);
    c.set_prey(Some((500.0, 5.0)));
    c.bat(500.0);
    let mut seen: Vec<(String, u32)> = Vec::new();
    for _ in 0..1500 {
        c.set_prey(Some((500.0, 5.0)));
        c.update(10, 0.0, 1000.0);
        let now = (c.clip_name().to_string(), c.frame_index());
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    let first = seen.iter().position(|f| f.0 == "pin_right").expect("no pin");
    let after = seen.iter().skip(first).position(|f| f.0 != "pin_right").unwrap() + first;
    let half = ("stand_right".to_string(), 1);
    assert_eq!((&seen[first - 1], &seen[after]), (&half, &half));
    assert_eq!(seen[after + 1], ("stand_right".to_string(), 0));
}
