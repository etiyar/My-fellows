//! A winged pet let go in the air: beats, glides or flies a curve, by height and throw. No jumps, never outside.
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::path::Path;
use std::sync::{Arc, OnceLock};

const DT: u32 = 16;
/// The strongest force that may act on its chest (px/s²): gravity, wings, beat, and the body swinging upright.
const MOST_G: f32 = 5.0 * 1680.0;

fn dragon(seed: u64, x: f32, size: f32, top: f32) -> Cat {
    static P: OnceLock<Arc<Pack>> = OnceLock::new();
    let pack = P.get_or_init(|| Arc::new(Pack::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/ejderya/paketler/temel")).0));
    let mut c = Cat::new(&format!("d{seed}"), pack.clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), x);
    c.set_size_ratio(size);
    c.set_ceiling(top);
    c
}

#[derive(Default, Debug)]
struct Way {
    clips: Vec<String>,
    ms: u32,
    beats: u32,
    /// (from, farthest left, farthest right, end)
    x: (f32, f32, f32, f32),
    turns: u32,
    skid: bool,
}

/// Where its chest is on the screen: what does not move when the drawing changes.
fn chest(c: &Cat) -> (f32, f32) {
    let k = c.current_clip().unwrap();
    let [dx, up] = k.grip.unwrap_or([0.0, 0.0]);
    (c.x + dx * c.size_ratio(), (c.alt() + up) * c.size_ratio())
}

/// Lifts it to `up` over the floor at `x`, throws it with (px per tick) and follows it down.
fn fall(c: &mut Cat, up: f32, throw: (f32, f32), lo: f32, hi: f32, top: f32) -> Way {
    c.grab(c.x, 40.0);
    let (x, h) = (c.x, up + 45.0 * c.size_ratio());
    for _ in 0..80 {
        c.drag_to(x, h);
        c.update(DT, lo, hi);
    }
    for i in 1..=8 {
        c.drag_to(x + throw.0 * i as f32, (h + throw.1 * i as f32).min(top - 60.0 * c.size_ratio()));
        c.update(DT, lo, hi);
    }
    let mut w = Way::default();
    let (mut last, mut speed) = (chest(c), (0.0f32, 0.0f32));
    for _ in 0..2 {
        c.update(DT, lo, hi);
        let now = chest(c);
        speed = ((now.0 - last.0) / 0.016, (now.1 - last.1) / 0.016);
        last = now;
    }
    c.let_go();
    w.x = (c.x, c.x, c.x, c.x);
    let (mut frame, mut faces) = (c.frame_index(), c.facing);
    let mut wings = false;
    while c.is_carried() {
        c.update(DT, lo, hi);
        w.ms += DT;
        assert!(w.ms < 12_000, "stays in the air: {w:?}");
        if !c.is_carried() {
            break;
        }
        let clip = c.clip_name().split('_').next().unwrap().to_string();
        if w.clips.last() != Some(&clip) {
            w.clips.push(clip.clone());
        }
        assert!((lo - 25.0 * c.size_ratio()..=hi + 25.0 * c.size_ratio()).contains(&c.x) && c.alt() >= 0.0, "outside at {} {}", c.x, c.alt());
        if !matches!(clip.as_str(), "land" | "walk" | "run") {
            let now = chest(c);
            let v = ((now.0 - last.0) / 0.016, (now.1 - last.1) / 0.016);
            // The first tick after the hand still settles the grip.
            if w.ms > 2 * DT {
                let force = (v.0 - speed.0).hypot(v.1 - speed.1) / 0.016;
                // Thrown at the edge from close by it has to stop at any price.
                let room = if speed.0 > 0.0 { hi - last.0 } else { last.0 - lo };
                let most = MOST_G + speed.0 * speed.0 / (2.0 * (room - 8.0).max(1.0)) * 1.5;
                assert!(force < most, "{:?} after {} ms at {now:?}: {speed:?} -> {v:?}, {:?}", clip, w.ms, w.clips);
            }
            assert!(now.1 <= top, "over the top: {now:?}");
            (last, speed) = (now, v);
            w.turns += (wings && c.facing != faces) as u32;
            wings |= w.ms > 700; // before that it only finds its way
            if clip == "fly" && c.frame_index() < frame {
                w.beats += 1;
            }
        }
        (frame, faces) = (c.frame_index(), c.facing);
        w.skid |= clip == "walk" || clip == "run";
        w.x = (w.x.0, w.x.1.min(c.x), w.x.2.max(c.x), c.x);
    }
    assert_eq!(c.alt(), 0.0);
    w
}

#[test]
fn from_low_up_two_beats_and_it_lands() {
    for seed in 0..12 {
        let w = fall(&mut dragon(seed, 600.0 + 3.7 * seed as f32, 1.0, 1040.0), 70.0 + 4.0 * seed as f32, (0.0, 0.0), 56.0, 1864.0, 1040.0);
        assert!((1..=2).contains(&w.beats) && w.ms < 2200 && (w.x.2 - w.x.1) < 90.0, "{seed}: {w:?}");
        assert!(w.clips.contains(&"touch".into()) && !w.skid, "{w:?}");
    }
}

#[test]
fn from_the_middle_it_glides_to_one_side() {
    let mut sides = [0, 0];
    for seed in 0..16 {
        let w = fall(&mut dragon(seed, 900.0 + 3.7 * seed as f32, 1.0, 1040.0), 230.0, (0.0, 0.0), 56.0, 1864.0, 1040.0);
        assert!((w.x.3 - w.x.0).abs() > 120.0 && w.turns <= 1, "{seed}: {w:?}");
        assert!(w.clips.ends_with(&["brake".into(), "touch".into(), "land".into()]) && w.clips.contains(&"glide".into()), "{seed}: {w:?}");
        sides[(w.x.3 > w.x.0) as usize] += 1;
    }
    assert!(sides.iter().all(|n| *n >= 3), "always the same side: {sides:?}");
}

#[test]
fn from_high_up_or_thrown_it_flies_a_wide_curve() {
    let (mut turned, mut ways) = (0, std::collections::HashSet::new());
    for seed in 0..16 {
        let w = fall(&mut dragon(seed, 900.0 + 3.7 * seed as f32, 1.0, 1040.0), 800.0, (if seed % 2 == 0 { 9.0 } else { 0.0 }, 0.0), 56.0, 1864.0, 1040.0);
        assert!(w.x.2 - w.x.1 > 300.0 && (2000..9000).contains(&w.ms), "{seed}: {w:?}");
        assert!(w.clips.ends_with(&["brake".into(), "touch".into(), "land".into()]) && !w.skid, "{seed}: {w:?}");
        turned += (w.turns > 0) as u32;
        ways.insert((w.x.3 / 40.0) as i32);
    }
    assert!((4..=15).contains(&turned), "{turned} turned");
    assert!(ways.len() >= 8, "always the same way: {ways:?}");
}

#[test]
fn a_throw_keeps_its_speed_for_a_while() {
    let mut c = dragon(3, 500.0, 1.0, 1040.0);
    c.grab(500.0, 40.0);
    for i in 0..90 {
        c.drag_to(500.0 + 9.0 * (i as f32 - 60.0).max(0.0), 500.0);
        c.update(DT, 56.0, 1864.0);
    }
    c.let_go();
    let x = c.x;
    (0..32).for_each(|_| c.update(DT, 56.0, 1864.0));
    assert!(c.x - x > 170.0, "only {} px in half a second", c.x - x);
}

#[test]
fn any_place_any_size_any_throw() {
    let mut r = Rng::new(5);
    let mut between = |a: f32, b: f32| a + r.next_f32() * (b - a);
    for seed in 0..400 {
        // Phone, full HD three times as big, full HD, 4K.
        let (hi, top) = [(360.0, 700.0), (584.0, 346.0), (1864.0, 1040.0), (3784.0, 2080.0)][seed as usize % 4];
        let size = [1.0, 0.5, 1.7][seed as usize % 3];
        let mut c = dragon(seed, between(56.0, hi), size, top);
        let up = between(0.0, (top - 160.0 * size).max(20.0));
        fall(&mut c, up, (between(-14.0, 14.0), between(-6.0, 10.0)), 56.0, hi, top);
    }
}
