//! How a winged pet comes down from three heights, a picture every so many ms in one frame, or as a film
//! (raw RGB, 25 per second) with `film`: cargo run -p kedi-core --example soar_png -- OUT.png [SEED] [film]
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 1500;
const TOP: f32 = 700.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    let film = args.iter().any(|a| a == "film");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/ejderya/paketler/temel");
    let pack = Arc::new(Pack::load(&root).0);
    let runs = [(80.0, 0.0, 230u32), (230.0, 0.0, 380), (560.0, 8.0, 720)];
    let tall: u32 = runs.iter().map(|r| r.2).sum();
    let mut sheet = vec![150u8; (W * tall * 3) as usize];
    let mut y0 = 0;
    for (n, (up, throw, high)) in runs.into_iter().enumerate() {
        let mut c = Cat::new(&format!("s{seed}"), pack.clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(seed), 560.0 + 17.0 * (seed * 3 + n as u64) as f32);
        c.set_ceiling(TOP);
        c.grab(c.x, 40.0);
        let (x, mut t, mut let_go) = (c.x, 0i32, false);
        let mut stop = 0;
        while stop < 700 {
            if t < 1000 {
                c.drag_to(x + throw * ((t - 900) / 16).max(0) as f32, 40.0 + up * (t as f32 / 700.0).min(1.0));
            } else if !let_go {
                c.let_go();
                let_go = true;
            }
            c.update(20, 56.0, W as f32 - 56.0);
            t += 20;
            stop += if let_go && !c.is_carried() { 20 } else { 0 };
            let show = let_go && c.is_carried() && (t - 1020) % 240 == 0;
            if film && t % 40 == 0 || !film && show {
                let buf = render_scene_with(&[&c], None, W, high, 1.0, high as i32 - 12, 100, 30);
                if film {
                    let h = 720;
                    let mut rgb = vec![150u8; (W * h * 3) as usize];
                    over(&mut rgb, &buf, (h - high) as usize);
                    std::io::stdout().write_all(&rgb).unwrap();
                } else {
                    over(&mut sheet, &buf, y0 as usize);
                }
            }
        }
        y0 += high;
    }
    if !film {
        image::save_buffer(&args[0], &sheet[..(W * y0 * 3) as usize], W, y0, image::ColorType::Rgb8).unwrap();
    }
}

fn over(rgb: &mut [u8], buf: &[u8], row: usize) {
    for (i, p) in buf.chunks(4).enumerate() {
        for k in 0..3 {
            let to = &mut rgb[(row * W as usize + i) * 3 + k];
            *to = (p[2 - k] as u32 + *to as u32 * (255 - p[3] as u32) / 255).min(255) as u8;
        }
    }
}
