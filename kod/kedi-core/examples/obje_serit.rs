//! Yatağa ve kutuya girişi film şeridi olarak PNG yazar: cargo run -p kedi-core --example obje_serit -- CIKTI.png
use kedi_core::behavior::Cat;
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

const EN: u32 = 420;
const BOY: u32 = 420;
const SUTUN: u32 = 8;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "serit.png".into());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut rgb = vec![200u8; (EN * SUTUN * BOY * 4 * 3) as usize];
    for (satir, (ad, id, eylem)) in
        [("hanim", "yatak", "bed"), ("refik", "yatak", "bed"), ("hanim", "kutu", "box"), ("refik", "kutu", "box")].into_iter().enumerate()
    {
        let mut s = Settings::default();
        s.ensure_objects();
        for o in s.objects.iter_mut() {
            o.enabled = o.id == id;
            o.x = 0.5;
        }
        let mut w = World::new();
        w.sync(&s, true, 0.0, 140.0);
        let (pack, _) = Pack::load(&root.join(ad).join("paketler/temel"));
        let mut c = Cat::new(ad, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(3), 30.0);
        c.request_action(eylem);
        let mut ms = 0;
        while !matches!(c.clip_name(), "stand_right") || c.x < 68.0 {
            c.feed_objects(&w.infos());
            c.update(10, 0.0, 140.0);
            ms += 10;
            assert!(ms < 60_000, "objeye gitmedi");
        }
        for sutun in 0..SUTUN {
            let adim = if sutun < 6 { 9 } else { 80 };
            if sutun == 0 {
                while !(c.lift() > 0.0) {
                    c.feed_objects(&w.infos());
                    c.update(10, 0.0, 140.0);
                }
            }
            let buf = render_scene_with(&[&c], Some(&w), EN, BOY, 3.0, BOY as i32 - 15, 100, 30);
            for i in 0..(EN * BOY) as usize {
                let (x, y) = (i as u32 % EN + sutun * EN, i as u32 / EN + satir as u32 * BOY);
                let a = buf[i * 4 + 3] as u32;
                for k in 0..3 {
                    let p = ((y * EN * SUTUN + x) * 3 + k) as usize;
                    rgb[p] = (buf[i * 4 + 2 - k as usize] as u32 + 200 * (255 - a) / 255).min(255) as u8;
                }
            }
            for _ in 0..adim {
                c.feed_objects(&w.infos());
                c.update(10, 0.0, 140.0);
            }
        }
    }
    image::save_buffer(&out, &rgb, EN * SUTUN, BOY * 4, image::ColorType::Rgb8).unwrap();
}
