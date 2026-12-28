//! Films one ambient show: raw RGB frames (30 per second) on stdout.
//! cargo run --release -p kedi-core --example ambient_film -- rain|snow|leaves|fireflies|star SECONDS
use kedi_core::ambient::Show;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 960;
const H: u32 = 540;
const SCALE: u32 = 2;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let show = Show::ALL.into_iter().find(|s| format!("{s:?}").to_lowercase() == a[0]).expect("which show");
    let back: [u32; 3] = if matches!(show, Show::Fireflies | Show::Star) { [34, 40, 66] } else { [196, 208, 222] };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut cats: Vec<Cat> = [("refik", 180.0), ("hanim", 320.0)]
        .into_iter()
        .enumerate()
        .map(|(i, (p, x))| Cat::new(p, Arc::new(Pack::load(&root.join(p).join("paketler/temel")).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(3 + i as u64), x))
        .collect();
    let mut world = World::new();
    world.ambient.request(show, 200.0);
    let mut out = std::io::stdout().lock();
    for n in 0..a[1].parse::<u32>().unwrap() * 30 {
        for _ in 0..3 {
            update_all(&mut cats, 11, 0.0, (W / SCALE) as f32);
            world.air(11, 0.0, (W / SCALE) as f32, &cats);
        }
        if n % 300 == 200 {
            cats[0].request_action("walk");
        }
        let buf = render_scene_with(&cats.iter().collect::<Vec<_>>(), Some(&world), W, H, SCALE as f32, H as i32 - 40, 100, 30);
        let mut rgb = vec![0u8; (W * H * 3) as usize];
        for i in 0..(W * H) as usize {
            let alpha = buf[i * 4 + 3] as u32;
            for k in 0..3 {
                rgb[i * 3 + k] = (buf[i * 4 + 2 - k] as u32 + back[k] * (255 - alpha) / 255).min(255) as u8;
            }
        }
        out.write_all(&rgb).unwrap();
    }
}
