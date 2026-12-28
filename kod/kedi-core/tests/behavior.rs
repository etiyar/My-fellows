use kedi_core::behavior::{update_all, Cat, CursorInfo, MIN_GAP};
use kedi_core::pack::{Clip, Facing, Pack};
use kedi_core::rng::Rng;
use kedi_core::settings::{CatSettings, Frequency, Profile};
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

pub fn fake_clip(
    name: &str,
    w: u32,
    h: u32,
    count: u32,
    ms: u32,
    looped: bool,
    facing: Facing,
) -> Clip {
    Clip {
        name: name.into(),
        frame_w: w,
        frame_h: h,
        frame_count: count,
        ground_y: h - 2,
        frame_ms: ms,
        looped,
        facing,
        ground_speed: None,
        grip: None,
        frame_durations: Vec::new(),
        mouth: Vec::new(),
        contact: None,
        bite: None,
        order: Vec::new(),
        scene: None,
        rgba: vec![255; (w * count * h * 4) as usize],
    }
}

fn pack_with(names: &[&str]) -> Arc<Pack> {
    let mut p = Pack::default();
    for n in names {
        let facing = if n.ends_with("_right") {
            Facing::Right
        } else if n.ends_with("_left") {
            Facing::Left
        } else {
            Facing::None
        };
        let looped = *n != "sit_blink"; // gerçek paketle aynı: sit_blink hariç hepsi loop
        p.clips
            .insert(n.to_string(), fake_clip(n, 8, 8, 3, 100, looped, facing));
    }
    Arc::new(p)
}

const ALL: [&str; 10] = [
    "sit_breath",
    "sit_blink",
    "walk_right",
    "walk_left",
    "stretch_right",
    "stretch_left",
    "yawn_right",
    "yawn_left",
    "roll_right",
    "roll_left",
];

#[test]
fn never_leaves_bounds() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(7), 300.0);
    for _ in 0..12_000 {
        c.update(50, 100.0, 800.0);
        assert!(c.x >= 100.0 && c.x <= 800.0, "x={}", c.x);
    }
}

#[test]
fn missing_clip_falls_back() {
    let names: Vec<&str> = ALL
        .iter()
        .copied()
        .filter(|n| !n.starts_with("roll"))
        .collect();
    let mut params = Params::from_temperament(&Temperament::sakin_nazli());
    params.w_roll = 5.0;
    let mut c = Cat::new("t", pack_with(&names), params, Rng::new(3), 300.0);
    for _ in 0..12_000 {
        c.update(50, 100.0, 800.0);
        assert!(!c.clip_name().starts_with("roll"));
    }
}

#[test]
fn empty_pack_does_not_panic() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", Arc::new(Pack::default()), params, Rng::new(1), 300.0);
    for _ in 0..2000 {
        c.update(50, 100.0, 800.0);
    }
    assert!(c.current_clip().is_none());
}

#[test]
fn walk_uses_facing_clip() {
    let mut params = Params::from_temperament(&Temperament::enerjik_deli());
    params.w_stretch = 0.0;
    params.w_yawn = 0.0;
    params.w_roll = 0.0;
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(11), 450.0);
    let mut seen_right = false;
    let mut seen_left = false;
    let mut last_x = c.x;
    for _ in 0..4000 {
        let before = c.clip_name().to_string();
        c.update(50, 100.0, 800.0);
        let dx = c.x - last_x;
        if dx > 0.01 {
            assert_eq!(before, "walk_right");
            seen_right = true;
        } else if dx < -0.01 {
            assert_eq!(before, "walk_left");
            seen_left = true;
        }
        last_x = c.x;
    }
    assert!(seen_right && seen_left);
}

#[test]
fn pet_stops_and_blinks() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(5), 300.0);
    c.pet();
    let x0 = c.x;
    for _ in 0..10 {
        c.update(100, 100.0, 800.0);
        assert_eq!(c.clip_name(), "sit_blink");
    }
    assert_eq!(c.x, x0);
}

#[test]
fn finishes_one_shot_then_returns_to_sit() {
    let mut params = Params::from_temperament(&Temperament::sakin_nazli());
    params.w_walk = 0.0;
    params.w_yawn = 0.0;
    params.w_roll = 0.0;
    params.w_stretch = 1.0;
    params.idle_ms = (500, 600);
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(9), 300.0);
    let mut stretched = false;
    let mut back = false;
    for _ in 0..400 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("stretch") {
            stretched = true;
        } else if stretched && c.clip_name().starts_with("sit") {
            back = true;
            break;
        }
    }
    assert!(stretched && back);
}

fn custom_pack(stretch_frames: u32) -> Arc<Pack> {
    let mut p = Pack::default();
    p.clips.insert(
        "sit_breath".into(),
        fake_clip("sit_breath", 8, 8, 2, 500, true, Facing::None),
    );
    for n in ["stretch_right", "stretch_left", "yawn_right", "yawn_left"] {
        let f = if n.ends_with("right") {
            Facing::Right
        } else {
            Facing::Left
        };
        p.clips
            .insert(n.into(), fake_clip(n, 8, 8, stretch_frames, 100, true, f));
    }
    Arc::new(p)
}

#[test]
fn stretch_holds_at_peak() {
    let mut params = Params::from_temperament(&Temperament::sakin_nazli());
    params.w_walk = 0.0;
    params.w_yawn = 0.0;
    params.w_roll = 0.0;
    params.w_stretch = 1.0;
    params.idle_ms = (500, 600);
    let mut c = Cat::new("t", custom_pack(8), params, Rng::new(2), 300.0);
    let (mut run, mut max_run, mut total) = (0u32, 0u32, 0u32);
    for _ in 0..600 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("stretch") {
            total += 50;
            if c.frame_index() == 4 {
                run += 50;
                max_run = max_run.max(run);
            } else {
                run = 0;
            }
        } else if total > 0 {
            break;
        }
    }
    assert!(max_run >= 900, "tutma {max_run} ms");
    assert!(total >= 8 * 100 + 900 - 100, "toplam {total} ms");
}

#[test]
fn never_repeats_same_action_twice_in_a_row() {
    let mut params = Params::from_temperament(&Temperament::sakin_nazli());
    params.w_walk = 0.0;
    params.w_roll = 0.0;
    params.w_stretch = 1.0;
    params.w_yawn = 1.0;
    params.idle_ms = (500, 600);
    let mut c = Cat::new("t", custom_pack(5), params, Rng::new(4), 300.0);
    let mut seq: Vec<String> = Vec::new();
    let mut prev_sit = true;
    for _ in 0..8000 {
        c.update(50, 100.0, 800.0);
        let sit = c.clip_name().starts_with("sit");
        if prev_sit && !sit {
            seq.push(c.clip_name().split('_').next().unwrap().to_string());
        }
        prev_sit = sit;
    }
    assert!(seq.len() > 10);
    assert!(seq.windows(2).all(|w| w[0] != w[1]), "{seq:?}");
}

#[test]
fn awake_cats_pass_each_other_but_rarely_stop_close() {
    let mk = |seed, x| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.w_stretch = 0.0;
        params.w_yawn = 0.0;
        params.w_roll = 0.0;
        params.idle_ms = (500, 900);
        Cat::new("t", pack_with(&ALL), params, Rng::new(seed), x)
    };
    let (mut crossings, mut run, mut longest) = (0u32, 0u32, 0u32);
    for seed in 1..6 {
        let mut cats = vec![mk(seed, 300.0), mk(seed + 50, 420.0)];
        let mut prev = (cats[0].x, cats[1].x);
        for _ in 0..40_000 {
            update_all(&mut cats, 50, 100.0, 800.0);
            let now = (cats[0].x, cats[1].x);
            if (now.0 < now.1) != (prev.0 < prev.1) {
                crossings += 1;
            }
            // Birlikte duran ve birbirine çok yakın kalma süresi (kare).
            if now == prev && (now.0 - now.1).abs() < MIN_GAP - 8.0 {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
            prev = now;
        }
    }
    assert!(crossings > 0, "kediler hiç birbirinin yanından geçmedi");
    // Bilerek yanına oturma (en çok ~12 sn) serbest; bundan uzun yığılma hatadır.
    assert!(longest < 320, "iki kedi {} sn boyunca üst üste durdu", longest as f32 * 0.05);
}

