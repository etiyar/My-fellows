//! Prints what every pet does: trace SECONDS WIDTH SCENE|:ACTION PET X [PET X]...
use kedi_core::behavior::{update_all, Cat};
use kedi_core::{pack::Pack, rng::Rng, temperament::{Params, Temperament}};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut c: Vec<Cat> = a[3..].chunks(2).enumerate().map(|(i, p)| {
        let mut c = Cat::new(&p[0], std::sync::Arc::new(Pack::load(&root.join(&p[0]).join("paketler/temel")).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(1 + i as u64), p[1].parse().unwrap());
        c.set_max_alt(250.0);
        c
    }).collect();
    match a[2].strip_prefix(':') { Some(x) => c[0].request_action(x), None => c[0].request_scene(&a[2]) }
    let mut last = String::new();
    for t in 0..a[0].parse::<u32>().unwrap() * 50 {
        update_all(&mut c, 20, 0.0, a[1].parse().unwrap());
        let now: Vec<String> = c.iter().map(|c| format!("{}{}", c.clip_name(), if c.is_hidden() { "(hidden)" } else { "" })).collect();
        if now.join(" ") != last {
            println!("{:6.2} {}", t as f32 / 50.0, c.iter().zip(&now).map(|(c, n)| format!("{n}@{:.0}", c.x)).collect::<Vec<_>>().join("  "));
            last = now.join(" ");
        }
    }
}
