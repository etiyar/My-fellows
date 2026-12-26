//! Draws the tray menu: cargo run -p kedi-core --example menu_png -- OUT.png [SCALE]
use kedi_core::menu::{draw, Row};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let pets = kedi_core::pet::PetInfo::discover(&root);
    let face = |key: &str| kedi_core::pet::portrait(&kedi_core::pack::Pack::load(&root.join(key).join("paketler/temel")).0);
    let item = |s: &str| Row::Item(s.into());
    let modes = ["Otomatik", "Normal", "İş odağı", "Uyku", "Sessiz"];
    let rows = [
        Row::Pets(pets.iter().map(|p| (face(&p.key), p.name.clone(), p.key != "bal")).collect()),
        Row::Pick("Mod", modes.iter().enumerate().map(|(i, m)| (m.to_string(), i == 0)).collect()),
        Row::Line,
        item("Ayarlar..."),
        item("Sahne oynat..."),
        Row::Switch("Objeleri düzenle".into(), true),
        Row::Line,
        item("Duraklat"),
        item("Gizle"),
        Row::Line,
        item("Güncellemeleri denetle"),
        item("Çıkış"),
    ];
    let (px, w, h) = draw(&rows, Some((3, 0)), a.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.5));
    let rgb: Vec<u8> = px.chunks(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    image::save_buffer(&a[0], &rgb, w as u32, h as u32, image::ColorType::Rgb8).unwrap();
}
