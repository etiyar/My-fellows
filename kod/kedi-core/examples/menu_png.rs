//! Draws the tray menu: cargo run -p kedi-core --example menu_png -- OUT.png [SCALE]
use kedi_core::menu::{draw, Row};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let item = |s: &str, on: bool| Row::Item(s.into(), on);
    let on = |v: &[(&str, bool)]| v.iter().map(|x| (x.0.to_string(), x.1)).collect::<Vec<_>>();
    let rows = [
        Row::Tags("Karakterler", on(&[("Hanım", true), ("Refik", true), ("Bal", false), ("Ejderya", true)])),
        Row::Tags("Mod", on(&[("Otomatik", true), ("Normal", false), ("İş odağı", false), ("Uyku", false), ("Sessiz", false)])),
        Row::Line,
        item("Ayarlar...", false),
        item("Sahne oynat...", false),
        item("Objeleri düzenle", true),
        Row::Line,
        item("Duraklat", false),
        item("Gizle", false),
        Row::Line,
        item("Güncellemeleri denetle", false),
        item("Çıkış", false),
    ];
    let (px, w, h) = draw(&rows, Some((3, 0)), a.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.5));
    let rgb: Vec<u8> = px.chunks(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    image::save_buffer(&a[0], &rgb, w as u32, h as u32, image::ColorType::Rgb8).unwrap();
}
