//! One press on a button of the test menu, one show: never by chance, whatever the others are doing at that moment.
mod common;
use common::{packs, Desk, PETS};
use kedi_core::dene::{scenes_alone, Note, Tryout};
use kedi_core::panel::CatInfo;

/// Nobody waits longer than this for what they asked for (s): a small pet on a very wide screen has a long way.
fn slow_from(width: f32) -> f32 {
    if width > 3000.0 { 40.0 } else if width > 1000.0 { 32.0 } else { 25.0 }
}

/// Clips that prove it, by their beginning.
fn proof(action: &str) -> &'static [&'static str] {
    match action {
        "sleep" | "bed" | "sun" => &["sleep", "lie"],
        "fly" => &["takeoff"],
        "fire" | "scorch" => &["breath"],
        "strafe" => &["dive_"],
        "butterfly" => &["turn", "stalk", "gaze"],
        "tease" => &["fright"],
        "ride" => &["mount"],
        _ => &[],
    }
}

/// Presses the button. How long until it was on the screen (s), or what the panel said.
fn press(d: &mut Desk, i: usize, action: &'static str) -> Result<f32, Option<Note>> {
    let mut t = Tryout::default();
    t.ask(&[(i, action)], &mut d.ball);
    let mut last = None;
    for n in 0..3000 {
        if let Some(note) = d.try_tick(&mut t) {
            last = Some(note);
        }
        let c = &d.cats[i];
        let clip = c.clip_name();
        let seen = match action {
            "scene" => scenes_alone(&c.pack).iter().any(|s| clip.starts_with(s.as_str())),
            "box" => c.inside().is_some(),
            "pool" => c.inside().is_some() || clip.starts_with("pawdip"),
            a if proof(a).is_empty() => clip.starts_with(&format!("{a}_")),
            a => proof(a).iter().any(|p| clip.starts_with(p)),
        };
        if seen {
            return Ok(n as f32 * 0.04);
        }
        if matches!(last, Some(Note::Failed(_))) {
            break;
        }
    }
    Err(last)
}

fn all(width: f32, size: u8, seeds: u64) {
    let (mut bad, mut slow) = (Vec::new(), (0.0f32, String::new()));
    for (i, pet) in PETS.iter().enumerate() {
        for (_, a) in CatInfo::from_pack(pet, pet, &packs()[i]).tests {
            if matches!(a, "weather" | "wake") {
                continue;
            }
            for seed in 1..=seeds {
                match press(&mut Desk::with_objects(width, size, seed), i, a) {
                    Ok(t) if t > slow_from(width) => bad.push(format!("{width} {size} {pet} {a} seed {seed}: came after {t:.0} s")),
                    Ok(t) if t > slow.0 => slow = (t, format!("{pet} {a}")),
                    Ok(_) => {}
                    // It bends over the edge of a pool of its own size only, and says so.
                    Err(Some(Note::Failed(kedi_core::behavior::together::Reason::Sizes(..)))) if a == "pool" && size != 30 => {}
                    // A narrow screen may say so, but it has to say so.
                    Err(Some(Note::Failed(why))) if width < 600.0 && why == kedi_core::behavior::together::Reason::NoRoom => println!("no room: {pet} {a}"),
                    Err(e) => bad.push(format!("{width} {size} {pet} {a} seed {seed}: {e:?}")),
                }
            }
        }
    }
    println!("{width} {size}: slowest {:.0} s {}", slow.0, slow.1);
    assert!(bad.is_empty(), "{} failed: {bad:#?}", bad.len());
}

#[test]
fn full_hd() {
    all(640.0, 30, 5);
}

#[test]
fn small_pets_on_a_big_screen() {
    all(1280.0, 15, 3);
}

#[test]
fn everything_at_100_percent_on_a_full_hd_screen() {
    all(1920.0, 30, 2);
}

#[test]
fn everything_at_100_percent_on_a_4k_screen() {
    all(3840.0, 30, 1);
}

#[test]
fn a_narrow_screen() {
    all(455.0, 30, 5);
}
