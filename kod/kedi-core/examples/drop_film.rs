//! Films picking up, carrying and dropping a pet from the engine: raw RGB frames on stdout, 30 per second.
//! cargo run --release -p kedi-core --example drop_film -- PET HEIGHT | ffmpeg ...
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 960;
const H: u32 = 720;
const SCALE: u32 = 2;
const BACK: [u32; 3] = [196, 208, 222];

fn main() {
    let pet = std::env::args().nth(1).expect("PET HEIGHT");
    let height: f32 = std::env::args().nth(2).expect("PET HEIGHT").parse().unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let (pack, _) = Pack::load(&root.join(&pet).join("paketler/temel"));
    let hi = (W / SCALE) as f32;
    let mut c = Cat::new(&pet, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(2), hi / 2.0);
    let mut out = std::io::stdout().lock();
    for n in 0..240u32 {
        let t = n as f32 / 30.0;
        if n == 15 {
            c.grab(hi / 2.0, 90.0);
        }
        if (15..75).contains(&n) {
            let up = ((t - 0.5) / 1.4).clamp(0.0, 1.0);
            c.drag_to(hi / 2.0, 90.0 + height * up * up * (3.0 - 2.0 * up));
        }
        if n == 75 {
            c.let_go();
        }
        for _ in 0..3 {
            c.update(11, 0.0, hi);
        }
        let buf = render_scene_with(&[&c], None, W, H, SCALE as f32, H as i32 - 40, 100, 30);
        let mut rgb = vec![0u8; (W * H * 3) as usize];
        for i in 0..(W * H) as usize {
            let alpha = buf[i * 4 + 3] as u32;
            for k in 0..3 {
                rgb[i * 3 + k] = (buf[i * 4 + 2 - k] as u32 + BACK[k] * (255 - alpha) / 255).min(255) as u8;
            }
        }
        out.write_all(&rgb).unwrap();
        eprintln!("{n} {} {} {:.1} {:.1}", c.clip_name(), c.frame_index(), c.x, c.alt());
    }
}