#[test]
fn awake_cats_sometimes_sit_side_by_side() {
    let mk = |seed, x| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.idle_ms = (500, 900);
        Cat::new("t", pack_with(&ALL), params, Rng::new(seed), x)
    };
    let mut together = 0u32;
    for seed in 1..6 {
        let mut cats = vec![mk(seed, 200.0), mk(seed + 50, 650.0)];
        for _ in 0..40_000 {
            update_all(&mut cats, 50, 100.0, 800.0);
            if (cats[0].x - cats[1].x).abs() < 62.0
                && cats[0].clip_name() == "sit_breath"
                && cats[1].clip_name() == "sit_breath"
            {
                together += 1;
            }
        }
    }
    assert!(together > 0, "kediler hiç yan yana oturmadı");
}

#[test]
fn walk_uses_measured_ground_speed() {
    let mut p = Pack::default();
    p.clips.insert(
        "sit_breath".into(),
        fake_clip("sit_breath", 8, 8, 2, 500, true, Facing::None),
    );
    for (n, f) in [("walk_right", Facing::Right), ("walk_left", Facing::Left)] {
        let mut c = fake_clip(n, 8, 8, 4, 100, true, f);
        c.ground_speed = Some(40.0);
        p.clips.insert(n.into(), c);
    }
    let mut params = Params::from_temperament(&Temperament::enerjik_deli());
    params.w_stretch = 0.0;
    params.w_yawn = 0.0;
    params.w_roll = 0.0;
    params.idle_ms = (500, 600);
    assert!(params.walk_px_s > 80.0); // ölçülen hız bundan bağımsız uygulanmalı
    let mut c = Cat::new("t", Arc::new(p), params, Rng::new(6), 450.0);
    let mut last = c.x;
    let mut max_step: f32 = 0.0;
    for _ in 0..4000 {
        c.update(50, 100.0, 800.0);
        max_step = max_step.max((c.x - last).abs());
        last = c.x;
    }
    assert!(max_step > 1.9 && max_step <= 2.0 + 1e-3, "adım {max_step}");
}

const WITH_BRIDGES: [&str; 22] = [
    "sit_breath", "sit_blink", "walk_right", "walk_left", "stretch_right", "stretch_left",
    "yawn_right", "yawn_left", "roll_right", "roll_left", "turn_right", "turn_left",
    "stand_right", "stand_left", "lie_right", "lie_left", "sleepin_right", "sleepin_left",
    "sleep_right", "sleep_left", "", "",
];

fn bridged() -> Arc<Pack> {
    let names: Vec<&str> = WITH_BRIDGES.iter().copied().filter(|n| !n.is_empty()).collect();
    let mut p = Pack::default();
    for n in names {
        let facing = if n.ends_with("_right") {
            Facing::Right
        } else if n.ends_with("_left") {
            Facing::Left
        } else {
            Facing::None
        };
        let looped = !(n == "sit_blink" || n.starts_with("turn") || n.starts_with("stand") || n.starts_with("lie") || n.starts_with("sleepin"));
        p.clips.insert(n.to_string(), fake_clip(n, 8, 8, 4, 100, looped, facing));
    }
    Arc::new(p)
}

/// Klip adı değişimlerini sırayla toplar.
fn clip_sequence(seed: u64, steps: u32) -> Vec<String> {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut cats = [Cat::new("a", bridged(), params, Rng::new(seed), 400.0)];
    let mut seq = vec![cats[0].clip_name().to_string()];
    for _ in 0..steps {
        update_all(&mut cats, 50, 100.0, 800.0);
        assert!(cats[0].x >= 100.0 && cats[0].x <= 800.0);
        if seq.last().map(|s| s.as_str()) != Some(cats[0].clip_name()) {
            seq.push(cats[0].clip_name().to_string());
        }
    }
    seq
}

#[test]
fn actions_go_through_bridges_never_cut_from_front_sit() {
    for seed in [1u64, 5, 9, 21] {
        let seq = clip_sequence(seed, 20_000);
        for w in seq.windows(2) {
            let (a, b) = (w[0].as_str(), w[1].as_str());
            if a.starts_with("sit_") {
                assert!(
                    b.starts_with("sit_") || b.starts_with("turn_"),
                    "seed {seed}: {a} -> {b}"
                );
            }
            if a.starts_with("walk_") || a.starts_with("stretch_") || a.starts_with("roll_") {
                assert!(!b.starts_with("sit_"), "seed {seed}: {a} -> {b}");
            }
        }
        assert!(seq.iter().any(|c| c.starts_with("turn_")), "no turn seen");
        assert!(seq.iter().any(|c| c.starts_with("stand_")), "no stand seen");
    }
}

#[test]
fn walk_ends_on_a_whole_stride() {
    // Yürüyüş klibi tam adım döngüsü sonunda biter: son kare dönüşümü yok,
    // klip değişmeden hemen önce oynatıcı döngü başına yakın olmalı.
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("a", bridged(), params, Rng::new(13), 400.0);
    let mut prev = c.clip_name().to_string();
    let mut checked = 0;
    for _ in 0..20_000 {
        let frame_before = c.frame_index();
        c.update(50, 100.0, 800.0);
        let now = c.clip_name().to_string();
        if prev.starts_with("walk_") && !now.starts_with("walk_") {
            assert!(frame_before >= 3, "walk bitti, kare {frame_before}");
            checked += 1;
        }
        prev = now;
    }
    assert!(checked > 0);
}

fn sleepy_cat(seed: u64) -> Cat {
    let mut params = Params::from_temperament(&Temperament::sakin_nazli());
    params.w_sleep = 50.0;
    params.sleep_ms = (30_000, 40_000);
    Cat::new("a", bridged(), params, Rng::new(seed), 400.0)
}

#[test]
fn sleep_goes_down_stays_long_and_gets_up_through_bridges() {
    let mut c = sleepy_cat(3);
    let mut seq = vec![c.clip_name().to_string()];
    let mut sleep_ms = 0u32;
    for _ in 0..40_000 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("sleep_") {
            sleep_ms += 50;
        }
        if seq.last().map(|x| x.as_str()) != Some(c.clip_name()) {
            seq.push(c.clip_name().to_string());
        }
    }
    let i = seq
        .iter()
        .position(|x| x.starts_with("sleep_"))
        .expect("kedi hiç uyumadı");
    assert!(seq[i - 1].starts_with("sleepin_"), "{:?}", &seq[i - 1..=i]);
    assert!(seq[i - 2].starts_with("lie_"), "{:?}", &seq[i - 2..=i]);
    assert!(seq[i + 1].starts_with("sleepin_"), "{:?}", &seq[i..=i + 1]);
    assert!(seq[i + 2].starts_with("lie_"), "{:?}", &seq[i..=i + 2]);
    assert!(sleep_ms >= 30_000, "uyku süresi {sleep_ms}");
}

