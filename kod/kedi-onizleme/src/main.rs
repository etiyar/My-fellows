//! Başsız önizleme: kediler klasöründeki tüm hayvanları simüle eder, kareleri PNG olarak yazar.
//! Kullanım: kedi-onizleme <kediler_klasoru> <cikis_klasoru> [saniye] [olcek]
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::pet::{seed_for, start_fraction, PetInfo};
use kedi_core::rng::Rng;
use kedi_core::scene::render;
use kedi_core::temperament::{Params, Temperament};
use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("kullanım: kedi-onizleme <kediler> <cikis> [saniye] [olcek]");
        std::process::exit(2);
    }
    let root = PathBuf::from(&args[1]);
    let out = PathBuf::from(&args[2]);
    let secs: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(60);
    let scale: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2);
    std::fs::create_dir_all(&out).unwrap();

    let pets = PetInfo::discover(&root);
    if pets.is_empty() {
        eprintln!("{} içinde hayvan paketi yok", root.display());
        std::process::exit(1);
    }
    let mut cats = Vec::new();
    for (i, pet) in pets.iter().enumerate() {
        let temp = pet.profile.preset().unwrap_or_else(Temperament::dengeli);
        let (pack, warns) = Pack::load(&root.join(&pet.key).join("paketler").join("temel"));
        for w in warns {
            eprintln!("[{}] {w}", pet.key);
        }
        cats.push(Cat::new(
            &pet.key,
            Arc::new(pack),
            Params::from_temperament(&temp),
            Rng::new(seed_for(i)),
            480.0 * start_fraction(i),
        ));
    }
    let (w_game, h_game) = (480u32, 120u32);
    let (w, h) = (w_game * scale, h_game * scale);
    let ground = ((h_game - 6) * scale) as i32;
    let step = 50u32;
    let frames = secs * 1000 / step;
    for f in 0..frames {
        kedi_core::behavior::update_all(&mut cats, step, 60.0, w_game as f32 - 60.0);
        let refs: Vec<&Cat> = cats.iter().collect();
        let mut buf = render(&refs, w, h, scale as f32, ground);
        // açık gri zemin üstüne bindir, BGRA -> RGB
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for p in buf.chunks_mut(4) {
            let inv = 255 - p[3] as u32;
            rgb.push((p[2] as u32 + 238 * inv / 255) as u8);
            rgb.push((p[1] as u32 + 238 * inv / 255) as u8);
            rgb.push((p[0] as u32 + 238 * inv / 255) as u8);
        }
        if f % 2 == 0 {
            image::RgbImage::from_raw(w, h, rgb)
                .unwrap()
                .save(out.join(format!("kare_{:05}.png", f / 2)))
                .unwrap();
        }
        if f % 40 == 0 {
            let names: Vec<String> = cats
                .iter()
                .map(|c| format!("{}:{}@{:.0}", c.name, c.clip_name(), c.x))
                .collect();
            eprintln!("t={:>3}s {}", f * step / 1000, names.join("  "));
        }
    }
}
