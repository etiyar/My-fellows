//! Films throws of the flying disc: raw RGB frames (30 per second) on stdout, what happens on stderr.
//! cargo run --release -p kedi-core --example frisbee_film -- SECONDS PET X [PET X]... / T X VX [T X VX]...
//! At T the hand takes the disc at X, holds it for 1.2 s and throws it with VX px/s.
use kedi_core::ball::Ball;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::{ball_image, BallLook};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Frequency;
use kedi_core::temperament::{Params, Temperament};
use std::io::Write;
use std::sync::Arc;

const W: u32 = 1600;
const H: u32 = 560;
const SCALE: u32 = 2;
const BACK: [u32; 3] = [196, 208, 222];

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let cut = a.iter().position(|x| x == "/").unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut cats: Vec<Cat> = a[1..cut]
        .chunks(2)
        .enumerate()
        .map(|(i, c)| Cat::new(&c[0], Arc::new(Pack::load(&root.join(&c[0]).join("paketler/temel")).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(5 + i as u64), c[1].parse().unwrap()))
        .collect();
    let throws: Vec<[f32; 3]> = a[cut + 1..].chunks(3).map(|t| [t[0].parse().unwrap(), t[1].parse().unwrap(), t[2].parse().unwrap()]).collect();
    let (hi, ground) = ((W / SCALE) as f32, H as i32 - 20);
    let mut b = Ball::disc(60.0);
    cats.iter_mut().for_each(|c| c.set_ball_play(Frequency::Often));
    let mut out = std::io::stdout().lock();
    let (mut t, mut last) = (0.0f32, String::new());
    for _ in 0..a[0].parse::<u32>().unwrap() * 30 {
        for _ in 0..3 {
            t += 0.011;
            for [at, x, vx] in &throws {
                if t >= *at && t < at + 1.2 {
                    // The last 90 ms are the swing.
                    let swing = (t - at - 1.11).max(0.0);
                    b.hold(x + vx * swing, 170.0 + 40.0 * swing, 11);
                } else if t >= at + 1.2 && t < at + 1.22 && b.is_held() {
                    b.release();
                }
            }
            b.update(11, 20.0, hi - 20.0);
            let near = (0..cats.len()).min_by(|i, j| (cats[*i].x - b.x()).abs().total_cmp(&(cats[*j].x - b.x()).abs()));
            for (i, c) in cats.iter_mut().enumerate() {
                c.feed_ball(Some(b.info()), Some(i) == near);
            }
            update_all(&mut cats, 11, 56.0, hi - 56.0);
            for c in cats.iter_mut() {
                if let Some(v) = c.take_kick() {
                    b.kick(v, v.abs());
                }
            }
            b.follow(cats.iter().find_map(|c| c.ball_hold()), 11);
        }
        let now = format!("{} {}", cats[0].clip_name(), if cats[0].ball_hold().is_some() { "+" } else { "" });
        if now != last {
            eprintln!("{t:6.2} {now:18} pet {:.0} disc {:.0} up {:.0}", cats[0].x, b.x(), b.h());
            last = now;
        }
        let mut buf = render_scene_with(&cats.iter().collect::<Vec<_>>(), None, W, H, SCALE as f32, ground, 100, 30);
        let img = ball_image(SCALE as f32, 1.0, BallLook::of(&b)).unwrap();
        let (x0, y0) = ((b.x() * SCALE as f32) as i32 - img.w / 2, ground - (b.h() * SCALE as f32) as i32 - img.h);
        for y in 0..img.h {
            for x in 0..img.w {
                let (px, py) = (x0 + x, y0 + y);
                let s = ((y * img.w + x) * 4) as usize;
                if img.bgra[s + 3] > 0 && px >= 0 && py >= 0 && px < W as i32 && py < H as i32 {
                    buf[((py as u32 * W + px as u32) * 4) as usize..][..4].copy_from_slice(&img.bgra[s..s + 4]);
                }
            }
        }
        let mut rgb = vec![0u8; (W * H * 3) as usize];
        for i in 0..(W * H) as usize {
            let alpha = buf[i * 4 + 3] as u32;
            for k in 0..3 {
                rgb[i * 3 + k] = (buf[i * 4 + 2 - k] as u32 + BACK[k] * (255 - alpha) / 255).min(255) as u8;
            }
        }
        out.write_all(&rgb).unwrap();
    }
}
