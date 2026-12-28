//! Drawn scenes and effects with the real packs.
use kedi_core::behavior::{update_all, Cat};
use kedi_core::fx::Kind;
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

fn cat(name: &str, x: f32, seed: u64) -> Cat {
    let pack = Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{name}/paketler/temel"))).0;
    Cat::new(name, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x)
}

/// Every clip that carries a scene, without the side. Scenes with the ball are in `ballgame.rs`.
fn scene_names(c: &Cat) -> Vec<String> {
    let mut v: Vec<String> = c
        .pack
        .clips
        .iter()
        .filter(|(_, k)| k.scene.as_ref().is_some_and(|s| s.weight > 0.0 && s.role.as_deref() != Some("balloon") && s.guests.is_empty() && s.ball.is_empty()))
        .map(|(n, _)| n.trim_end_matches("_right").trim_end_matches("_left").to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn every_scene_for_one_plays_and_ends_sitting() {
    for pet in ["hanim", "refik", "bal", "ejderya"] {
        for name in scene_names(&cat(pet, 500.0, 1)) {
            let mut c = [cat(pet, 500.0, 1)];
            c[0].request_scene(&name);
            let (mut played, mut done) = (false, false);
            for _ in 0..6000 {
                update_all(&mut c, 20, 0.0, 1000.0);
                let now = c[0].clip_name().starts_with(&name);
                played |= now;
                done |= played && !now && c[0].clip_name().starts_with("sit_");
            }
            assert!(played && done, "{pet} {name}: played {played}, back to sitting {done}");
        }
    }
}

/// Runs until the drawing for two is on the screen. Returns (host, guest).
fn two(name: &str, host: &str, guest: &str) -> Vec<Cat> {
    let mut c = vec![cat(host, 300.0, 1), cat(guest, 520.0, 2)];
    c[0].request_scene(name);
    for _ in 0..3000 {
        update_all(&mut c, 20, 0.0, 1000.0);
        if c[0].clip_name().starts_with(name) {
            break;
        }
    }
    c
}

#[test]
fn the_guest_is_hidden_exactly_as_long_as_the_drawing_shows_it() {
    let mut c = two("yinyang", "hanim", "refik");
    assert!(c[0].clip_name().starts_with("yinyang"), "{}", c[0].clip_name());
    let mut frames = 0;
    while c[0].clip_name().starts_with("yinyang") {
        assert!(c[1].is_hidden() && c[1].current_clip().is_none());
        update_all(&mut c, 20, 0.0, 1000.0);
        frames += 1;
        assert!(frames < 6000);
    }
    update_all(&mut c, 20, 0.0, 1000.0);
    assert!(!c[1].is_hidden() && c[1].current_clip().is_some());
}

#[test]
fn a_host_that_is_picked_up_or_stroked_gives_the_guest_back() {
    for way in ["grab", "pet", "off"] {
        let mut c = two("yinyang", "hanim", "refik");
        assert!(c[1].is_hidden(), "{way}");
        match way {
            "grab" => {
                let x = c[0].x;
                c[0].grab(x, 60.0)
            }
            "pet" => {
                // One tap strokes them in their sleep, the second wakes the host.
                c[0].pet();
                for _ in 0..50 {
                    update_all(&mut c, 20, 0.0, 1000.0);
                }
                assert!(c[1].is_hidden() && c[0].is_stroked() && c[0].clip_name().starts_with("yinyang"));
                kedi_core::etkilesim::apply(&mut c[0], kedi_core::etkilesim::Gesture::Play);
            }
            _ => c[0].set_active(false),
        }
        for _ in 0..5 {
            update_all(&mut c, 20, 0.0, 1000.0);
        }
        assert!(!c[1].is_hidden(), "{way}: the guest stayed away");
    }
}

#[test]
fn an_absent_guest_or_scenes_switched_off_start_nothing() {
    for off in [false, true] {
        let mut c = vec![cat("hanim", 300.0, 1), cat("refik", 520.0, 2)];
        if off {
            c[0].set_scenes(false);
        } else {
            c[1].set_active(false);
        }
        c[0].request_scene("yinyang");
        for _ in 0..3000 {
            update_all(&mut c, 20, 0.0, 1000.0);
            assert!(!c[0].clip_name().starts_with("yinyang"));
        }
    }
}

fn with_box(name: &str, x: f32) -> (Cat, World) {
    let mut s = Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        o.enabled = o.id == "kutu";
        o.x = 0.5;
    }
    let mut w = World::new();
    w.sync(&s, true, 0.0, 1000.0);
    let mut c = cat(name, x, 3);
    c.feed_objects(&w.infos());
    c.request_action("box");
    (c, w)
}

#[test]
fn the_way_into_the_box_and_out_is_drawn_from_both_sides() {
    for pet in ["hanim", "refik"] {
        for x in [200.0, 800.0] {
            let (mut c, w) = with_box(pet, x);
            let mut seen: Vec<String> = Vec::new();
            for _ in 0..4000 {
                c.feed_objects(&w.infos());
                c.update(20, 0.0, 1000.0);
                let n = c.clip_name().split('_').next().unwrap().to_string();
                if seen.last() != Some(&n) {
                    seen.push(n);
                }
                if seen.iter().any(|s| s == "boxout") && c.inside().is_none() && c.clip_name().starts_with("sit") {
                    break;
                }
            }
            let at = |n: &str| seen.iter().position(|s| s == n).unwrap_or_else(|| panic!("{pet} from {x}: no {n} in {seen:?}"));
            assert!(at("boxin") < at("boxout"), "{seen:?}");
            assert!(c.lift() < 0.1 && (c.x - 500.0).abs() > 60.0, "{pet} stands next to the box: {}", c.x);
        }
    }
}

/// Nobody sits down in front of the box and rises into it: beside it on a free side, then over the rim or by the drawing.
#[test]
fn everybody_goes_into_the_box_from_its_side() {
    for pet in ["hanim", "refik", "ejderya", "berk"] {
        for x in [60.0, 380.0, 470.0, 530.0, 620.0, 940.0] {
            let (mut c, w) = with_box(pet, x);
            let mut last = (c.x, c.lift());
            let mut came = false;
            for _ in 0..3000 {
                c.feed_objects(&w.infos());
                c.update(20, 0.0, 1000.0);
                if c.inside().is_some() || c.lift() > 0.0 {
                    came = true;
                    break;
                }
                last = (c.x, c.lift());
            }
            assert!(came, "{pet} from {x} never got into the box");
            assert!((last.0 - 500.0).abs() > 70.0, "{pet} from {x}: rises in front of the box at {}", last.0);
            // What it did beside the box does not melt away in another place.
            assert!(c.melting().is_none(), "{pet} from {x}: a ghost beside the box");
            // It comes out on the floor beside the box.
            for _ in 0..4000 {
                c.feed_objects(&w.infos());
                c.update(20, 0.0, 1000.0);
                if c.inside().is_none() && c.lift() <= 0.0 && !c.clip_name().starts_with("boxpeek") {
                    break;
                }
            }
            assert!(c.inside().is_none() && (c.x - 500.0).abs() > 70.0, "{pet} from {x} comes out at {}", c.x);
        }
    }
}

/// A foot or a wing of somebody in the box does not show beside the cardboard.
#[test]
fn nothing_hangs_out_beside_the_box() {
    use kedi_core::scene::render_scene;
    for pet in ["hanim", "refik", "ejderya", "berk"] {
        let (mut c, w) = with_box(pet, 200.0);
        c.set_effects(false, false);
        let mut looked = 0;
        for _ in 0..4000 {
            c.feed_objects(&w.infos());
            c.update(20, 0.0, 1000.0);
            if c.inside().is_none() {
                continue;
            }
            let o = w.objs.iter().find(|o| o.id == "kutu").unwrap();
            let rim = o.info().giris.unwrap().0 as i32;
            let full = render_scene(&[&c], Some(&w), 1000, 300, 1.0, 290, 100);
            let bare = render_scene(&[], Some(&w), 1000, 300, 1.0, 290, 100);
            let from = (290 - rim + 1) as usize * 4000;
            assert!(full[from..] == bare[from..], "{pet} {}.{} shows under the rim", c.clip_name(), c.frame_index());
            looked += 1;
        }
        assert!(looked > 50, "{pet} never sat in the box");
    }
}

#[test]
fn a_box_pulled_away_in_the_middle_leaves_the_pet_on_the_floor() {
    for stop in ["boxin", "sit_", "boxpeek", "boxout"] {
        let (mut c, w) = with_box("refik", 200.0);
        let mut climbed = false;
        for _ in 0..3000 {
            c.feed_objects(&w.infos());
            c.update(20, 0.0, 1000.0);
            climbed |= c.clip_name().starts_with("boxin");
            if climbed && c.clip_name().starts_with(stop) {
                break;
            }
        }
        for _ in 0..200 {
            c.feed_objects(&[]);
            c.update(20, 0.0, 1000.0);
        }
        assert!(c.inside().is_none() && c.lift() < 0.1, "{stop}: {} {}", c.clip_name(), c.lift());
        assert!(!c.clip_name().starts_with("box"), "{stop}: {}", c.clip_name());
    }
}

#[test]
fn signs_and_dust_appear_and_can_be_switched_off() {
    for on in [true, false] {
        let mut c = cat("refik", 300.0, 1);
        c.set_effects(on, on);
        c.pet();
        c.update(20, 0.0, 1000.0);
        assert_eq!(c.fx().has(Kind::Heart), on);
        c.request_action("run");
        let mut dust = false;
        for _ in 0..600 {
            c.update(20, 0.0, 1000.0);
            dust |= c.fx().has(Kind::Dust) && c.fx().has(Kind::Speed);
        }
        assert_eq!(dust, on);
        for _ in 0..400 {
            c.update(20, 0.0, 1000.0);
            assert!(c.fx().list.len() <= 48);
        }
    }
}

#[test]
fn effects_never_change_what_a_pet_does() {
    let run = |on: bool| {
        let mut c = cat("hanim", 400.0, 9);
        c.set_effects(on, on);
        (0..20_000)
            .map(|_| {
                c.update(20, 0.0, 1000.0);
                (c.clip_name().to_string(), c.x.to_bits())
            })
            .collect::<Vec<_>>()
    };
    assert!(run(true) == run(false));
}

#[test]
fn everybody_arrives_from_the_edge_at_its_own_place() {
    let mut c: Vec<Cat> = ["hanim", "refik", "bal", "ejderya"].iter().enumerate().map(|(i, n)| cat(n, 150.0 + 230.0 * i as f32, i as u64)).collect();
    let homes: Vec<f32> = c.iter().map(|c| c.x).collect();
    c[3].set_max_alt(250.0);
    for (i, c) in c.iter_mut().enumerate() {
        c.arrive(i);
    }
    let mut ways = vec![String::new(); 4];
    let mut outside = [false; 4];
    for _ in 0..900 {
        update_all(&mut c, 20, 0.0, 1000.0);
        for (i, c) in c.iter().enumerate() {
            outside[i] |= c.x < -20.0 || c.x > 1020.0;
            if ways[i].is_empty() && c.current_clip().is_some() && outside[i] {
                ways[i] = c.clip_name().split('_').next().unwrap().to_string();
            }
        }
    }
    assert!(outside.iter().all(|o| *o), "{outside:?}");
    assert_eq!(ways[3], "fly", "{ways:?}");
    for (c, home) in c.iter().zip(homes) {
        assert!((0.0..=1000.0).contains(&c.x) && (c.x - home).abs() < 400.0, "{} {}", c.name, c.x);
    }
}

#[test]
fn a_sleeping_pet_shows_it() {
    let mut c = cat("hanim", 400.0, 1);
    c.request_action("sleep");
    let mut seen = false;
    for _ in 0..1500 {
        c.update(20, 0.0, 1000.0);
        seen |= c.fx().has(Kind::Sleep);
    }
    assert!(seen);
}

#[test]
fn a_pet_that_cannot_walk_is_simply_there() {
    let mut c = cat("refik", 300.0, 1);
    let mut p = (*c.pack).clone();
    p.clips.retain(|n, _| n == "sit_breath");
    c = Cat::new("refik", Arc::new(p), Params::from_temperament(&Temperament::dengeli()), Rng::new(1), 300.0);
    c.arrive(0);
    for _ in 0..200 {
        c.update(20, 0.0, 1000.0);
    }
    assert!(c.current_clip().is_some() && c.x == 300.0);
}

#[test]
fn an_interrupted_arrival_ends_inside() {
    for way in ["off", "try", "grab"] {
        let mut c = cat("refik", 300.0, 1);
        c.arrive(0);
        for _ in 0..10 {
            c.update(20, 0.0, 1000.0);
        }
        assert!(c.x < 0.0);
        match way {
            "off" => {
                c.set_active(false);
                c.set_active(true);
            }
            "try" => c.dene("yawn"),
            _ => {
                c.grab(20.0, 50.0);
                c.let_go();
            }
        }
        for _ in 0..100 {
            c.update(20, 0.0, 1000.0);
        }
        assert!((0.0..=1000.0).contains(&c.x), "{way}: {}", c.x);
    }
}

#[test]
fn a_host_that_is_switched_off_on_the_way_lets_the_guest_go() {
    let mut c = vec![cat("hanim", 100.0, 1), cat("refik", 480.0, 2)];
    c[0].request_scene("yinyang");
    for _ in 0..60 {
        update_all(&mut c, 20, 0.0, 1000.0);
    }
    c[0].set_active(false);
    let mut moved = false;
    for _ in 0..12_000 {
        update_all(&mut c, 20, 0.0, 1000.0);
        moved |= !c[1].clip_name().starts_with("sit_");
    }
    assert!(moved);
}

#[test]
fn the_guest_is_never_on_the_screen_twice() {
    for off in [true, false] {
        let mut c = two("yinyang", "hanim", "refik");
        if off {
            c[1].set_active(false);
        } else {
            c[1].dene("yawn");
        }
        for _ in 0..3 {
            update_all(&mut c, 20, 0.0, 1000.0);
        }
        assert!(!c[0].clip_name().starts_with("yinyang"), "off {off}");
    }
}

#[test]
fn only_one_pet_climbs_into_a_box() {
    for seed in 0..10 {
        let mut s = Settings::default();
        s.ensure_objects();
        for o in s.objects.iter_mut() {
            o.enabled = o.id == "kutu";
            o.x = 0.5;
        }
        let mut w = World::new();
        w.sync(&s, true, 0.0, 1000.0);
        let mut c = vec![cat("hanim", 200.0, seed), cat("refik", 800.0, seed + 50)];
        for c in c.iter_mut() {
            c.feed_objects(&w.infos());
        }
        c[0].request_action("box");
        for n in 0..1200 {
            if n == 50 {
                c[1].request_action("box");
            }
            for c in c.iter_mut() {
                c.feed_objects(&w.infos());
            }
            update_all(&mut c, 20, 0.0, 1000.0);
            assert!(!(c[0].inside().is_some() && c[1].inside().is_some()), "seed {seed}");
        }
    }
}

/// Every scene with guests in every pack: (host, clip root, guests).
fn shared() -> Vec<(String, String, Vec<String>)> {
    let mut out = Vec::new();
    for host in ["hanim", "refik", "bal", "ejderya"] {
        for (n, k) in &cat(host, 0.0, 1).pack.clips {
            // The ride goes on in the air: tests/air.rs.
            if let Some(s) = k.scene.as_ref().filter(|s| !s.guests.is_empty() && !n.starts_with("ride") && s.role.as_deref() != Some("ride")) {
                out.push((host.to_string(), n.clone(), s.guests.iter().map(|g| g.pet.clone()).collect()));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn every_shared_scene_plays_with_its_guests() {
    for (host, clip, guests) in shared() {
        let left = clip.ends_with("_left");
        let root = clip.trim_end_matches("_left").trim_end_matches("_right").to_string();
        // The host walks the way it looks in the scene.
        let mut c = vec![cat(&host, if left { 800.0 } else { 200.0 }, 1)];
        for (i, g) in guests.iter().enumerate() {
            // Whoever climbs up from behind is behind already.
            let dx = c[0].pack.get(&clip).and_then(|k| k.scene.as_ref()).map_or(0.0, |s| s.guests[i].dx);
            let x = if i == 0 && dx < 0.0 { if left { 960.0 } else { 40.0 } } else { 500.0 + 70.0 * i as f32 };
            c.push(cat(g, x, 2 + i as u64));
        }
        c[0].request_scene(&root);
        let (mut played, mut done) = (0, false);
        for _ in 0..12_000 {
            update_all(&mut c, 20, 0.0, 1000.0);
            if c[0].clip_name() == clip {
                played += 1;
                assert!(played < 3 || c[1..].iter().all(|g| g.is_hidden()), "{clip}: a guest is still drawn");
            } else if played > 0 {
                done = true;
                break;
            }
        }
        for _ in 0..3 {
            update_all(&mut c, 20, 0.0, 1000.0);
        }
        assert!(played > 20 && done, "{host} {clip}: {played} {done}");
        assert!(c.iter().all(|g| !g.is_hidden()), "{clip}: a guest stayed away");
    }
}

#[test]
fn a_dashing_pet_leaves_on_one_side_and_slides_to_a_stop_on_the_other() {
    let mut c = vec![cat("refik", 420.0, 1), cat("ejderya", 600.0, 2)];
    c[1].set_max_alt(250.0);
    c[0].request_action("tease");
    let mut seen: Vec<String> = Vec::new();
    let (mut out, mut burned) = (false, false);
    for _ in 0..3000 {
        update_all(&mut c, 20, 0.0, 1400.0);
        let n = c[0].clip_name().split('_').next().unwrap().to_string();
        if seen.last() != Some(&n) {
            seen.push(n);
        }
        out |= c[0].x < -60.0 || c[0].x > 1460.0;
        burned |= !c[1].yangin().yamalar.is_empty();
        if seen.iter().any(|s| s == "look") && c[0].clip_name().starts_with("sit") {
            break;
        }
    }
    let at = |n: &str| seen.iter().position(|s| s == n).unwrap_or_else(|| panic!("no {n} in {seen:?}"));
    assert!(at("fright") < at("panic") && at("panic") < at("brake") && at("brake") < at("look"), "{seen:?}");
    assert!(out && burned, "out {out}, burned {burned}");
    assert!((0.0..=1400.0).contains(&c[0].x));
}

#[test]
fn a_dare_without_an_answer_ends() {
    for way in ["off", "grab"] {
        let mut c = vec![cat("refik", 420.0, 1), cat("ejderya", 600.0, 2)];
        c[1].set_max_alt(250.0);
        c[0].request_action("tease");
        for _ in 0..3000 {
            update_all(&mut c, 20, 0.0, 1400.0);
            if c[1].clip_name().starts_with("takeoff") {
                break;
            }
        }
        if way == "off" {
            c[1].set_active(false);
        } else {
            c[1].grab(600.0, 90.0);
        }
        let mut sat = false;
        for _ in 0..1500 {
            update_all(&mut c, 20, 0.0, 1400.0);
            sat |= c[0].clip_name().starts_with("sit");
        }
        assert!(sat, "{way}: {}", c[0].clip_name());
    }
}

#[test]
fn the_sneeze_burns_a_moment_and_scares_who_sits_in_front() {
    let mut c = vec![cat("ejderya", 400.0, 1), cat("hanim", 500.0, 2), cat("refik", 300.0, 3)];
    c[0].request_scene("sneeze");
    let (mut flame, mut ran) = (false, false);
    for _ in 0..700 {
        update_all(&mut c, 20, 0.0, 1000.0);
        flame |= c[0].fx().has(Kind::Flame);
        ran |= c[1..].iter().any(|c| c.clip_name().starts_with("panic"));
    }
    assert!(flame && ran, "flame {flame}, ran {ran}");
}

#[test]
fn the_head_follows_the_feather() {
    for (lift, frame) in [(10.0, 0), (60.0, 1), (150.0, 2)] {
        let mut c = cat("refik", 300.0, 1);
        c.set_prey(Some((420.0, lift)));
        c.gaze(420.0);
        let mut seen = false;
        for _ in 0..200 {
            c.set_prey(Some((420.0, lift)));
            c.update(20, 0.0, 1000.0);
            if c.clip_name() == "follow_right" {
                seen = true;
                assert_eq!(c.frame_index(), frame);
            }
        }
        assert!(seen);
    }
}

#[test]
fn nobody_is_pulled_out_of_a_run_over_the_edge() {
    let mut c = vec![cat("refik", 420.0, 1), cat("ejderya", 600.0, 2)];
    c[1].set_max_alt(250.0);
    c[0].request_action("tease");
    let mut tried = 0;
    for _ in 0..3000 {
        update_all(&mut c, 20, 0.0, 1400.0);
        if c[0].clip_name().starts_with("panic") {
            tried += 1;
            assert!(c[0].start_pair("groom", kedi_core::pack::Facing::Left).is_none());
            assert_eq!(c[0].pair_mask(), 0);
        }
    }
    assert!(tried > 0 && (0.0..=1400.0).contains(&c[0].x));
}

#[test]
fn a_big_pet_is_gone_before_it_changes_the_side() {
    let mut c = vec![cat("refik", 700.0, 1), cat("ejderya", 1100.0, 2)];
    for k in &mut c {
        k.set_size_ratio(2.0);
    }
    c[1].set_max_alt(400.0);
    c[0].request_action("tease");
    let (mut last, mut jumped) = (c[0].x, false);
    for _ in 0..4000 {
        update_all(&mut c, 20, 56.0, 1864.0);
        if (c[0].x - last).abs() > 500.0 {
            jumped = true;
            let half = c[0].pack.get("panic_left").unwrap().frame_w as f32; // half a frame at size 2
            assert!(last + half <= 60.0 || last - half >= 1860.0, "still seen at {last}");
        }
        last = c[0].x;
    }
    assert!(jumped);
}

#[test]
fn a_far_second_guest_stops_the_scene_before_it_starts() {
    let mut c = vec![cat("bal", 330.0, 1), cat("hanim", 500.0, 2), cat("refik", 100.0, 3)];
    c[0].request_scene("pile");
    for _ in 0..200 {
        update_all(&mut c, 20, 0.0, 528.0); // farther on a wider floor is not far
        assert!(!c[0].clip_name().starts_with("sleepin"), "it lay down for nothing");
    }
}

#[test]
fn a_switched_off_pet_is_not_chased() {
    let mut c = vec![cat("refik", 420.0, 1), cat("ejderya", 600.0, 2)];
    c[1].set_max_alt(250.0);
    c[0].request_action("tease");
    for _ in 0..600 {
        update_all(&mut c, 20, 0.0, 1400.0);
        if c[0].clip_name().starts_with("fright") {
            break;
        }
    }
    c[1].grab(600.0, 90.0);
    for _ in 0..200 {
        update_all(&mut c, 20, 0.0, 1400.0);
    }
    c[0].set_active(false);
    c[1].let_go();
    let mut angry = false;
    for _ in 0..1500 {
        update_all(&mut c, 20, 0.0, 1400.0);
        angry |= c[1].fx().has(Kind::Anger); // an ordinary fire pass is fine
    }
    assert!(!angry);
}

#[test]
fn the_sneeze_burns_with_the_effects_off_too() {
    let mut c = vec![cat("ejderya", 400.0, 1)];
    c[0].set_effects(false, false);
    c[0].request_scene("sneeze");
    let mut burned = false;
    for _ in 0..400 {
        update_all(&mut c, 20, 0.0, 1000.0);
        burned |= !c[0].yangin().yamalar.is_empty();
    }
    assert!(burned);
}

#[test]
fn signs_tell_moods_apart() {
    // Danger, sleep and content are not the same sign.
    let mut c = vec![cat("refik", 420.0, 1), cat("ejderya", 600.0, 2)];
    c[1].set_max_alt(250.0);
    c[0].request_action("tease");
    let mut alarm = false;
    for _ in 0..3000 {
        update_all(&mut c, 20, 0.0, 1400.0);
        alarm |= c[0].fx().has(Kind::Alarm);
    }
    assert!(alarm, "nobody runs from fire without a sign");
    for (pet, likes) in [("ejderya", vec![0, 3]), ("bal", vec![1, 2]), ("hanim", vec![0, 1, 4])] {
        let mut dreams = std::collections::BTreeSet::new();
        for seed in 0..40 {
            let mut c = [cat(pet, 300.0 + 7.0 * seed as f32, seed)];
            c[0].request_action("sleep");
            for _ in 0..4000 {
                update_all(&mut c, 20, 0.0, 1000.0);
                dreams.extend(c[0].fx().list.iter().filter_map(|p| if let Kind::Dream(n) = p.kind { Some(n) } else { None }));
            }
        }
        assert_eq!(dreams.into_iter().collect::<Vec<_>>(), likes, "{pet}");
    }
}

#[test]
fn it_comes_to_tease_in_three_ways() {
    let mut ways = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let mut c = vec![cat("refik", 100.0, seed), cat("ejderya", 700.0, 2)];
        c[1].set_max_alt(250.0);
        c[0].request_action("tease");
        for _ in 0..1500 {
            update_all(&mut c, 20, 0.0, 1400.0);
            let n = c[0].clip_name().split('_').next().unwrap().to_string();
            if n == "fright" {
                break;
            }
            if ["walk", "run", "panic"].contains(&n.as_str()) {
                ways.insert(n);
            }
        }
    }
    assert_eq!(ways.len(), 3, "{ways:?}");
}