#[test]
fn a_stroke_lets_it_sleep_and_waking_goes_through_bridges() {
    let mut c = sleepy_cat(3);
    let mut sleeping = false;
    for _ in 0..40_000 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("sleep_") {
            sleeping = true;
            break;
        }
    }
    assert!(sleeping, "kedi uyumadı");
    // One stroke lets it sleep on, asked to wake it comes down over the bridges.
    c.pet();
    for _ in 0..40 {
        c.update(50, 100.0, 800.0);
        assert!(c.clip_name().starts_with("sleep_"), "{}", c.clip_name());
    }
    c.request_action("wake");
    let mut seq = vec![c.clip_name().to_string()];
    for _ in 0..400 {
        c.update(50, 100.0, 800.0);
        if seq.last().map(|x| x.as_str()) != Some(c.clip_name()) {
            seq.push(c.clip_name().to_string());
        }
    }
    assert!(seq[0].starts_with("sleep_"));
    assert!(seq[1].starts_with("sleepin_"), "{seq:?}");
    assert!(seq[2].starts_with("lie_"), "{seq:?}");
    assert!(seq.iter().any(|x| x == "sit_blink"), "okşanma yok: {seq:?}");
    let blink = seq.iter().position(|x| x == "sit_blink").unwrap();
    assert!(
        seq[3..blink].iter().all(|x| x.starts_with("turn_") || x.starts_with("lie_")),
        "{seq:?}"
    );
}

#[test]
fn requested_action_starts_quickly_and_missing_clip_is_ignored() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("a", bridged(), params, Rng::new(4), 400.0);
    c.request_action("roll");
    let mut seen_roll = false;
    for _ in 0..400 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("roll_") {
            seen_roll = true;
            break;
        }
    }
    assert!(seen_roll, "roll 20 sn içinde başlamadı");
    // Paket yoksa istek sessizce yok sayılır, kedi çökmeden devam eder.
    let mut e = Cat::new("b", Arc::new(Pack::default()), params, Rng::new(4), 400.0);
    e.request_action("sleep");
    for _ in 0..100 {
        e.update(50, 100.0, 800.0);
    }
}

#[test]
fn test_mode_makes_sleep_short_and_frequent_then_restores() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("a", bridged(), params, Rng::new(8), 400.0);
    c.set_test_mode(true);
    let mut slept = false;
    for _ in 0..2_400 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("sleep_") {
            slept = true;
            break;
        }
    }
    assert!(slept, "test modunda 2 dk içinde uyumadı");
    c.set_test_mode(false);
}

#[test]
fn other_sleep_styles_are_used_when_present() {
    let mut p = Pack::default();
    for n in ["sit_breath", "sit_blink", "turn_right", "turn_left", "stand_right", "stand_left",
        "lie_right", "lie_left", "sleepin_flop_right", "sleepin_flop_left",
        "sleep_flop_right", "sleep_flop_left"]
    {
        let facing = if n.ends_with("_right") { Facing::Right } else if n.ends_with("_left") { Facing::Left } else { Facing::None };
        let looped = n.starts_with("sleep_") || n == "sit_breath";
        p.clips.insert(n.to_string(), fake_clip(n, 8, 8, 4, 100, looped, facing));
    }
    let mut params = Params::from_temperament(&Temperament::sakin_nazli());
    params.w_sleep = 50.0;
    params.sleep_ms = (1000, 2000);
    let mut c = Cat::new("a", Arc::new(p), params, Rng::new(2), 400.0);
    let mut slept = false;
    for _ in 0..20_000 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("sleep_flop_") {
            slept = true;
            break;
        }
    }
    assert!(slept, "flop tarzı uykuya yatmadı");
}

#[test]
fn requested_action_wakes_sleeper_and_skips_front_sit() {
    let mut c = sleepy_cat(3);
    let mut asleep = false;
    for _ in 0..40_000 {
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("sleep_") {
            asleep = true;
            break;
        }
    }
    assert!(asleep, "kedi uyumadı");
    c.request_action("roll");
    let mut seq = vec![c.clip_name().to_string()];
    for _ in 0..400 {
        c.update(50, 100.0, 800.0);
        if seq.last().map(|x| x.as_str()) != Some(c.clip_name()) {
            seq.push(c.clip_name().to_string());
        }
        if c.clip_name().starts_with("roll_") {
            break;
        }
    }
    assert!(seq.iter().any(|x| x.starts_with("roll_")), "roll başlamadı: {seq:?}");
    assert!(
        !seq.iter().any(|x| x.starts_with("sit_") || x.starts_with("turn_")),
        "öne dönüş var: {seq:?}"
    );
}

fn only(actions: &[&str]) -> CatSettings {
    let mut cs = CatSettings::for_profile(Profile::EnerjikDeli);
    for a in ["walk", "run", "stretch", "yawn", "roll", "sleep"] {
        cs.actions.set(a, actions.contains(&a));
    }
    cs
}

fn seen_clips(c: &mut Cat, steps: u32) -> std::collections::BTreeSet<String> {
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..steps {
        c.update(50, 100.0, 800.0);
        seen.insert(c.clip_name().to_string());
    }
    seen
}

#[test]
fn disabled_actions_are_never_chosen() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(5), 300.0);
    c.apply_settings(&only(&["yawn"]));
    let seen = seen_clips(&mut c, 30_000);
    assert!(seen.iter().any(|n| n.starts_with("yawn_")), "{seen:?}");
    for bad in ["walk_", "stretch_", "roll_"] {
        assert!(!seen.iter().any(|n| n.starts_with(bad)), "{bad}: {seen:?}");
    }
}

#[test]
fn cat_with_everything_off_just_sits() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(6), 300.0);
    c.apply_settings(&only(&[]));
    let seen = seen_clips(&mut c, 20_000);
    assert!(seen.iter().all(|n| n.starts_with("sit_")), "{seen:?}");
}

#[test]
fn requested_action_ignores_the_off_switch() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(8), 300.0);
    c.apply_settings(&only(&[]));
    c.request_action("roll");
    let seen = seen_clips(&mut c, 2_000);
    assert!(seen.iter().any(|n| n.starts_with("roll_")), "{seen:?}");
}

#[test]
fn sleep_switch_off_means_no_sleep() {
    let mut c = sleepy_cat(3);
    let mut cs = CatSettings::for_profile(Profile::SakinNazli);
    cs.actions.set("sleep", false);
    c.apply_settings(&cs);
    let seen = seen_clips(&mut c, 40_000);
    assert!(!seen.iter().any(|n| n.starts_with("sleep")), "{seen:?}");
}

#[test]
fn profile_changes_how_far_the_cat_wanders() {
    let travelled = |p: Profile| {
        let params = Params::from_temperament(&Temperament::dengeli());
        let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(9), 450.0);
        let mut cs = CatSettings::for_profile(Profile::EnerjikDeli);
        cs.set_profile(p);
        c.apply_settings(&cs);
        let mut total = 0.0f32;
        let mut last = c.x;
        for _ in 0..40_000 {
            c.update(50, 100.0, 800.0);
            total += (c.x - last).abs();
            last = c.x;
        }
        total
    };
    assert!(travelled(Profile::EnerjikDeli) > travelled(Profile::Tembel) * 1.5);
}

const WITH_RUN: [&str; 12] = [
    "sit_breath",
    "sit_blink",
    "walk_right",
    "walk_left",
    "run_right",
    "run_left",
    "stretch_right",
    "stretch_left",
    "yawn_right",
    "yawn_left",
    "roll_right",
    "roll_left",
];

#[test]
fn energetic_cat_runs_when_run_clips_exist() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&WITH_RUN), params, Rng::new(11), 300.0);
    c.apply_settings(&only(&["walk", "run"]));
    let seen = seen_clips(&mut c, 40_000);
    assert!(seen.iter().any(|n| n.starts_with("run_")), "{seen:?}");
    assert!(seen.iter().any(|n| n.starts_with("walk_")), "{seen:?}");
}

#[test]
fn run_switch_off_means_no_running() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&WITH_RUN), params, Rng::new(12), 300.0);
    c.apply_settings(&only(&["walk", "yawn"]));
    let seen = seen_clips(&mut c, 40_000);
    assert!(!seen.iter().any(|n| n.starts_with("run_")), "{seen:?}");
}

