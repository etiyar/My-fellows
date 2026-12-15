//! Konuşma balonu bildirimi: piksel yazı tipiyle çizilen küçük bir kutu (ör. "Yeni sürüm var").
//! Çizim burada (testlenebilir), pencereyi ve tıklamayı kabuk yönetir.
use crate::font;

/// Çizilmiş balon: BGRA, önceden çarpılmış alfa.
pub struct Balon {
    pub bgra: Vec<u8>,
    pub w: i32,
    pub h: i32,
    /// Kapatma düğmesinin dikdörtgeni: (x, y, genişlik, yükseklik), balon pikselinde.
    pub kapat: (i32, i32, i32, i32),
}

const KREM: (u8, u8, u8) = (0xf6, 0xf2, 0xe7);
const KONTUR: (u8, u8, u8) = (0x1b, 0x1b, 0x25);
const YAZI: (u8, u8, u8) = (0x45, 0x22, 0x3a);
const VURGU: (u8, u8, u8) = (0xe7, 0xa5, 0x9e);
const GOLGE: (u8, u8, u8) = (0x2d, 0x1f, 0x2a);

/// `satirlar`: yazı satırları (ilki vurgulu çizgiyle ayrılır). `olcek`: piksel büyütme (2 ya da 3).
pub fn ciz(satirlar: &[&str], olcek: i32) -> Balon {
    let olcek = olcek.max(1);
    let genis = satirlar.iter().map(|s| font::text_width(s)).max().unwrap_or(0).max(20);
    // Mantıksal piksel cinsinden: kenar boşluğu 6, kapat düğmesi için sağda 10 piksel pay.
    let lw = genis + 6 + 6 + 10;
    let lh = 6 + satirlar.len() as i32 * (font::TEXT_H + 3) + 6;
    let (w, h) = (lw * olcek, lh * olcek);
    let mut px = vec![(0u8, 0u8, 0u8, 0u8); (lw * lh) as usize];
    let mut put = |x: i32, y: i32, c: (u8, u8, u8)| {
        if x >= 0 && y >= 0 && x < lw && y < lh {
            px[(y * lw + x) as usize] = (c.0, c.1, c.2, 255);
        }
    };
    // Gövde: köşeleri kesik dikdörtgen (kontur + krem iç + alt gölge çizgisi).
    for y in 0..lh - 1 {
        for x in 0..lw {
            let kose = (x < 2 && y < 2 - x) || (x >= lw - 2 && y < x - (lw - 2) + 0 && false);
            let _ = kose;
            let kenar = x == 0 || y == 0 || x == lw - 1 || y == lh - 2;
            let kesik = (x == 0 || x == lw - 1) && (y == 0 || y == lh - 2);
            if kesik {
                continue;
            }
            put(x, y, if kenar { KONTUR } else { KREM });
        }
    }
    for x in 1..lw - 1 {
        put(x, lh - 1, GOLGE);
    }
    // İlk satırın altına vurgu çizgisi ve yazılar.
    let mut y = 6;
    for (i, s) in satirlar.iter().enumerate() {
        font::draw_text(s, 6, y, |px_, py_| put(px_, py_, YAZI));
        y += font::TEXT_H + 3;
        if i == 0 && satirlar.len() > 1 {
            for x in 6..6 + genis {
                put(x, y - 2, VURGU);
            }
        }
    }
    // Kapatma düğmesi: sağ üstte küçük x.
    let kx = lw - 9;
    for k in 0..5 {
        put(kx + k, 4 + k, YAZI);
        put(kx + 4 - k, 4 + k, YAZI);
    }
    // Büyüt ve BGRA'ya çevir.
    let mut bgra = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (r, g, b, a) = px[((y / olcek) * lw + x / olcek) as usize];
            let o = ((y * w + x) * 4) as usize;
            bgra[o] = b;
            bgra[o + 1] = g;
            bgra[o + 2] = r;
            bgra[o + 3] = a;
        }
    }
    Balon { bgra, w, h, kapat: ((kx - 2) * olcek, 2 * olcek, 9 * olcek, 9 * olcek) }
}
