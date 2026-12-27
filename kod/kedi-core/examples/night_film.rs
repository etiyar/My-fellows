//! One picture of a warm night: raw RGB on stdout, 960 x 540, one frame per second for 40 seconds.
use kedi_core::behavior::{update_all, Cat};
use kedi_core::ortam::Environment;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut c: Vec<Cat> = [("ejderya", 240.0), ("refik", 100.0), ("hanim", 400.0)]
        .into_iter()
        .enumerate()
        .map(|(i, (p, x))| Cat::new(p, Arc::new(Pack::load(&root.join(p).join("paketler/temel")).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(3 + i as u64), x))
        .collect();
    for k in &mut c {
        k.set_environment(Environment { hour: Some(1), battery_pct: None, charging: false });
    }
    c[0].request_action("sleep");
    for n in 0..40 * 50 {
        if n == 400 {
            c[1].request_action("snuggle");
            c[2].request_action("snuggle");
        }
        update_all(&mut c, 20, 0.0, 480.0);
        if n % 50 == 0 {
            let b = render_scene_with(&c.iter().collect::<Vec<_>>(), None, 960, 540, 2.0, 500, 100, 30);
            let rgb: Vec<u8> = b.chunks(4).flat_map(|p| [(2, 34u32), (1, 40), (0, 66)].map(|(k, bg)| (p[k] as u32 + bg * (255 - p[3] as u32) / 255).min(255) as u8)).collect();
            std::io::stdout().write_all(&rgb).unwrap();
        }
    }
}
