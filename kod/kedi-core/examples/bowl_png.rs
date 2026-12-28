//! Every pet eats and drinks, from both sides: cargo run -p kedi-core --example bowl_png -- OUT.png [ZOOM] [BOWL_PERCENT]
use kedi_core::behavior::Cat;
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::pet::PetInfo;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let zoom: u32 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(2);
    let bowl: Option<u16> = args.get(2).and_then(|a| a.parse().ok());
    let (w, h) = (230 * zoom, 135 * zoom);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let pets = PetInfo::discover(&root);
    let mut sheet = image::RgbImage::from_pixel(w * 4, h * pets.len() as u32, image::Rgb([150, 150, 150]));
    for (row, p) in pets.iter().enumerate() {
        let pack = Arc::new(Pack::load(&root.join(&p.key).join("paketler/temel")).0);
        for (col, (clip, id, from)) in [("eat", "mama", 0.0), ("eat", "mama", 600.0), ("drink", "su", 0.0), ("drink", "su", 600.0)].into_iter().enumerate() {
            let mut s = Settings::default();
            s.ensure_objects();
            for o in s.objects.iter_mut() {
                (o.enabled, o.x, o.size_pct) = (o.id == id, 0.5, bowl);
            }
            let mut world = World::new();
            world.sync(&s, true, 0.0, 600.0);
            let mut c = Cat::new(&p.key, pack.clone(), Params::from_temperament(&Temperament::dengeli()), Rng::new(3), from);
            c.set_size_ratio(p.proportion());
            c.request_action(clip);
            let lowest = |c: &Cat| c.clip_name().starts_with(clip) && c.frame_index() == 1;
            while !lowest(&c) {
                c.feed_objects(&world.infos());
                c.update(20, 0.0, 600.0);
            }
            // The camera stays on the bowl.
            c.shift_x(-300.0 + 115.0);
            world.objs[0].x = 115.0;
            let buf = render_scene_with(&[&c], Some(&world), w, h, zoom as f32, h as i32 - 8, 100, 30);
            for (i, p) in buf.chunks(4).enumerate() {
                let to = sheet.get_pixel_mut(col as u32 * w + i as u32 % w, row as u32 * h + i as u32 / w);
                for k in 0..3 {
                    to[k] = (p[2 - k] as u32 + to[k] as u32 * (255 - p[3] as u32) / 255).min(255) as u8;
                }
            }
        }
    }
    sheet.save(&args[0]).unwrap();
}
