//! Films a pet using an object, from the engine: raw RGB frames (30 per second) on stdout, one line per frame on stderr.
//! cargo run --release -p kedi-core --example object_film -- PET OBJECT ACTION START_X SECONDS | ffmpeg ...
use kedi_core::behavior::Cat;
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 960;
const H: u32 = 540;
const SCALE: u32 = 3;
const BACK: [u32; 3] = [196, 208, 222];

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [pet, object, action, x, secs] = &a[..] else { panic!("PET OBJECT ACTION START_X SECONDS") };
    let mut s = Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        o.enabled = o.id == *object;
        o.x = 0.6;
    }
    let hi = (W / SCALE) as f32;
    let mut world = World::new();
    world.sync(&s, true, 0.0, hi);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let (pack, warnings) = Pack::load(&root.join(pet).join("paketler/temel"));
    assert!(warnings.is_empty(), "{warnings:?}");
    let mut c = Cat::new(pet, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(3), x.parse().unwrap());
    c.request_action(action);
    let mut out = std::io::stdout().lock();
    for n in 0..secs.parse::<u32>().unwrap() * 30 {
        c.feed_objects(&world.infos());
        for _ in 0..3 {
            c.update(11, 0.0, hi);
        }
        let buf = render_scene_with(&[&c], Some(&world), W, H, SCALE as f32, H as i32 - 40, 100, 30);
        let mut rgb = vec![0u8; (W * H * 3) as usize];
        for i in 0..(W * H) as usize {
            let alpha = buf[i * 4 + 3] as u32;
            for k in 0..3 {
                rgb[i * 3 + k] = (buf[i * 4 + 2 - k] as u32 + BACK[k] * (255 - alpha) / 255).min(255) as u8;
            }
        }
        out.write_all(&rgb).unwrap();
        eprintln!("{n} {} {} {:.1}", c.clip_name(), c.frame_index(), c.x);
    }
}