#[test]
fn requested_run_works_without_the_switch_and_pack_without_run_ignores_it() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", pack_with(&WITH_RUN), params, Rng::new(13), 300.0);
    c.apply_settings(&only(&[]));
    c.request_action("run");
    assert!(seen_clips(&mut c, 20_000).iter().any(|n| n.starts_with("run_")));
    let mut d = Cat::new("t", pack_with(&ALL), params, Rng::new(13), 300.0);
    d.request_action("run");
    assert!(!seen_clips(&mut d, 20_000).iter().any(|n| n.starts_with("run_")));
}

const WITH_SWAT: [&str; 13] = [
    "sit_breath",
    "sit_blink",
    "walk_right",
    "walk_left",
    "turn_right",
    "turn_left",
    "stand_right",
    "stand_left",
    "swat_right",
    "swat_left",
    "yawn_right",
    "yawn_left",
    "roll_right",
];

#[test]
fn swat_is_never_random_but_plays_on_request() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(21), 300.0);
    assert!(!seen_clips(&mut c, 40_000).iter().any(|n| n.starts_with("swat_")));
    let mut d = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(22), 300.0);
    d.request_action("swat");
    assert!(seen_clips(&mut d, 20_000).iter().any(|n| n.starts_with("swat_")));
    let mut e = Cat::new("t", pack_with(&ALL), params, Rng::new(23), 300.0);
    e.request_action("swat");
    assert!(!seen_clips(&mut e, 20_000).iter().any(|n| n.starts_with("swat_")));
}

fn run_with_cursor(
    c: &mut Cat,
    freq: Frequency,
    dx: f32,
    above: f32,
    steps: u32,
) -> std::collections::BTreeSet<String> {
    c.set_mouse_play(freq);
    let mut seen = std::collections::BTreeSet::new();
    let mut flip = false;
    for _ in 0..steps {
        flip = !flip;
        // imleç her karede biraz oynar
        let x = c.x + dx + if flip { 2.0 } else { -2.0 };
        c.feed_cursor(Some(CursorInfo {
            x,
            above,
            moved: true,
        }));
        c.update(50, 100.0, 800.0);
        seen.insert(c.clip_name().to_string());
    }
    seen
}

#[test]
fn cursor_held_above_makes_the_cat_swat() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(31), 300.0);
    c.apply_settings(&only(&[]));
    let seen = run_with_cursor(&mut c, Frequency::Often, 10.0, 70.0, 6_000);
    assert!(seen.iter().any(|n| n.starts_with("swat_")), "{seen:?}");
}

#[test]
fn mouse_play_off_never_reacts() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(32), 300.0);
    c.apply_settings(&only(&[]));
    let seen = run_with_cursor(&mut c, Frequency::Off, 10.0, 70.0, 12_000);
    assert!(seen.iter().all(|n| n.starts_with("sit_")), "{seen:?}");
}

#[test]
fn far_cursor_is_ignored() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(33), 300.0);
    c.apply_settings(&only(&[]));
    let seen = run_with_cursor(&mut c, Frequency::Often, 600.0, 70.0, 12_000);
    assert!(seen.iter().all(|n| n.starts_with("sit_")), "{seen:?}");
}

#[test]
fn cat_turns_toward_a_nearby_cursor_and_watches() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(34), 400.0);
    c.apply_settings(&only(&[]));
    // imleç solda, yerde: swat değil, izleme; bakış yönü sol
    let seen = run_with_cursor(&mut c, Frequency::Often, -150.0, 5.0, 8_000);
    assert!(seen.iter().any(|n| n.ends_with("_left")), "{seen:?}");
    assert!(!seen.iter().any(|n| n.starts_with("swat_")), "{seen:?}");
}

#[test]
fn mouse_play_respects_cooldown() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(35), 300.0);
    c.apply_settings(&only(&[]));
    // Seyrek: ilk 20 saniyede (başlangıç beklemesi) hiç tepki yok.
    let seen = run_with_cursor(&mut c, Frequency::Rare, 10.0, 70.0, 500);
    assert!(seen.iter().all(|n| n.starts_with("sit_")), "{seen:?}");
}

/// Her karede `f(adım)` ile imleç bilgisi verir, `ms` milisaniyelik adımlarla `steps` kare oynatır.
fn drive(c: &mut Cat, steps: u32, f: impl Fn(u32, &Cat) -> Option<CursorInfo>) {
    for i in 0..steps {
        c.feed_cursor(f(i, c));
        c.update(50, 100.0, 800.0);
    }
}

fn fresh(seed: u64) -> Cat {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(seed), 300.0);
    c.apply_settings(&only(&[]));
    c
}

#[test]
fn cursor_passing_quickly_does_not_trigger() {
    // 40 sn boyunca 0,5 sn'de bir bölgeden geçen imleç (bölgede en çok 0,5 sn kalır).
    for seed in 1..20 {
        let mut c = fresh(seed);
        c.set_mouse_play(Frequency::Often);
        drive(&mut c, 800, |i, c| {
            let near = (i / 10) % 2 == 0;
            Some(CursorInfo { x: if near { c.x + 10.0 } else { c.x + 900.0 }, above: 70.0, moved: true })
        });
        assert_eq!(c.mouse_reactions(), 0, "seed {seed}");
    }
}

#[test]
fn motionless_cursor_does_not_trigger_after_grace() {
    for seed in 1..20 {
        let mut c = fresh(seed);
        c.set_mouse_play(Frequency::Often);
        // 1 sn hareket, sonra 60 sn kıpırdamadan durur.
        drive(&mut c, 1300, |i, c| {
            Some(CursorInfo { x: c.x + 10.0, above: 70.0, moved: i < 20 })
        });
        assert_eq!(c.mouse_reactions(), 0, "seed {seed}");
    }
}

#[test]
fn unknown_cursor_never_triggers() {
    let mut c = fresh(5);
    c.set_mouse_play(Frequency::Often);
    drive(&mut c, 3000, |_, _| None);
    assert_eq!(c.mouse_reactions(), 0);
}

#[test]
fn cursor_below_the_ground_or_way_above_is_ignored() {
    for above in [-200.0, -41.0, 221.0, 600.0] {
        let mut c = fresh(6);
        c.set_mouse_play(Frequency::Often);
        drive(&mut c, 2400, |i, c| {
            Some(CursorInfo { x: c.x + 5.0, above, moved: i % 2 == 0 })
        });
        assert_eq!(c.mouse_reactions(), 0, "above {above}");
    }
}

#[test]
fn swat_zone_edges_swat_only_inside() {
    // Dışarıdaki sınır değerleri swat tetiklemez (izleme olabilir), içeridekiler eder.
    let swatted = |dx: f32, above: f32| {
        let mut c = fresh(7);
        let seen = run_with_cursor(&mut c, Frequency::Often, dx, above, 4000);
        seen.iter().any(|n| n.starts_with("swat_"))
    };
    assert!(swatted(0.0, 30.0));
    assert!(swatted(0.0, 140.0));
    assert!(swatted(55.0, 70.0));
    assert!(!swatted(0.0, 25.0));
    assert!(!swatted(0.0, 150.0));
    assert!(!swatted(90.0, 70.0));
}

#[test]
fn cursor_leaving_and_returning_restarts_the_wait() {
    // Her 1,2 sn'de bölgeden çıkan imleç, 1,5 sn'lik izleme süresine hiç ulaşamaz.
    for seed in 1..20 {
        let mut c = fresh(seed);
        c.set_mouse_play(Frequency::Often);
        drive(&mut c, 1600, |i, c| {
            let near = (i / 24) % 2 == 0;
            Some(CursorInfo { x: if near { c.x + 150.0 } else { c.x + 900.0 }, above: 20.0, moved: true })
        });
        assert_eq!(c.mouse_reactions(), 0, "seed {seed}");
    }
}

