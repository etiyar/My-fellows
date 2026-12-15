use kedi_core::font::{draw_text, glyph, text_width, CELL_H, CELL_W};

#[test]
fn every_turkish_letter_has_a_glyph() {
    for ch in "ÇçĞğİıÖöŞşÜü".chars() {
        assert!(glyph(ch).iter().any(|&b| b != 0), "{ch}");
    }
    assert_ne!(glyph('ı'), glyph('i'));
    assert_ne!(glyph('İ'), glyph('I'));
    assert_ne!(glyph('ş'), glyph('s'));
}

#[test]
fn all_ui_labels_use_known_glyphs() {
    let q = glyph('?');
    for ch in "Boyut Alan Yerde Alçak Yarım ekran Tüm ekran Opaklık Zemin Kural Gizli Kaçış Pzt Sal Çar Per Cum Cmt Paz Başlangıç Bitiş > < Boyut Fare oyunları Kapalı Seyrek Normal Sık Karakter Sakin nazlı Enerjik deli Dengeli Tembel Hareketli Yürüyüş Koşma Gerinme Esneme Yuvarlanma Uyku Uykululuk Oyunculuk Yapışkanlık Sosyallik Çılgınlık Windows ile başlat Hanım Refik 2x3x4x 0123456789 Ayarlar".chars() {
        if ch == ' ' || ch == '?' {
            continue;
        }
        assert_ne!(glyph(ch), q, "{ch} yok");
    }
}

#[test]
fn text_width_and_drawing_stay_inside_the_cell_grid() {
    assert_eq!(text_width(""), 0);
    assert_eq!(text_width("ab"), 2 * CELL_W - 1);
    let (mut minx, mut maxx, mut miny, mut maxy) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    draw_text("Ağış Çöl İ", 10, 20, |x, y| {
        minx = minx.min(x);
        maxx = maxx.max(x);
        miny = miny.min(y);
        maxy = maxy.max(y);
    });
    assert!(minx >= 10 && maxx < 10 + 10 * CELL_W);
    assert!(miny >= 20 && maxy < 20 + CELL_H);
}

/// Yazı tipini görmek için: KEDI_FONT_PNG=/yol/font.png cargo test -p kedi-core --test font
#[test]
fn font_preview_png() {
    let Ok(path) = std::env::var("KEDI_FONT_PNG") else {
        return;
    };
    let lines = [
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "abcdefghijklmnopqrstuvwxyz",
        "0123456789 .,:;!?-+/()%'",
        "ÇçĞğİıÖöŞşÜü Çılgınlık Yapışkanlık",
        "Fare oyunları Yürüyüş Uykululuk Hareketli",
    ];
    let (w, h) = (230usize, lines.len() * 14 + 4);
    let mut img = vec![250u8; w * h * 3];
    for (i, l) in lines.iter().enumerate() {
        draw_text(l, 4, 2 + i as i32 * 14, |x, y| {
            let o = (y as usize * w + x as usize) * 3;
            if o + 2 < img.len() && (x as usize) < w {
                img[o] = 40;
                img[o + 1] = 30;
                img[o + 2] = 30;
            }
        });
    }
    let sc = 4usize;
    let mut big = vec![0u8; w * sc * h * sc * 3];
    for y in 0..h * sc {
        for x in 0..w * sc {
            let s = ((y / sc) * w + x / sc) * 3;
            let d = (y * w * sc + x) * 3;
            big[d..d + 3].copy_from_slice(&img[s..s + 3]);
        }
    }
    image::save_buffer(path, &big, (w * sc) as u32, (h * sc) as u32, image::ColorType::Rgb8).unwrap();
}
