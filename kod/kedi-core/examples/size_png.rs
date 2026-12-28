//! All pets and all objects of one desk in a strip, at the sizes that the settings give them:
//! cargo run -p kedi-core --example size_png -- OUT.png [GENERAL_PERCENT] [SCREEN] [WIDTH] [HEIGHT]
use kedi_core::behavior::Cat;
use kedi_core::objeler::{ball_image, BallLook, World};
use kedi_core::pack::Pack;
use kedi_core::pet::PetInfo;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
    let (w, h) = (num(3, 1920.0) as u32, num(4, 400.0) as u32);
    let mut s = Settings { size_pct: num(1, 100.0) as u16, screen: num(2, 1.0), ..Settings::default() };
    s.ensure_objects();
    s.objects.iter_mut().for_each(|o| o.enabled = true);
    for (o, x) in s.objects.iter_mut().zip([0.04, 0.16, 0.27, 0.32, 0.38, 0.5, 0.56]) {
        o.x = x;
    }
    let (sc, floor) = (s.world_scale(), h as i32 - 20);
    let wide = w as f32 / sc;
    let mut world = World::new();
    world.sync(&s, true, 56.0, wide - 56.0);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut cats = Vec::new();
    for (i, p) in PetInfo::discover(&root).iter().enumerate() {
        let pack = Arc::new(Pack::load(&root.join(&p.key).join("paketler/temel")).0);
        for (k, clip) in ["sit_breath", "walk_right"].iter().enumerate() {
            let x = (0.62 + 0.1 * i as f32 + 0.05 * k as f32) * wide;
            let mut c = Cat::new(&format!("{}{k}", p.key), pack.clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(3), x);
            c.proportion = p.proportion();
            c.set_size_ratio(c.proportion);
            if clip.starts_with("walk") {
                c.request_action("walk");
                while !c.clip_name().starts_with("walk") {
                    c.update(40, x, x + 60.0);
                }
                c.x = x;
            }
            cats.push(c);
        }
    }
    let mut buf = render_scene_with(&cats.iter().collect::<Vec<_>>(), Some(&world), w, h, sc, floor, 100, 30);
    let ball = ball_image(sc, 1.0, BallLook::DURGUN).unwrap();
    let left = (0.6 * w as f32) as i32 - ball.w / 2;
    for y in 0..ball.h {
        for x in 0..ball.w {
            let (from, to) = (((y * ball.w + x) * 4) as usize, (((floor - ball.h + y) * w as i32 + left + x) * 4) as usize);
            let a = ball.bgra[from + 3] as u32;
            (0..4).for_each(|i| buf[to + i] = (ball.bgra[from + i] as u32 + buf[to + i] as u32 * (255 - a) / 255) as u8);
        }
    }
    let rgb: Vec<u8> = buf.chunks(4).flat_map(|p| [2, 1, 0].map(|i| (p[i] as u32 + 150 * (255 - p[3] as u32) / 255).min(255) as u8)).collect();
    image::save_buffer(&args[0], &rgb, w, h, image::ColorType::Rgb8).unwrap();
}