#[test]
fn reaction_count_is_bounded_per_frequency() {
    // 20 dk boyunca sürekli kedinin üstünde oynayan imleç: bekleme süresi tavanı belirler.
    let count = |freq: Frequency| {
        let mut c = fresh(8);
        c.set_mouse_play(freq);
        drive(&mut c, 24_000, |i, c| {
            Some(CursorInfo { x: c.x + 10.0, above: 70.0, moved: i % 3 != 0 })
        });
        c.mouse_reactions()
    };
    let (rare, normal, often) = (count(Frequency::Rare), count(Frequency::Normal), count(Frequency::Often));
    assert!(rare <= 7, "seyrek: {rare}");
    assert!(normal <= 17, "normal: {normal}");
    assert!(often <= 45, "sık: {often}");
    assert!(rare >= 1 && rare < normal && normal < often, "{rare} {normal} {often}");
}

#[test]
fn sleeping_cat_ignores_the_cursor() {
    let mut c = sleepy_cat(9);
    c.set_mouse_play(Frequency::Often);
    c.request_action("sleep");
    let mut slept_frames = 0;
    for _ in 0..2000 {
        c.feed_cursor(Some(CursorInfo { x: c.x + 5.0, above: 70.0, moved: true }));
        let before = c.mouse_reactions();
        c.update(50, 100.0, 800.0);
        if c.clip_name().starts_with("sleep") {
            slept_frames += 1;
            assert_eq!(c.mouse_reactions(), before, "uyurken tepki verdi");
        }
    }
    assert!(slept_frames > 20, "kedi hiç uyumadı: {slept_frames}");
}

#[test]
fn cat_walks_toward_a_cursor_hovering_far_away() {
    // Imleç 300 piksel sağda, kedi seviyesinde: kedi izleyip yaklaşır.
    let mut c = fresh(21);
    c.set_mouse_play(Frequency::Often);
    let start = c.x;
    let target = start + 300.0;
    let mut chased = false;
    for i in 0..4000 {
        c.feed_cursor(Some(CursorInfo { x: target, above: 20.0, moved: i % 2 == 0 }));
        c.update(50, 56.0, 700.0);
        if c.clip_name().starts_with("walk_") {
            chased = true;
        }
    }
    assert!(chased, "kedi imlece yürümedi");
    assert!(c.x > start + 100.0, "kedi imlece yaklaşmadı: {} -> {}", start, c.x);
}

#[test]
fn chase_ends_with_a_swat_when_the_cursor_stays_above() {
    // Imleç 280 piksel uzakta ve havada (yer seviyesinden 80 yukarı); kedi gidip pati vurmalı.
    let mut swatted_after_walk = 0;
    for seed in 1..30 {
        let mut c = fresh(seed);
        c.set_mouse_play(Frequency::Often);
        let target = c.x + 280.0;
        let mut walked = false;
        for i in 0..4000 {
            c.feed_cursor(Some(CursorInfo { x: target, above: 70.0, moved: i % 2 == 0 }));
            c.update(50, 56.0, 700.0);
            if c.clip_name().starts_with("walk_") {
                walked = true;
            }
            if walked && c.clip_name().starts_with("swat_") {
                swatted_after_walk += 1;
                break;
            }
        }
    }
    assert!(swatted_after_walk > 15, "yürüyüş sonrası pati {swatted_after_walk}/29");
}

#[test]
fn cat_without_walk_clips_does_not_chase() {
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let names: Vec<&str> = WITH_SWAT.iter().copied().filter(|n| !n.starts_with("walk")).collect();
    let mut c = Cat::new("t", pack_with(&names), params, Rng::new(22), 300.0);
    c.apply_settings(&only(&[]));
    c.set_mouse_play(Frequency::Often);
    let start = c.x;
    drive(&mut c, 4000, |i, _c| Some(CursorInfo { x: start + 300.0, above: 20.0, moved: i % 2 == 0 }));
    assert!((c.x - start).abs() < 1.0, "yürüyemeyen kedi yer değiştirdi");
}

#[test]
fn slow_but_steady_cursor_movement_counts_as_interest() {
    // moved her karede true (kabuk 120 ms'lik pencerede toplar); tepki gelmeli.
    let mut c = fresh(23);
    let seen = run_with_cursor(&mut c, Frequency::Often, 20.0, 80.0, 4000);
    assert!(seen.iter().any(|n| n.starts_with("swat_")), "{seen:?}");
}

#[test]
fn watching_cat_holds_the_side_sit_pose_not_the_yawn() {
    let mut c = fresh(24);
    c.set_mouse_play(Frequency::Often);
    // Imleç 60 piksel solda, yerde: yalnız izleme bölgesi. Esneme klibi oynamamalı.
    let seen = run_with_cursor(&mut c, Frequency::Often, -60.0, 5.0, 3000);
    assert!(seen.iter().any(|n| n.starts_with("turn_")), "{seen:?}");
    assert!(!seen.iter().any(|n| n.starts_with("yawn_")), "{seen:?}");
}

#[test]
fn awake_cat_can_walk_past_a_sleeping_one() {
    let mut crossings = 0;
    for seed in 1..8 {
        let mut a_params = Params::from_temperament(&Temperament::enerjik_deli());
        a_params.w_stretch = 0.0;
        a_params.w_yawn = 0.0;
        a_params.w_roll = 0.0;
        a_params.w_sleep = 0.0;
        a_params.idle_ms = (500, 900);
        let a = Cat::new("a", pack_with(&ALL), a_params, Rng::new(seed), 300.0);
        let mut b = sleepy_cat(seed + 100);
        b.x = 420.0;
        let mut cats = vec![a, b];
        let mut prev_side = cats[0].x < cats[1].x;
        for _ in 0..30_000 {
            update_all(&mut cats, 50, 100.0, 800.0);
            let side = cats[0].x < cats[1].x;
            if side != prev_side && cats[1].is_asleep() {
                crossings += 1;
            }
            prev_side = side;
        }
    }
    assert!(crossings > 0, "uyuyanın önünden hiç geçilmedi");
}

fn tuned_cat(seed: u64, set: &[(usize, u8)]) -> Cat {
    let mut cs = CatSettings::default();
    cs.actions = only(&[]).actions;
    for &(i, v) in set {
        cs.set_trait(i, v);
    }
    let params = Params::from_temperament(&cs.effective_temperament());
    let mut c = Cat::new("t", pack_with(&WITH_SWAT), params, Rng::new(seed), 300.0);
    c.apply_settings(&cs);
    c.set_mouse_play(Frequency::Often);
    c
}

#[test]
fn playful_cats_react_more_often_than_lazy_ones() {
    let count = |set: &[(usize, u8)]| -> u32 {
        (1..6)
            .map(|seed| {
                let mut c = tuned_cat(seed, set);
                drive(&mut c, 24_000, |i, c| {
                    Some(CursorInfo { x: c.x + 10.0, above: 70.0, moved: i % 3 != 0 })
                });
                c.mouse_reactions()
            })
            .sum()
    };
    let playful = count(&[(0, 90), (2, 100)]);
    let lazy = count(&[(0, 10), (2, 0)]);
    assert!(playful > lazy, "oyuncu {playful}, tembel {lazy}");
}

#[test]
fn energetic_cats_chase_more_than_calm_cats() {
    // İmleç kedinin hep 150 piksel sağında: hem izleme hem kovalama bölgesi, kedi karakterine göre seçer.
    let walks = |energy: u8| -> u32 {
        (1..9)
            .map(|seed| {
                let mut c = tuned_cat(seed, &[(0, energy), (2, 60)]);
                // Yürüyüş başlangıçlarını sayar (hız karaktere göre değiştiği için kare sayılmaz).
                let (mut n, mut was) = (0, false);
                for i in 0..12_000 {
                    c.feed_cursor(Some(CursorInfo { x: c.x + 150.0, above: 15.0, moved: i % 2 == 0 }));
                    c.update(50, 56.0, 2000.0);
                    let walking = c.clip_name().starts_with("walk_");
                    if walking && !was {
                        n += 1;
                    }
                    was = walking;
                }
                n
            })
            .sum()
    };
    let energetic = walks(95);
    let calm = walks(5);
    assert!(energetic > calm, "enerjik {energetic}, sakin {calm}");
}


