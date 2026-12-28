//! Films the whole desktop: all pets, the objects and one press in the test menu. Raw RGB frames (25 per second) on stdout.
//! cargo run --release -p kedi-core --example desk_film -- WIDTH HEIGHT SECONDS SEED together:SCENE|PET:ACTION|rain|snow|ball|wait [pets,off] [objects,on] | ffmpeg ...
use kedi_core::desk::{Desk, Input, Picture};
use kedi_core::panel::PanelEvent;
use kedi_core::pet::PetInfo;
use kedi_core::settings::{CatSettings, Settings};
use std::io::Write;

const BACK: [u32; 3] = [196, 208, 222];

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<i32>().unwrap();
    let (w, h, secs, seed) = (n(0), n(1), n(2), n(3) as u64);
    let list = |i: usize| a.get(i).map(|s| s.split(',').map(str::to_string).collect::<Vec<_>>()).unwrap_or_default();
    let (off, on) = (list(5), list(6));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut s = Settings::default();
    s.ensure_objects();
    for p in PetInfo::discover(&root) {
        s.cats.insert(p.key.clone(), CatSettings { enabled: !off.contains(&p.key), ..CatSettings::default() });
    }
    for o in s.objects.iter_mut() {
        o.enabled |= on.contains(&o.id);
    }
    if a[4] == "ball" {
        s.ball_play = kedi_core::settings::Frequency::Often;
    }
    let mut d = Desk::new(&root, s, w, h, seed);
    let input = Input { cursor: (w / 2, 10), minute: 720, date: (2026, 6, 1), ..Input::default() };
    for _ in 0..500 {
        d.tick(40, &input);
    }
    let settings = d.settings.clone();
    let sky = kedi_core::ambient::Show::ALL.into_iter().find(|s| format!("{s:?}").to_lowercase() == a[4]);
    if let Some(show) = sky {
        d.world.ambient.request(show, 400.0);
    } else if let Some(root) = a[4].strip_prefix("together:") {
        d.on_event(PanelEvent::Together(root.to_string()), &settings);
    } else if let Some((pet, action)) = a[4].split_once(':') {
        let infos = d.infos();
        let i = infos.iter().position(|c| c.key == pet).expect("pet");
        let action = infos[i].tests.iter().find(|t| t.1 == action).expect("action").1;
        d.on_event(PanelEvent::Test(vec![(i, action)]), &settings);
    }
    let mut last = None;
    let mut out = std::io::stdout().lock();
    for f in 0..secs * 25 {
        d.tick(40, &input);
        let clips: Vec<String> = d.cats.iter().filter(|c| c.is_active()).map(|c| format!("{} {}.{} x{:.0} u{:.0}", c.name, c.clip_name(), c.frame_index(), c.x, c.lift() + c.alt())).collect();
        eprintln!("{:.2} {:?} | {}", f as f32 * 0.04, d.note, clips.join(" | "));
        last = d.picture().or(last);
        let mut rgb: Vec<u8> = BACK.iter().map(|v| *v as u8).cycle().take((w * h * 3) as usize).collect();
        for p in last.iter().chain(d.ball_picture().iter()) {
            paste(&mut rgb, (w, h), p);
        }
        out.write_all(&rgb).unwrap();
    }
}

fn paste(rgb: &mut [u8], (w, h): (i32, i32), p: &Picture) {
    for y in 0..p.h {
        for x in 0..p.w {
            let (tx, ty) = (x + p.x, y + p.y);
            if tx < 0 || ty < 0 || tx >= w || ty >= h {
                continue;
            }
            let (i, o) = (((y * p.w + x) * 4) as usize, ((ty * w + tx) * 3) as usize);
            let inv = 255 - p.bgra[i + 3] as u32;
            for k in 0..3 {
                rgb[o + k] = (p.bgra[i + 2 - k] as u32 + rgb[o + k] as u32 * inv / 255).min(255) as u8;
            }
        }
    }
}
