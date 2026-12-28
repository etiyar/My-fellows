//! Objeleri ve kedileri tek karede PNG olarak çizer: cargo run -p kedi-core --example obje_png -- CIKTI.png
use kedi_core::behavior::Cat;
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "obje.png".into());
    let mut s = Settings::default();
    s.ensure_objects();
    for (id, x) in [("yatak", 0.10), ("kutu", 0.28), ("mama", 0.62), ("su", 0.68), ("direk", 0.80), ("gunes", 0.46), ("kelebek", 0.9)] {
        let o = s.object_mut(id).unwrap();
        o.enabled = true;
        o.x = x;
    }
    let mut w = World::new();
    w.sync(&s, true, 56.0, 600.0);
    w.update(2000, 56.0, 600.0);
    w.edit = std::env::args().nth(2).is_some();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut cats = Vec::new();
    for (k, x) in [("hanim", 0.28f32), ("refik", 0.10)] {
        let (pack, _) = Pack::load(&root.join(k).join("paketler/temel"));
        let params = Params::from_temperament(&Temperament::dengeli());
        cats.push(Cat::new(k, Arc::new(pack), params, Rng::new(1), 56.0 + x * 544.0));
    }
    let refs: Vec<&Cat> = cats.iter().collect();
    let (wpx, hpx, scale) = (1800u32, 420u32, 3u32);
    let buf = render_scene(&refs, Some(&w), wpx, hpx, scale as f32, hpx as i32 - 20, 100);
    let mut rgb = vec![200u8; (wpx * hpx * 3) as usize];
    for i in 0..(wpx * hpx) as usize {
        let a = buf[i * 4 + 3] as u32;
        for c in 0..3 {
            let v = buf[i * 4 + 2 - c] as u32;
            rgb[i * 3 + c] = (v + rgb[i * 3 + c] as u32 * (255 - a) / 255).min(255) as u8;
        }
    }
    image::save_buffer(&out, &rgb, wpx, hpx, image::ColorType::Rgb8).unwrap();
}
