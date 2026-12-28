//! Nobody changes its pose from one picture to the next: every clip begins in the pose the last one ended in, looks the
//! same way, and nobody is somewhere else at once. The poses are those of the curriculum (`rehber/mufredat.json`).
mod common;
use common::{packs, Desk, PETS};
use kedi_core::behavior::together::offers;
use kedi_core::behavior::Cat;
use kedi_core::dene::Tryout;
use kedi_core::pack::Pack;
use kedi_core::panel::CatInfo;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

/// Clips that run on: they may be left and entered at any picture.
const LOOPS: [&str; 8] = ["sit", "sleep", "panic", "brake", "look", "fly", "strafe", "dive"];
/// So much of two pictures is the same when nobody sees the change.
const SAME: f32 = 0.7;

/// (first pose, last pose) of every clip in the curriculum.
fn curriculum() -> &'static HashMap<String, (String, String)> {
    static C: OnceLock<HashMap<String, (String, String)>> = OnceLock::new();
    C.get_or_init(|| {
        let j: serde_json::Value = serde_json::from_str(include_str!("../../../rehber/mufredat.json")).unwrap();
        let mut out = HashMap::new();
        for kind in j["turler"].as_object().unwrap().values() {
            for k in kind["klipler"].as_array().unwrap() {
                let t = |n: &str| k[n].as_str().unwrap().to_string();
                out.insert(t("ad"), (t("bas"), t("son")));
            }
        }
        out
    })
}

fn root(clip: &str) -> &str {
    clip.trim_end_matches("_left").trim_end_matches("_right")
}

fn side(clip: &str) -> &str {
    if clip.ends_with("_left") { "left" } else if clip.ends_with("_right") { "right" } else { "" }
}

/// On its feet is on its feet: the clips of the old sheets go from one to the other by themselves.
fn plain(pose: &str) -> &str {
    match pose {
        "kosu" | "pusu" | "yeme" | "arka_ayak" => "ayakta",
        p => p,
    }
}

fn poses(p: &Pack, clip: &str) -> Option<(String, String)> {
    if root(clip) == "about" {
        return Some(("on_oturma".into(), "from the front".into()));
    }
    if let Some(s) = p.get(clip).and_then(|c| c.scene.as_ref()) {
        let pose = |f: &(String, u32)| match (f.0.as_str(), f.1) {
            ("sit_breath", _) => "on_oturma",
            ("turn", _) => "yan_oturma",
            ("stand", 4) => "ayakta",
            ("stand", _) => "yari_kalkik",
            ("lie", _) => "yatma",
            ("eat", _) => "half way down",
            _ => "uyku_kivrik",
        }.to_string();
        return Some((pose(&s.from), pose(s.to.as_ref().unwrap_or(&s.from))));
    }
    curriculum().get(root(clip)).cloned()
}

/// What is on the screen of one pet.
#[derive(Clone)]
struct Seen {
    clip: String,
    frame: u32,
    x: f32,
    up: f32,
    free: bool,
}

fn seen(c: &Cat) -> Option<Seen> {
    c.current_clip()?;
    let free = !c.is_carried() && c.scene_guests().is_empty();
    Some(Seen { clip: c.clip_name().into(), frame: c.frame_index(), x: c.x, up: c.alt() * c.size_ratio() + c.lift(), free })
}

/// How much of the two pictures is the same, 0 to 1.
fn same(p: &Pack, a: &Seen, b: &Seen) -> f32 {
    let (Some(ca), Some(cb)) = (p.get(&a.clip), p.get(&b.clip)) else { return 0.0 };
    let on = |c: &kedi_core::pack::Clip, f: u32, x: i32, up: i32| {
        let (x, y) = (x + c.frame_w as i32 / 2, c.ground_y as i32 - up);
        x >= 0 && y >= 0 && x < c.frame_w as i32 && y < c.frame_h as i32 && c.pixel(f.min(c.frame_count - 1), x as u32, y as u32)[3] > 30
    };
    let (mut both, mut any) = (0, 0);
    for up in -20..180 {
        for x in -130..130 {
            let (p, q) = (on(ca, a.frame, x, up), on(cb, b.frame, x, up));
            both += (p && q) as u32;
            any += (p || q) as u32;
        }
    }
    both as f32 / any.max(1) as f32
}

