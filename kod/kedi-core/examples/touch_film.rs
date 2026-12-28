//! Films what a touch does: raw RGB frames (30 per second) on stdout.
//! cargo run --release -p kedi-core --example touch_film -- | ffmpeg -f rawvideo -pix_fmt rgb24 -s 1280x360 -r 30 -i - out.mp4
//! One after the other: walking (Refik), asleep with one tap and then two (Hanım), sitting (Ejderya), tapped too often (Bal).
//! A ring shows the press.
use kedi_core::behavior::Cat;
use kedi_core::etkilesim::{apply, Taps};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 1280;
const H: u32 = 360;
const SCALE: u32 = 3;
const FLOOR: i32 = H as i32 - 30;
const BACK: [u32; 3] = [196, 208, 222];

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut out = std::io::stdout().lock();
    // Pet, what it does, the clip to wait for, presses (ms), length (ms).
    let shows: [(&str, &str, &str, &[i64], i64); 4] = [
        ("refik", "walk", "walk_", &[900], 5500),
        ("hanim", "sleep", "sleep_", &[800, 4200, 4450], 8000),
        ("ejderya", "", "sit_", &[700], 3500),
        ("bal", "", "sit_", &[500, 1000, 1500, 2000, 2400, 3300], 6000),
    ];
    for (pet, action, clip, presses, length) in shows {
        let (pack, _) = Pack::load(&root.join(pet).join("paketler/temel"));
        let hi = (W / SCALE) as f32;
        let mut c = Cat::new(pet, Arc::new(pack), Params::from_temperament(&Temperament::dengeli()), Rng::new(5), if action == "walk" { 90.0 } else { hi / 2.0 });
        c.set_size_ratio(if pet == "bal" { 0.55 } else { 1.0 });
        if !action.is_empty() {
            c.request_action(action);
        }
        while !c.clip_name().starts_with(clip) {
            c.update(11, 60.0, hi - 60.0);
        }
        let mut taps = Taps::default();
        let mut ms = 0;
        for _ in 0..length * 30 / 1000 {
            for _ in 0..3 {
                c.update(11, 60.0, hi - 60.0);
                ms += 11;
                if presses.iter().any(|p| (*p..*p + 11).contains(&ms)) {
                    c.nudge();
                }
                // The button is up again 80 ms later.
                if presses.iter().any(|p| (*p + 80..*p + 91).contains(&ms)) {
                    let g = taps.tap(ms);
                    apply(&mut c, g);
                }
            }
            let buf = render_scene_with(&[&c], None, W, H, SCALE as f32, FLOOR, 100, 30);
            let mut rgb = vec![0u8; (W * H * 3) as usize];
            for (i, p) in buf.chunks_exact(4).enumerate() {
                for k in 0..3 {
                    rgb[i * 3 + k] = (p[2 - k] as u32 + BACK[k] * (255 - p[3] as u32) / 255).min(255) as u8;
                }
            }
            if presses.iter().any(|p| (*p..*p + 160).contains(&ms)) {
                let (cx, cy) = (c.x * SCALE as f32, FLOOR as f32 - 45.0 * c.size_ratio() * SCALE as f32);
                for y in 0..H as i32 {
                    for x in 0..W as i32 {
                        let d = (x as f32 - cx).hypot(y as f32 - cy);
                        if (13.0..17.0).contains(&d) {
                            let o = ((y * W as i32 + x) * 3) as usize;
                            rgb[o..o + 3].copy_from_slice(&[220, 50, 60]);
                        }
                    }
                }
            }
            out.write_all(&rgb).unwrap();
        }
    }
}
