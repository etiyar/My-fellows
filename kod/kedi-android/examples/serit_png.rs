//! Telefon şeridini PNG olarak yazar: cargo run -p kedi-android --example serit_png -- CIKTI.png [saniye] [olcek] [festive] [bal ejderya]
use kedi_android::Engine;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let out = a.get(1).cloned().unwrap_or_else(|| "serit.png".into());
    let secs: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let scale: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(3);
    let dir = std::env::temp_dir().join("kedi_serit_deneme");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for key in a.iter().skip(4).filter(|k| *k != "festive") {
        let file = dir.join(format!("{key}.karakter"));
        kedi_core::karakter::export(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler"), key, &file).unwrap();
        kedi_android::import_character(&dir, &file).unwrap();
    }
    let mut e = Engine::new(&dir, 480 * scale as i32, 3200, scale, 120, "yatak,mama,su", 35).unwrap();
    e.set_festive(a.iter().any(|x| x == "festive"), false);
    let (w, h) = e.strip_size();
    let mut buf = vec![0u8; (w * h * 4) as usize];
    for _ in 0..secs * 12 {
        e.step(83);
        e.render(&mut buf);
    }
    e.render(&mut buf);
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for p in buf.chunks(4) {
        let inv = 255 - p[3] as u32;
        for (c, bg) in [(0usize, 0xf3u32), (1, 0xe9), (2, 0xd8)] {
            rgb.push((p[c] as u32 + bg * inv / 255) as u8);
        }
    }
    image::RgbImage::from_raw(w as u32, h as u32, rgb).unwrap().save(out).unwrap();
    eprintln!("{} {}x{}", e.durum(), w, h);
}
