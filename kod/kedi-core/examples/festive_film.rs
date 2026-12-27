//! Films the festive mode: raw RGB frames (30 per second) on stdout.
//! cargo run --release -p kedi-core --example festive_film -- hello|calm|midnight SECONDS WIDTH HEIGHT SCALE PET X ACTION [PET X ACTION]...
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<u32>().unwrap();
    let (w, h, scale) = (n(2), n(3), n(4));
    let back: [u32; 3] = if a[0] == "midnight" { [30, 36, 62] } else { [92, 116, 148] };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut cats: Vec<Cat> = a[5..]
        .chunks(3)
        .enumerate()
        .map(|(i, c)| Cat::new(&c[0], Arc::new(Pack::load(&root.join(&c[0]).join("paketler/temel")).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(3 + i as u64), c[1].parse().unwrap()))
        .collect();
    for (c, who) in cats.iter_mut().zip(a[5..].chunks(3)) {
        c.set_max_alt(130.0);
        c.set_snow(true);
        if who[2] != "-" {
            c.request_action(&who[2]);
        }
    }
    let (lo, hi) = (56.0, (w / scale) as f32 - 56.0);
    let mut world = World::new();
    if a[0] == "hello" {
        world.festive.greet();
    }
    world.sync(&Settings { festive: true, ambient: false, ..Settings::default() }, true, lo, hi);
    if a[0] == "midnight" {
        world.festive.set_date(2027, 1, 1, 0);
    }
    let mut out = std::io::stdout().lock();
    for _ in 0..n(1) * 30 {
        for _ in 0..3 {
            update_all(&mut cats, 11, lo, hi);
            world.air(11, lo, hi, &cats);
        }
        let buf = render_scene_with(&cats.iter().collect::<Vec<_>>(), Some(&world), w, h, scale as f32, h as i32 - 4, 100, 0);
        let mut rgb = vec![0u8; (w * h * 3) as usize];
        for i in 0..(w * h) as usize {
            let alpha = buf[i * 4 + 3] as u32;
            for k in 0..3 {
                rgb[i * 3 + k] = (buf[i * 4 + 2 - k] as u32 + back[k] * (255 - alpha) / 255).min(255) as u8;
            }
        }
        out.write_all(&rgb).unwrap();
    }
}