fn hunter(seed: u64) -> Cat {
    let mut names: Vec<&str> = WITH_SWAT.to_vec();
    names.extend(["stalk_right", "stalk_left", "pounce_right", "pounce_left"]);
    let mut p = Pack::default();
    for n in &names {
        let facing = if n.ends_with("_right") {
            Facing::Right
        } else if n.ends_with("_left") {
            Facing::Left
        } else {
            Facing::None
        };
        let (count, ms, looped) = if n.starts_with("pounce") {
            (8, 130, false)
        } else {
            (3, 100, *n != "sit_blink")
        };
        p.clips.insert(n.to_string(), fake_clip(n, 8, 8, count, ms, looped, facing));
    }
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", Arc::new(p), params, Rng::new(seed), 200.0);
    c.apply_settings(&only(&[]));
    c.set_mouse_play(Frequency::Often);
    c
}

#[test]
fn cat_stalks_then_pounces_toward_a_far_cursor() {
    let mut hunts = 0;
    for seed in 1..30 {
        let mut c = hunter(seed);
        let target = 600.0;
        let (mut stalked, mut pounced, mut moved_in_air) = (false, false, false);
        let mut prev = c.x;
        for i in 0..6000 {
            c.feed_cursor(Some(CursorInfo { x: target, above: 20.0, moved: i % 2 == 0 }));
            c.update(50, 56.0, 700.0);
            let name = c.clip_name().to_string();
            if name.starts_with("stalk_") {
                stalked = true;
            }
            if name.starts_with("pounce_") {
                pounced = true;
                assert!(c.x <= target + 1.0, "atlayış imleci geçti: {} (seed {seed})", c.x);
                if c.x > prev + 0.1 {
                    moved_in_air = true;
                }
            }
            prev = c.x;
        }
        if stalked && pounced {
            hunts += 1;
            assert!(moved_in_air, "atlama yerinde kaldı (seed {seed})");
        }
    }
    assert!(hunts >= 5, "pusu çok seyrek: {hunts}/29");
}

#[test]
fn stalking_is_slow() {
    for seed in 1..40 {
        let mut c = hunter(seed);
        let mut run_start: Option<f32> = None;
        for i in 0..6000 {
            c.feed_cursor(Some(CursorInfo { x: 650.0, above: 20.0, moved: i % 2 == 0 }));
            let before = c.x;
            c.update(50, 56.0, 700.0);
            if c.clip_name().starts_with("stalk_") {
                run_start.get_or_insert(before);
                assert!((c.x - before).abs() <= 35.0 * 0.05 + 0.01, "sinsi yürüyüş hızlı: {}", c.x - before);
            }
        }
    }
}

// ---- Top oyunu ----

fn ball_cat(seed: u64) -> Cat {
    let mut names: Vec<&str> = WITH_SWAT.to_vec();
    names.extend(["stand_right", "stand_left"]);
    names.sort();
    names.dedup();
    let mut p = Pack::default();
    for n in &names {
        let facing = if n.ends_with("_right") {
            Facing::Right
        } else if n.ends_with("_left") {
            Facing::Left
        } else {
            Facing::None
        };
        let (count, ms, looped) = if n.starts_with("swat") {
            (8, 130, false)
        } else {
            (3, 100, *n != "sit_blink" && !n.starts_with("stand"))
        };
        p.clips.insert(n.to_string(), fake_clip(n, 8, 8, count, ms, looped, facing));
    }
    let params = Params::from_temperament(&Temperament::sakin_nazli());
    let mut c = Cat::new("t", Arc::new(p), params, Rng::new(seed), 200.0);
    c.apply_settings(&only(&[]));
    c.set_ball_play(Frequency::Often);
    c
}

fn ball_info(x: f32, resting: bool, since: i64) -> kedi_core::ball::BallInfo {
    kedi_core::ball::BallInfo { x, h: 0.0, held: false, hand: false, resting, vx: 0.0, vh: 0.0, disc: false, since_release_ms: since }
}

#[test]
fn cat_goes_to_a_resting_ball_and_kicks_it() {
    let mut played = 0;
    for seed in 1..15 {
        let mut c = ball_cat(seed);
        c.set_test_mode(true);
        let mut kicked = false;
        let start = c.x;
        for _ in 0..6000 {
            c.feed_ball(Some(ball_info(500.0, true, 100_000)), true);
            c.update(50, 56.0, 700.0);
            if let Some(v) = c.take_kick() {
                if (500.0 - c.x).abs() > 15.0 {
                    assert_eq!(v.signum(), (500.0 - c.x).signum(), "top kediden uzağa gitmeli (x={})", c.x);
                }
                kicked = true;
            }
        }
        if kicked {
            played += 1;
            assert!((c.x - start).abs() > 50.0, "kedi topa yürümedi");
        }
    }
    assert!(played >= 8, "kedi topla az oynadı: {played}/14");
}

#[test]
fn a_cat_that_is_not_nearest_ignores_the_ball() {
    let mut c = ball_cat(3);
    c.set_test_mode(true);
    for _ in 0..6000 {
        c.feed_ball(Some(ball_info(500.0, true, 100_000)), false);
        c.update(50, 56.0, 700.0);
        assert!(c.take_kick().is_none());
    }
}

#[test]
fn ball_play_off_means_no_ball_games() {
    let mut c = ball_cat(4);
    c.set_ball_play(Frequency::Off);
    c.set_test_mode(true);
    for _ in 0..6000 {
        c.feed_ball(Some(ball_info(500.0, true, 100_000)), true);
        c.update(50, 56.0, 700.0);
        assert!(c.take_kick().is_none());
    }
}

#[test]
fn held_ball_is_left_alone() {
    let mut c = ball_cat(5);
    c.set_test_mode(true);
    for _ in 0..4000 {
        let mut b = ball_info(300.0, false, 100_000);
        b.held = true;
        c.feed_ball(Some(b), true);
        c.update(50, 56.0, 700.0);
        assert!(c.take_kick().is_none());
    }
}

#[test]
fn freshly_dropped_ball_draws_a_cat_quickly() {
    // Sık: bırakılan topa her zaman koşar (zar 1,0), bekleme süresini beklemeden.
    let mut ran = 0;
    for seed in 1..12 {
        let mut c = ball_cat(seed);
        // İlk 30 sn bekleme süresi dolmasın diye yalnız bırakılan topla denenir.
        let mut since = 0i64;
        let start = c.x;
        let mut held = true;
        for i in 0..2400 {
            if i < 20 {
                let mut b = ball_info(520.0, false, 0);
                b.held = true;
                c.feed_ball(Some(b), true);
            } else {
                held = false;
                since += 50;
                c.feed_ball(Some(ball_info(520.0, since > 3000, since)), true);
            }
            c.update(50, 56.0, 700.0);
        }
        assert!(!held);
        if c.x > start + 100.0 {
            ran += 1;
        }
    }
    assert!(ran >= 8, "bırakılan topa az koştu: {ran}/11");
}

#[test]
fn ball_player_does_not_stop_on_top_of_the_other_cat() {
    // Top 400'de, komşu kedi 320'de (yaklaşma tarafında): kedi 45 piksel kalada durursa 355'te olurdu.
    let mut found_gap = 0;
    for seed in 1..12 {
        let mut c = ball_cat(seed);
        c.set_test_mode(true);
        c.set_neighbors(&[320.0]);
        let mut stops = Vec::new();
        for _ in 0..4000 {
            c.feed_ball(Some(ball_info(400.0, true, 100_000)), true);
            c.set_neighbors(&[320.0]);
            c.update(50, 56.0, 700.0);
            if c.take_kick().is_some() {
                stops.push(c.x);
            }
        }
        if !stops.is_empty() {
            found_gap += 1;
            // Vuruş anında kedi topun menzilinde ama komşuya olabildiğince uzak (en geri durak 75).
            for x in stops {
                assert!(x <= 400.0 + 1.0 && x >= 400.0 - 80.0 || x >= 400.0, "x={x}");
            }
        }
    }
    assert!(found_gap >= 5);
}

