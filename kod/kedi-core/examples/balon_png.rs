//! Bildirim balonunu PNG olarak yazar: cargo run -p kedi-core --example balon_png -- CIKTI.png
fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "balon.png".into());
    let b = kedi_core::balon::ciz(&["Yeni sürüm var: v0.3.1", "İndirmek için tıkla"], 3);
    let mut rgb = vec![120u8; (b.w * b.h * 3) as usize];
    for i in 0..(b.w * b.h) as usize {
        let a = b.bgra[i * 4 + 3] as u32;
        for c in 0..3 {
            rgb[i * 3 + c] = ((b.bgra[i * 4 + 2 - c] as u32) + rgb[i * 3 + c] as u32 * (255 - a) / 255) as u8;
        }
    }
    image::save_buffer(out, &rgb, b.w as u32, b.h as u32, image::ColorType::Rgb8).unwrap();
}
