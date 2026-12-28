//! The drawn scenes and the fire on screens that are narrower than a monitor.
mod common;
use common::{packs, Desk};
use kedi_core::behavior::together::offers;
use kedi_core::dene::{Note, Tryout};
/// 400 px is a phone in portrait with large pets. Only what crosses the screen may say that there is no room.
#[test]
fn every_scene_plays_on_a_narrow_screen() {
    let mut roots: Vec<String> = packs().iter().flat_map(|p| offers(p)).map(|o| o.root).collect();
    roots.sort(); roots.dedup(); roots.push(":tease".into()); roots.push(":strafe".into()); roots.push(":warmbed".into());
    let mut bad = String::new();
    for w in [410.0f32, 455.0, 520.0, 600.0] {
        let mut line = String::new();
        for r in &roots {
            let (mut ok, mut why) = (0, String::new());
            for seed in 1..=4 {
                let mut d = Desk::new(w, 30, seed);
                let mut t = Tryout::default();
                if let Some(a) = r.strip_prefix(':') { let i = if a == "tease" { 1 } else { 3 }; t.ask(&[(i, Box::leak(a.to_string().into_boxed_str()))], &mut d.ball); } else { t.ask_scene(r, None, &mut d.ball); }
                let mut seen = false;
                for _ in 0..1500 {
                    let n = d.try_tick(&mut t);
                    seen |= match r.strip_prefix(':') { Some("tease") => d.cats[1].clip_name().starts_with("panic"), Some("strafe") => d.cats[3].clip_name().starts_with("dive"), Some(a) => d.cats[3].clip_name().starts_with(a), None => d.cats.iter().any(|c| c.clip_name().starts_with(r.as_str())) };
                    if let Some(Note::Failed(e)) = n { why = format!("{e:?}"); break; }
                    if seen { break; }
                }
                ok += seen as i32;
            }
            if w < 500.0 && matches!(r.as_str(), "carry" | "heat") && why == "NoRoom" { continue; }
            // The butterfly has a will of its own, and five pets on 300 px leave little room to catch a disc.
            if ok < if r == "catch" || r == "snatch" && w < 455.0 { 3 } else { 4 } { line += &format!("{r} {ok}/4 {why}; "); }
        }
        if !line.is_empty() { bad += &format!("{w}: {line}\n"); }
    }
    assert!(bad.is_empty(), "{bad}");
}