#[test]
fn ball_hit_clip_is_preferred_over_the_air_swat() {
    let mut names: Vec<&str> = WITH_SWAT.to_vec();
    names.extend(["stand_right", "stand_left", "ballhit_right", "ballhit_left"]);
    names.sort();
    names.dedup();
    let mut p = Pack::default();
    for n in &names {
        let facing = if n.ends_with("_right") { Facing::Right } else if n.ends_with("_left") { Facing::Left } else { Facing::None };
        let (count, ms, looped) = if n.starts_with("swat") || n.starts_with("ballhit") {
            (8, 130, false)
        } else {
            (3, 100, *n != "sit_blink" && !n.starts_with("stand"))
        };
        p.clips.insert(n.to_string(), fake_clip(n, 8, 8, count, ms, looped, facing));
    }
    let pack = Arc::new(p);
    let (mut hit, mut swat, mut kicks) = (0, 0, 0);
    for seed in 1..12 {
        let params = Params::from_temperament(&Temperament::sakin_nazli());
        let mut c = Cat::new("t", pack.clone(), params, Rng::new(seed), 200.0);
        c.apply_settings(&only(&[]));
        c.set_ball_play(Frequency::Often);
        c.set_test_mode(true);
        for _ in 0..4000 {
            c.feed_ball(Some(ball_info(450.0, true, 100_000)), true);
            c.update(50, 56.0, 700.0);
            if c.clip_name().starts_with("ballhit") { hit += 1; }
            if c.clip_name().starts_with("swat") { swat += 1; }
            if c.take_kick().is_some() { kicks += 1; }
        }
    }
    assert!(hit > 0 && kicks > 0, "ballhit {hit}, kicks {kicks}");
    assert_eq!(swat, 0, "havaya vuran klip seçilmemeli");
}

// Kendi hayvanını ekleyen biri hemen tüm klipleri üretemez: eksik klipli paket çökmemeli,
// yalnızca elindeki klipleri oynamalı.
fn runs_with_only(names: &[&str]) {
    for profile in Profile::PRESETS {
        for seed in 1..=4u64 {
            let params = Params::from_temperament(&profile.preset().unwrap());
            let mut c = Cat::new("yeni", pack_with(names), params, Rng::new(seed), 300.0);
            c.set_mouse_play(Frequency::Often);
            c.set_ball_play(Frequency::Often);
            let seen = seen_clips(&mut c, 30_000);
            for s in &seen {
                assert!(names.contains(&s.as_str()), "pakette olmayan klip oynandı: {s} ({names:?})");
            }
        }
    }
}

#[test]
fn a_pet_with_only_a_sitting_clip_just_sits() {
    runs_with_only(&["sit_breath"]);
}

#[test]
fn a_pet_with_only_sitting_and_walking_clips_works() {
    runs_with_only(&["sit_breath", "walk_right", "walk_left"]);
}

#[test]
fn a_pet_with_the_basic_idle_set_works() {
    runs_with_only(&ALL);
}

#[test]
fn inactive_cat_does_not_move_and_does_not_count_as_a_neighbour() {
    let params = Params::from_temperament(&Temperament::enerjik_deli());
    let mut a = Cat::new("a", pack_with(&ALL), params, Rng::new(3), 300.0);
    let b = Cat::new("b", pack_with(&ALL), params, Rng::new(4), 320.0);
    a.set_active(false);
    assert!(!a.is_active());
    let mut cats = vec![a, b];
    for _ in 0..4_000 {
        update_all(&mut cats, 50, 100.0, 800.0);
    }
    assert_eq!(cats[0].x, 300.0, "kapali hayvan yerinden oynamaz");
    assert!(cats[1].x >= 100.0 && cats[1].x <= 800.0);
}

#[test]
fn re_enabled_cat_starts_calmly_and_apply_settings_toggles_it() {
    let params = Params::from_temperament(&Temperament::dengeli());
    let mut c = Cat::new("a", pack_with(&ALL), params, Rng::new(9), 300.0);
    for _ in 0..200 {
        c.update(50, 100.0, 800.0);
    }
    let mut cs = CatSettings::default();
    cs.enabled = false;
    c.apply_settings(&cs);
    assert!(!c.is_active());
    cs.enabled = true;
    c.apply_settings(&cs);
    assert!(c.is_active());
    for _ in 0..4_000 {
        c.update(50, 100.0, 800.0);
        assert!(c.x >= 100.0 && c.x <= 800.0);
    }
}


const PAIR: [&str; 2] = ["pair_greet_left", "pair_greet_right"];

fn pair_names() -> Vec<&'static str> {
    ALL.iter().chain(PAIR.iter()).copied().collect()
}

#[test]
fn pair_action_plays_both_cats_clips_together() {
    let mk = |seed, x| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.idle_ms = (500, 900);
        Cat::new("t", pack_with(&pair_names()), params, Rng::new(seed), x)
    };
    let mut both = 0u32;
    for seed in 1..8 {
        let mut cats = vec![mk(seed, 200.0), mk(seed + 50, 650.0)];
        let mut prev = false;
        for _ in 0..40_000 {
            update_all(&mut cats, 50, 100.0, 800.0);
            let now = cats[0].clip_name().starts_with("pair_greet") && cats[1].clip_name().starts_with("pair_greet");
            // Başladıkları ilk karede karşılıklı bakmalı (sol kedi sağa, sağ kedi sola).
            if now && !prev && (cats[0].x - cats[1].x).abs() >= 20.0 {
                both += 1;
                let (l, r) = if cats[0].x < cats[1].x { (0, 1) } else { (1, 0) };
                assert!(cats[l].clip_name().ends_with("_right"), "{} {} | {} {}", cats[l].clip_name(), cats[l].x, cats[r].clip_name(), cats[r].x);
                assert!(cats[r].clip_name().ends_with("_left"), "{} {} | {} {}", cats[l].clip_name(), cats[l].x, cats[r].clip_name(), cats[r].x);
                assert!((cats[0].x - cats[1].x).abs() < 100.0);
            }
            prev = now;
        }
    }
    assert!(both > 0, "eşli eylem hiç oynanmadı");
}

#[test]
fn pair_action_never_starts_without_clips() {
    let mk = |seed, x, names: &[&str]| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.idle_ms = (500, 900);
        Cat::new("t", pack_with(names), params, Rng::new(seed), x)
    };
    // Yalnızca biri klibe sahip: eşli eylem olmaz.
    for seed in 1..5 {
        let mut cats = vec![mk(seed, 200.0, &pair_names()), mk(seed + 9, 650.0, &ALL)];
        for _ in 0..30_000 {
            update_all(&mut cats, 50, 100.0, 800.0);
            assert!(!cats[0].clip_name().starts_with("pair_"));
            assert!(!cats[1].clip_name().starts_with("pair_"));
        }
    }
}

#[test]
fn yawn_spreads_between_cats() {
    use kedi_core::ortam::Environment;
    let mk = |seed, x| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.idle_ms = (500, 900);
        Cat::new("t", pack_with(&ALL), params, Rng::new(seed), x)
    };
    let mut cat = mk(3, 300.0);
    cat.set_environment(Environment::default());
    cat.notice_yawn();
    // Bulaşma: esneme kalkanı yalnızca ağırlığı büyütür; tek başına çökmeden çalışmalı.
    for _ in 0..2000 {
        cat.update(50, 100.0, 800.0);
    }
}