/// The pose of this picture, if it is one that a clip may begin or end with.
fn pose(p: &Pack, s: &Seen) -> Option<String> {
    let (first, last) = poses(p, &s.clip)?;
    let n = p.get(&s.clip)?.frame_count;
    let any = LOOPS.contains(&root(&s.clip).split('_').next().unwrap_or(""));
    if first == last && any || s.frame == 0 {
        Some(plain(&first).into())
    } else if s.frame + if p.get(&s.clip)?.frame_ms < 80 { 2 } else { 1 } >= n {
        Some(plain(&last).into())
    } else {
        None
    }
}

/// Why the step from `a` to `b` is a jump.
fn jump(p: &Pack, a: &Seen, b: &Seen, melts: bool) -> Option<String> {
    if a.clip == b.clip || !a.free || !b.free || melts || a.up > 1.0 || b.up > 1.0 {
        return None;
    }
    // The slide ends low on the feet, and from there it sits back.
    if a.clip.starts_with("brake") && b.clip.starts_with("stand") && b.frame == 1 && side(&a.clip) == side(&b.clip) {
        return None;
    }
    // In a fright it runs off in the middle of a step.
    if (a.clip.starts_with("walk") || a.clip.starts_with("run")) && ["run", "panic"].contains(&root(&b.clip)) && side(&a.clip) == side(&b.clip) {
        return None;
    }
    // At the box it lifts its front paws in the middle of a step.
    if a.clip.starts_with("walk") && b.clip.starts_with("boxin") && b.frame == 1 && side(&a.clip) == side(&b.clip) {
        return None;
    }
    // Startled in the middle of turning round.
    if a.clip.starts_with("about") && b.clip.starts_with("shock") {
        return None;
    }
    // A bird rests on its feet: sitting sideways and standing are one picture.
    let bird = p.get("stand_right").is_some_and(|c| c.frame_count == 2);
    let feet = |x: Option<String>| x.map(|x| if bird && (x == "yan_oturma" || x == "yari_kalkik") { "ayakta".to_string() } else { x });
    let (from, to) = (feet(pose(p, a)), feet(pose(p, b)));
    // A pet that rests sideways shows a side then too: its plain sitting clip looks to the right.
    let sideways = p.has("about_left");
    let looks_right = |c: &str| sideways && c.starts_with("sit_") && !c.ends_with("_left");
    let front = if sideways { "from the front" } else { "on_oturma" };
    let turned = (side(&a.clip) != side(&b.clip) || looks_right(&a.clip) != looks_right(&b.clip)) && (if looks_right(&a.clip) { "right" } else { side(&a.clip) }) != (if looks_right(&b.clip) { "right" } else { side(&b.clip) }) && from.as_deref() != Some(front);
    if from.is_some() && from == to && !turned || same(p, a, b) >= SAME {
        return None;
    }
    let name = |s: &Seen, p: &Option<String>| format!("{} {}", root(&s.clip), p.as_deref().unwrap_or("half way"));
    Some(format!("{} > {}{}", name(a, &from), name(b, &to), if turned && from == to { " (other side)" } else { "" }))
}

/// The drawings of the way into the box and out of it show the pet beside its place.
fn boxed(p: &Pack, clip: &str) -> bool {
    p.get(clip).and_then(|c| c.scene.as_ref()).is_some_and(|s| s.object.as_ref().is_some_and(|o| o.role == "box"))
}

