//! Kelebekleri ve izleyen kediyi ham RGB karelere yazar (20 kare/sn):
//! cargo run --release -p kedi-core --example kelebek_video | ffmpeg -f rawvideo -pix_fmt rgb24 -s 960x420 -r 20 -i - CIKTI.mp4
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::{ObjEvent, World};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 960;
const H: u32 = 420;

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut s = Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        o.enabled = o.id == "kelebek";
    }
    s.butterflies = 3;
    let mut w = World::new();
    w.sync(&s, true, 20.0, 300.0);
    let cats: Vec<Cat> = ["hanim", "refik"]
        .iter()
        .enumerate()
        .map(|(i, ad)| {
            let (pack, _) = Pack::load(&root.join(ad).join("paketler/temel"));
            Cat::new(ad, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(3 + i as u64), 90.0 + 140.0 * i as f32)
        })
        .collect();
    let mut cats = cats;
    let mut out = std::io::stdout().lock();
    for n in 0..600 {
        if n % 200 == 2 {
            for c in cats.iter_mut() {
                c.request_action("butterfly");
            }
        }
        w.update(50, 20.0, 300.0);
        for c in cats.iter_mut() {
            c.feed_objects(&w.infos());
        }
        update_all(&mut cats, 50, 20.0, 300.0);
        for c in cats.iter_mut() {
            for e in c.take_object_events() {
                if let ObjEvent::Startle(id, x) = e {
                    w.startle(&id, x as f32);
                }
            }
        }
        let refs: Vec<&Cat> = cats.iter().collect();
        let buf = render_scene_with(&refs, Some(&w), W, H, 3.0, H as i32 - 15, 100, 30);
        let mut rgb = Vec::with_capacity((W * H * 3) as usize);
        for p in buf.chunks_exact(4) {
            let bg = [44u32, 48, 60];
            for k in 0..3 {
                rgb.push((p[2 - k] as u32 + bg[k] * (255 - p[3] as u32) / 255).min(255) as u8);
            }
        }
        out.write_all(&rgb).unwrap();
    }
}
