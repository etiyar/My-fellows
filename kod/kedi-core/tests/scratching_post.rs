//! The scratching post with the real packs: the paws meet the column, and the pet climbs up and down.
use kedi_core::behavior::{Cat, CursorInfo};
use kedi_core::objeler::{ObjInfo, World};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::Arc;

const HI: f32 = 900.0;

fn pack(name: &str) -> Arc<Pack> {
    Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{name}/paketler/temel"))).0)
}

fn post(at: f32) -> Vec<ObjInfo> {
    let mut s = Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        o.enabled = o.id == "direk";
        o.x = at;
    }
    let mut w = World::new();
    w.sync(&s, true, 0.0, HI);
    w.infos()
}

fn cat(name: &str, x: f32) -> Cat {
    let mut c = Cat::new(name, pack(name), Params::from_temperament(&Temperament::dengeli()), Rng::new(3), x);
    c.request_action("scratch");
    c
}

/// Runs until `stop`, returns the clips in the order they played.
fn play(c: &mut Cat, objs: &[ObjInfo], ms: u32, stop: impl Fn(&Cat) -> bool) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..ms / 10 {
        c.feed_objects(objs);
        c.update(10, 0.0, HI);
        if seen.last().is_none_or(|s| s != c.clip_name()) {
            seen.push(c.clip_name().to_string());
        }
        if stop(c) {
            return seen;
        }
    }
    panic!("never got there: {seen:?}");
}

/// Pixels between the outermost paw and the near edge of the column. Positive: the paw is on the column.
fn overlap(p: &Pack, c: &Cat, o: &ObjInfo) -> f32 {
    let k = p.get(c.clip_name()).unwrap();
    let mid = k.frame_w as f32 / 2.0;
    let right = c.clip_name().ends_with("right");
    let far = (0..k.frame_w)
        .filter(|x| (0..k.ground_y - 60).any(|y| k.pixel(c.frame_index(), *x, y)[3] > 30))
        .map(|x| if right { x as f32 + 1.0 - mid } else { mid - x as f32 })
        .fold(f32::MIN, f32::max);
    far - ((o.x - c.x).abs() - 9.0)
}

#[test]
fn the_paws_touch_the_column_from_both_sides_and_from_too_close() {
    let refik = pack("refik");
    let objs = post(0.5);
    let x = objs[0].x;
    for start in [x - 300.0, x + 300.0, x - 20.0, x + 20.0, x] {
        let mut c = cat("refik", start);
        let seen = play(&mut c, &objs, 40_000, |c| c.clip_name().starts_with("scratch_"));
        assert!(seen[seen.len() - 2].starts_with("scratchin_"), "climbs up first: {seen:?}");
        for _ in 0..60 {
            c.update(10, 0.0, HI);
            if c.clip_name().starts_with("scratch_") {
                let d = overlap(&refik, &c, &objs[0]);
                assert!((0.0..=6.0).contains(&d), "start {start}: paw {d} px over the edge");
            }
        }
        let after = play(&mut c, &objs, 20_000, |c| c.clip_name().starts_with("stand_"));
        assert!(after[after.len() - 2].starts_with("scratchin_"), "climbs down before it stands: {after:?}");
    }
}

#[test]
fn an_interrupted_pet_climbs_down_first() {
    for case in ["petted", "post moved", "post gone", "flees"] {
        let mut objs = post(0.5);
        let mut c = cat("refik", 200.0);
        play(&mut c, &objs, 40_000, |c| c.clip_name().starts_with("scratch_"));
        match case {
            "petted" => c.pet(),
            "flees" => {
                c.set_flee(true);
                c.feed_cursor(Some(CursorInfo { x: c.x + 60.0, above: 30.0, moved: true }));
            }
            "post moved" => objs[0].x += 200.0,
            _ => objs.clear(),
        }
        let seen = play(&mut c, &objs, 10_000, |c| ["stand_", "run_"].iter().any(|k| c.clip_name().starts_with(k)));
        assert!(seen.iter().any(|s| s.starts_with("scratchin_")), "{case}: {seen:?}");
    }
}

#[test]
fn a_post_in_the_corner_is_used_only_where_the_paws_reach_it() {
    let refik = pack("refik");
    for at in [0.0, 1.0] {
        let objs = post(at);
        let mut c = cat("refik", 450.0);
        for _ in 0..4_000 {
            c.feed_objects(&objs);
            c.update(10, 0.0, HI);
            if c.clip_name().starts_with("scratch_") {
                let d = overlap(&refik, &c, &objs[0]);
                assert!((0.0..=6.0).contains(&d), "at {at}: {d}");
            }
        }
    }
}

#[test]
fn a_pet_without_the_climbing_clip_still_scratches() {
    let objs = post(0.5);
    let mut c = cat("hanim", 200.0);
    let seen = play(&mut c, &objs, 40_000, |c| c.clip_name().starts_with("scratch_"));
    assert!(!seen.iter().any(|s| s.starts_with("scratchin_")) || pack("hanim").has("scratchin_right"));
}