/// Presses one button and watches everybody until it is over.
fn watch(found: &mut BTreeMap<String, (u32, String)>, (width, size, seed): (f32, u8, u64), what: &str, press: &dyn Fn(&mut Tryout, &mut Desk)) {
    let mut d = Desk::with_objects(width, size, seed);
    let mut t = Tryout::default();
    let mut old: Vec<Option<Seen>> = d.cats.iter().map(seen).collect();
    press(&mut t, &mut d);
    let mut after = 0;
    for n in 0..1500 {
        d.try_tick(&mut t);
        for (i, c) in d.cats.iter().enumerate() {
            let now = seen(c);
            if let (Some(a), Some(b)) = (&old[i], &now) {
                let mut why = jump(&c.pack, a, b, c.melting().is_some());
                // The fastest of all is the panic run, and for the smallest the first step of a leap. Over the edge of the screen and in on the other side is no jump.
                let far = (a.x - b.x).abs();
                let outside = |x: f32| x < 0.0 || x > width;
                if far > 26.0 * c.size_ratio().max(0.4) && a.free && b.free && !(outside(a.x) && outside(b.x)) && !boxed(&c.pack, &a.clip) && !boxed(&c.pack, &b.clip) {
                    why = Some(format!("{} > {} moved", a.clip, b.clip));
                }
                if let Some(w) = why {
                    let e = found.entry(format!("{} {w}", PETS[i])).or_insert_with(|| (0, format!("{what}, width {width}, size {size}, seed {seed}, {:.2} s: {}.{} > {}.{}", n as f32 * 0.04, a.clip, a.frame, b.clip, b.frame)));
                    e.0 += 1;
                }
            }
            old[i] = now;
        }
        after += !t.is_busy() as u32;
        if after > 100 {
            break;
        }
    }
}

fn every_button(width: f32, size: u8, seeds: u64) {
    let mut found = BTreeMap::new();
    for (i, pet) in PETS.iter().enumerate() {
        for seed in 1..=seeds {
            for o in offers(&packs()[i]) {
                watch(&mut found, (width, size, seed), &format!("together {pet} {}", o.root), &|t, d| t.ask_scene(&o.root, Some(pet.to_string()), &mut d.ball));
            }
            for (_, a) in CatInfo::from_pack(pet, pet, &packs()[i]).tests {
                if a != "weather" {
                    watch(&mut found, (width, size, seed), &format!("{pet} {a}"), &|t, d| t.ask(&[(i, a)], &mut d.ball));
                }
            }
        }
    }
    let mut list: Vec<_> = found.iter().collect();
    list.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
    let text: Vec<String> = list.iter().map(|(k, (n, w))| format!("{n:4} {k}   [{w}]")).collect();
    assert!(text.is_empty(), "{} kinds of jumps, {} times:\n{}", text.len(), list.iter().map(|l| l.1 .0).sum::<u32>(), text.join("\n"));
}

/// Whatever it does, a pet that is asked for something else is there soon: nobody waits for the end of a long scene.
#[test]
fn a_called_pet_comes_soon() {
    let (mut worst, mut bad) = ((0.0f32, String::new()), Vec::new());
    for (i, pet) in PETS.iter().enumerate() {
        for (_, a) in CatInfo::from_pack(pet, pet, &packs()[i]).tests {
            // A ride and a flight end in the air.
            if matches!(a, "weather" | "wake" | "yawn" | "ride" | "fly" | "strafe" | "tease") {
                continue;
            }
            for after in [10, 40, 90, 160, 260, 400] {
                let mut d = Desk::with_objects(640.0, 30, 2);
                // Alone, or the fire of the others makes it run off instead.
                (0..d.cats.len()).filter(|j| *j != i).for_each(|j| d.cats[j].set_active(false));
                let mut t = Tryout::default();
                t.ask(&[(i, a)], &mut d.ball);
                for _ in 0..after {
                    d.try_tick(&mut t);
                }
                if d.cats[i].is_airborne() || d.cats[i].is_carried() || d.cats[i].is_hidden() {
                    continue;
                }
                let doing = d.cats[i].clip_name().to_string();
                let next = if d.cats[i].pack.has("yawn_right") { "yawn" } else { "ear" };
                if a == next {
                    continue;
                }
                d.cats[i].try_action(next);
                let n = (0..400).find(|_| {
                    d.tick(None);
                    d.cats[i].clip_name().starts_with(next) && d.cats[i].frame_index() > 0
                });
                let s = n.map_or(99.0, |n| n as f32 * 0.04);
                let what = format!("{pet} {a} after {after} ticks ({doing}): {s:.1} s");
                if s > worst.0 {
                    worst = (s, what.clone());
                }
                if s > 4.0 {
                    bad.push(what);
                }
            }
        }
    }
    println!("slowest: {}", worst.1);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn nobody_jumps_full_hd() {
    every_button(640.0, 30, 3);
}

#[test]
fn nobody_jumps_at_100_percent() {
    every_button(1920.0, 30, 2);
}

#[test]
fn nobody_jumps_narrow_small() {
    every_button(455.0, 10, 2);
}