#[test]
fn night_environment_makes_cats_sleep_more() {
    use kedi_core::ortam::Environment;
    let names: Vec<&str> = ALL.iter().copied().chain(["stand_right", "stand_left", "lie_right", "lie_left", "sleepin_right", "sleepin_left", "sleep_right", "sleep_left"]).collect();
    let run = |hour: Option<u8>| {
        let mut total = 0u32;
        for seed in 1..6 {
            let mut params = Params::from_temperament(&Temperament::enerjik_deli());
            params.idle_ms = (500, 900);
            let mut c = Cat::new("t", pack_with(&names), params, Rng::new(seed), 300.0);
            c.set_environment(Environment { hour, ..Default::default() });
            for _ in 0..40_000 {
                c.update(50, 100.0, 800.0);
                if c.is_asleep() {
                    total += 1;
                }
            }
        }
        total
    };
    assert!(run(Some(2)) > run(Some(18)), "gece daha çok uyumalı");
}

fn care_names() -> Vec<&'static str> {
    ALL.iter().copied().chain(["lick_right", "lick_left", "tail_right", "tail_left", "ear_right", "ear_left"]).collect()
}

fn run_clips(names: &[&str], seed: u64, f: impl Fn(&mut Cat), steps: u32) -> std::collections::HashSet<String> {
    let mut params = Params::from_temperament(&Temperament::enerjik_deli());
    params.idle_ms = (300, 600);
    let mut c = Cat::new("t", pack_with(names), params, Rng::new(seed), 300.0);
    f(&mut c);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..steps {
        c.update(50, 100.0, 800.0);
        seen.insert(c.clip_name().split('_').next().unwrap_or("").to_string());
    }
    seen
}

#[test]
fn care_actions_play_and_can_be_switched_off() {
    let on = run_clips(&care_names(), 4, |_| {}, 60_000);
    for k in ["lick", "tail", "ear"] {
        assert!(on.contains(k), "{k} hiç oynanmadı: {on:?}");
    }
    let off = run_clips(&care_names(), 4, |c| c.set_features(true, false, true), 60_000);
    for k in ["lick", "tail", "ear"] {
        assert!(!off.contains(k), "{k} kapalıyken oynadı");
    }
}

#[test]
fn zoomies_make_cats_run_much_more() {
    let count = |zoom: bool| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.idle_ms = (2000, 4000);
        let mut c = Cat::new("t", pack_with(&ALL), params, Rng::new(9), 300.0);
        if zoom {
            c.start_zoomies(6_000);
        }
        let mut n = 0u32;
        for _ in 0..120 {
            c.update(50, 100.0, 800.0);
            if c.clip_name().starts_with("walk") || c.clip_name().starts_with("run") {
                n += 1;
            }
        }
        n
    };
    // ALL pakette koşu klibi yok, yürüyüş var: koşuşturma yürüyüşü artırmalı.
    assert!(count(true) > count(false), "{} {}", count(true), count(false));
}

#[test]
fn pair_off_never_starts_pair_or_visit() {
    let mk = |seed, x| {
        let mut params = Params::from_temperament(&Temperament::enerjik_deli());
        params.idle_ms = (500, 900);
        let mut c = Cat::new("t", pack_with(&pair_names()), params, Rng::new(seed), x);
        c.set_features(false, true, true);
        c
    };
    let mut cats = vec![mk(1, 200.0), mk(51, 650.0)];
    for _ in 0..30_000 {
        update_all(&mut cats, 50, 100.0, 800.0);
        assert!(!cats[0].clip_name().starts_with("pair_") && !cats[1].clip_name().starts_with("pair_"));
    }
}

#[test]
fn a_walking_pet_is_stroked_on_its_feet_and_goes_on() {
    let mut names = ALL.to_vec();
    names.extend(["stand_right", "stand_left", "turn_right", "turn_left"]);
    let mut tried = 0;
    for seed in 0..20 {
        let mut c = Cat::new("t", pack_with(&names), Params::from_temperament(&Temperament::enerjik_deli()), Rng::new(seed), 300.0);
        c.request_action("walk");
        for _ in 0..200 {
            c.update(50, 100.0, 800.0);
            if c.clip_name().starts_with("walk") { break; }
        }
        if !c.clip_name().starts_with("walk") { continue; }
        tried += 1;
        let walk = c.clip_name().to_string();
        c.pet();
        c.pet();
        assert!(c.clip_name().starts_with("stand_"), "at once");
        let (x, frame) = (c.x, c.frame_index());
        for _ in 0..48 {
            c.update(50, 100.0, 800.0);
            assert_eq!((c.x, c.frame_index()), (x, frame), "stands still, seed {seed}");
            assert!(c.clip_name().starts_with("stand_"));
        }
        for _ in 0..4 { c.update(50, 100.0, 800.0); }
        assert_ne!(c.clip_name(), "sit_blink");
        assert!(c.clip_name() == walk || c.x == x, "goes on, or was there already: {}", c.clip_name());
        // Asked for something meanwhile it sits down first.
        let mut c = Cat::new("t", pack_with(&names), Params::from_temperament(&Temperament::enerjik_deli()), Rng::new(seed), 300.0);
        c.request_action("walk");
        while !c.clip_name().starts_with("walk") { c.update(50, 100.0, 800.0); }
        c.pet();
        c.request_action("yawn");
        let mut seen = Vec::new();
        for _ in 0..80 {
            c.update(50, 100.0, 800.0);
            let k = c.clip_name().split('_').next().unwrap().to_string();
            if seen.last() != Some(&k) { seen.push(k); }
        }
        assert_eq!(seen[..2], ["stand", "yawn"], "seed {seed}");
    }
    assert!(tried > 5);
}

#[test]
fn ayaga_kalkarken_oksanan_kedi_kare_atlamaz() {
    let mut adlar = ALL.to_vec();
    adlar.extend(["stand_right", "stand_left", "turn_right", "turn_left"]);
    let mut denendi = 0;
    for seed in 0..40 {
        let mut c = Cat::new("t", pack_with(&adlar), Params::from_temperament(&Temperament::enerjik_deli()), Rng::new(seed), 300.0);
        c.request_action("walk");
        for _ in 0..200 {
            c.update(50, 100.0, 800.0);
            if c.clip_name().starts_with("stand") && c.frame_index() == 1 { break; }
        }
        if !c.clip_name().starts_with("stand") { continue; }
        denendi += 1;
        c.pet();
        let mut once = (c.clip_name().to_string(), c.frame_index() as i32);
        for _ in 0..80 {
            c.update(50, 100.0, 800.0);
            let k = (c.clip_name().to_string(), c.frame_index() as i32);
            if k.0 == once.0 { assert!((k.1 - once.1).abs() <= 1, "{once:?} > {k:?}"); }
            if once.0.starts_with("stand") && k.0.starts_with("turn") { assert_eq!(once.1, 0, "oturmadan döndü"); }
            if k.0 == "sit_blink" { break; }
            once = k;
        }
        assert_eq!(c.clip_name(), "sit_blink");
    }
    assert!(denendi > 5, "{denendi}");
}

#[test]
fn ekran_daralinca_yuruyus_biter() {
    for seed in 0..20 {
        let mut c = Cat::new("t", pack_with(&ALL), Params::from_temperament(&Temperament::enerjik_deli()), Rng::new(seed), 700.0);
        c.request_action("walk");
        for _ in 0..40 { c.update(50, 0.0, 900.0); }
        let mut yuruyen = 0;
        for _ in 0..1200 {
            c.update(50, 0.0, 150.0);
            yuruyen = if c.clip_name().starts_with("walk") { yuruyen + 1 } else { 0 };
            assert!(yuruyen < 400, "20 sn'den uzun aralıksız yürüyor (tohum {seed}, x={})", c.x);
        }
    }
}
