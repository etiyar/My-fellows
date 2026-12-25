//! Films a drawn scene from the engine: raw RGB frames (30 per second) on stdout, one line per frame on stderr.
//! cargo run --release -p kedi-core --example scene_film -- PET SCENE|:ACTION START_X SECONDS [OTHER_PET X]... | ffmpeg ...
use kedi_core::behavior::{update_all, Cat};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 1440;
const H: u32 = 800;
const SCALE: u32 = 2;
const BACK: [u32; 3] = [196, 208, 222];

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let secs: u32 = a[3].parse().unwrap();
    let hi = (W / SCALE) as f32;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut who = vec![(a[0].clone(), a[2].clone())];
    who.extend(a[4..].chunks(2).map(|c| (c[0].clone(), c[1].clone())));
    let mut cats: Vec<Cat> = who
        .iter()
        .enumerate()
        .map(|(i, (pet, x))| {
            let (pack, warnings) = Pack::load(&root.join(pet).join("paketler/temel"));
            assert!(warnings.is_empty(), "{warnings:?}");
            Cat::new(pet, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(3 + i as u64), x.parse().unwrap())
        })
        .collect();
    for (i, c) in cats.iter_mut().enumerate() {
        c.set_max_alt(230.0);
        if a[1] == "arrive" {
            c.arrive(i);
        }
    }
    match a[1].strip_prefix(':') {
        Some(action) => cats[0].request_action(action),
        None => cats[0].request_scene(&a[1]),
    }
    let mut out = std::io::stdout().lock();
    for n in 0..secs * 30 {
        for _ in 0..3 {
            update_all(&mut cats, 11, 0.0, hi);
        }
        let buf = render_scene_with(&cats.iter().collect::<Vec<_>>(), None, W, H, SCALE, H as i32 - 40, 100, 30);
        let mut rgb = vec![0u8; (W * H * 3) as usize];
        for i in 0..(W * H) as usize {
            let alpha = buf[i * 4 + 3] as u32;
            for k in 0..3 {
                rgb[i * 3 + k] = (buf[i * 4 + 2 - k] as u32 + BACK[k] * (255 - alpha) / 255).min(255) as u8;
            }
        }
        out.write_all(&rgb).unwrap();
        eprintln!("{n} {} {} {:.1}", cats[0].clip_name(), cats[0].frame_index(), cats[0].x);
    }
}
