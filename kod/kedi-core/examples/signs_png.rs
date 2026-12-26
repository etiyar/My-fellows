//! Every mood sign in four moments, one row each: cargo run -p kedi-core --example signs_png -- OUT.png
use kedi_core::fx::{draw, Fx, Kind};
use kedi_core::rng::Rng;

fn main() {
    let kinds = [Kind::Exclaim, Kind::Alarm, Kind::Question, Kind::Idea, Kind::Dots, Kind::Note, Kind::Heart, Kind::Proud, Kind::Anger, Kind::Grumble, Kind::Sweat, Kind::Dizzy, Kind::Sleep, Kind::Dream(0), Kind::Dream(1), Kind::Dream(2), Kind::Dream(3), Kind::Dream(4)];
    let (cw, ch, s) = (120u32, 110u32, 3.0);
    let (w, h) = (cw * kinds.len() as u32, ch * 4);
    let mut out = vec![0u8; (w * h * 4) as usize];
    for p in out.chunks_mut(4) {
        p.copy_from_slice(&[222, 208, 196, 255]);
    }
    for (i, k) in kinds.iter().enumerate() {
        for (j, t) in [70u64, 420, 700, 980].iter().enumerate() {
            let mut fx = Fx::default();
            fx.add(*k, (cw * i as u32 + cw / 2 - 10) as f32, 10.0, (0.0, 0.0), 0, &mut Rng::new(i as u64 + 1));
            draw(&mut out, w, h, &fx, *t, 1.0, s, (ch * (j as u32 + 1)) as i32);
        }
    }
    let rgb: Vec<u8> = out.chunks(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    image::save_buffer(std::env::args().nth(1).expect("OUT.png"), &rgb, w, h, image::ColorType::Rgb8).unwrap();
}
