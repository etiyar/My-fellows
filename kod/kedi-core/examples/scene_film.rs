//! Films a drawn scene from the engine: raw RGB frames (30 per second) on stdout, one line per frame on stderr.
//! cargo run --release -p kedi-core --example scene_film -- PET SCENE|:ACTION START_X SECONDS [OTHER_PET X | ball X | butterfly 1]... | ffmpeg ...
use kedi_core::ball::Ball;
use kedi_core::behavior::{update_all, Cat};
use kedi_core::objeler::{ball_image, ball_radius, BallLook, ObjEvent, World};
use kedi_core::pack::Pack;
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::{Frequency, Settings};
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
    who.extend(a[4..].chunks(2).filter(|c| c[0] != "ball" && c[0] != "butterfly").map(|c| (c[0].clone(), c[1].clone())));
    let thing = |name: &str| a[4..].chunks(2).find(|c| c[0] == name).map(|c| c[1].parse::<f32>().unwrap());
    let mut ball = thing("ball").map(|x| {
        let mut b = Ball::new(x);
        b.set_radius(ball_radius(1.0).unwrap());
        b
    });
    let mut world = thing("butterfly").map(|_| {
        let mut s = Settings::default();
        s.ensure_objects();
        for o in s.objects.iter_mut() {
            o.enabled = o.id == "kelebek";
        }
        let mut w = World::new();
        w.sync(&s, true, 0.0, hi);
        w
    });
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
        c.set_ball_play(Frequency::Normal);
        if let Some(b) = &ball {
            c.feed_ball(Some(b.info()), true);
        }
        if let Some(w) = &world {
            c.feed_objects(&w.infos());
        }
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
            if let Some(b) = ball.as_mut() {
                b.update(11, 20.0, hi - 20.0);
                cats.iter_mut().for_each(|c| c.feed_ball(Some(b.info()), true));
            }
            if let Some(w) = world.as_mut() {
                w.update(11, 0.0, hi);
                cats.iter_mut().for_each(|c| c.feed_objects(&w.infos()));
            }
            update_all(&mut cats, 11, 0.0, hi);
            for c in cats.iter_mut() {
                for e in c.take_object_events() {
                    match (world.as_mut(), e) {
                        (Some(w), ObjEvent::Startle(id, x)) => w.startle(&id, x as f32),
                        (Some(w), ObjEvent::Rise(id, x)) => w.rise(&id, x as f32),
                        (Some(w), ObjEvent::Ignite(id)) => w.ignite(&id),
                        (Some(w), ObjEvent::Douse(x)) => w.douse(x as f32),
                        _ => {}
                    }
                }
                if let (Some(b), Some(v)) = (ball.as_mut(), c.take_kick()) {
                    b.kick(v, v.abs());
                }
            }
            if let Some(b) = ball.as_mut() {
                b.follow(cats.iter().find_map(|c| c.ball_hold()), 11);
            }
        }
        // Asks again until the butterfly comes near enough.
        if world.is_some() && n % 300 == 299 {
            cats[0].request_action("butterfly");
        }
        let mut buf = render_scene_with(&cats.iter().collect::<Vec<_>>(), world.as_ref(), W, H, SCALE as f32, H as i32 - 40, 100, 30);
        if let Some((b, g)) = ball.as_ref().and_then(|b| Some((b, ball_image(SCALE as f32, 1.0, BallLook::of(b))?))) {
            let left = (b.x() * SCALE as f32) as i32 - g.w / 2;
            let top = H as i32 - 40 - (b.h() * SCALE as f32) as i32 - g.h;
            for (i, p) in g.bgra.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 0) {
                let (x, y) = (left + i as i32 % g.w, top + i as i32 / g.w);
                if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
                    let o = (y as usize * W as usize + x as usize) * 4;
                    buf[o..o + 4].copy_from_slice(p);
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
        eprintln!("{n} {} {} {:.1}", cats[0].clip_name(), cats[0].frame_index(), cats[0].x);
    }
}
