//! Tepsi menüsü: koyu, düz bir liste (Steam'in tepsi menüsü gibi). Çizim burada (testlenebilir),
//! pencereyi ve tıklamayı kabuk yönetir.
use crate::font;

/// Menüdeki bir satır.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Satir {
    Ayirici,
    /// Tıklanabilir öğe: (yazı, işaretli).
    Oge(String, bool),
    /// Yan yana aç/kapa ya da seçim düğmeleri: (yazı, seçili). Sığmayan alt sıraya geçer.
    Secim(Vec<(String, bool)>),
}

const ZEMIN: (u8, u8, u8) = (0x1f, 0x1d, 0x1b);
const KENAR: (u8, u8, u8) = (0x4a, 0x44, 0x3e);
const UZERINDE: (u8, u8, u8) = (0x4a, 0x44, 0x3e);
const SECILI: (u8, u8, u8) = (0xf2, 0x8c, 0x28);
const SECILI_YAZI: (u8, u8, u8) = (0x1c, 0x14, 0x0c);
const YAZI: (u8, u8, u8) = (0xd0, 0xcc, 0xc6);
const PARLAK: (u8, u8, u8) = (0xff, 0xff, 0xff);
const SOLUK: (u8, u8, u8) = (0x80, 0x78, 0x70);

const BASLIK_H: i32 = 20;
const OGE_H: i32 = 17;
const AYIRICI_H: i32 = 7;
const SOL: i32 = 14;
const DUGME_H: i32 = 15;
const DUGME_ARA: i32 = 3;
const DUGME_SIRA: i32 = DUGME_H + DUGME_ARA;
const EN_AZ: i32 = 200;

fn en(satirlar: &[Satir]) -> i32 {
    satirlar
        .iter()
        .map(|s| match s {
            Satir::Ayirici => 0,
            Satir::Oge(y, _) => font::text_width(y) + SOL + 24,
            Satir::Secim(d) => d.iter().map(|d| font::text_width(&d.0) + 10 + 16).max().unwrap_or(0),
        })
        .fold(EN_AZ, i32::max)
}

/// Seçim düğmelerinin satır içindeki yerleri: (x, y, genişlik).
fn dugmeler(d: &[(String, bool)], en: i32) -> Vec<(i32, i32, i32)> {
    let (mut x, mut y) = (8, 1);
    d.iter()
        .map(|(yazi, _)| {
            let w = font::text_width(yazi) + 10;
            if x > 8 && x + w > en - 8 {
                (x, y) = (8, y + DUGME_SIRA);
            }
            let yer = (x, y, w);
            x += w + DUGME_ARA;
            yer
        })
        .collect()
}

fn boy(s: &Satir, en: i32) -> i32 {
    match s {
        Satir::Ayirici => AYIRICI_H,
        Satir::Oge(..) => OGE_H,
        Satir::Secim(d) => dugmeler(d, en).last().map_or(0, |d| d.1 + DUGME_SIRA),
    }
}

/// Menünün mantıksal boyutu (büyütülmeden).
pub fn boyut(satirlar: &[Satir]) -> (i32, i32) {
    let w = en(satirlar);
    (w, BASLIK_H + satirlar.iter().map(|s| boy(s, w)).sum::<i32>() + 4)
}

/// Mantıksal konumdaki tıklanabilir yer: (satır, düğme). Düz öğede düğme 0'dır.
pub fn vurus(satirlar: &[Satir], x: i32, y: i32) -> Option<(usize, usize)> {
    let w = en(satirlar);
    let mut ust = BASLIK_H + 2;
    for (i, s) in satirlar.iter().enumerate() {
        if y >= ust && y < ust + boy(s, w) {
            return match s {
                Satir::Ayirici => None,
                Satir::Oge(..) => Some((i, 0)),
                Satir::Secim(d) => dugmeler(d, w)
                    .iter()
                    .position(|&(bx, by, bw)| x >= bx && x < bx + bw && y >= ust + by && y < ust + by + DUGME_H)
                    .map(|j| (i, j)),
            };
        }
        ust += boy(s, w);
    }
    None
}

/// BGRA (tam opak) çizim; `olcek` piksel büyütme katıdır.
pub fn ciz(satirlar: &[Satir], uzerinde: Option<(usize, usize)>, olcek: i32) -> (Vec<u8>, i32, i32) {
    let olcek = olcek.max(1);
    let (lw, lh) = boyut(satirlar);
    let mut px = vec![ZEMIN; (lw * lh) as usize];
    let mut put = |x: i32, y: i32, c: (u8, u8, u8)| {
        if x >= 0 && y >= 0 && x < lw && y < lh {
            px[(y * lw + x) as usize] = c;
        }
    };
    for x in 0..lw {
        put(x, 0, KENAR);
        put(x, lh - 1, KENAR);
    }
    for y in 0..lh {
        put(0, y, KENAR);
        put(lw - 1, y, KENAR);
    }
    font::draw_text("My Fellows", SOL, 6, |x, y| put(x, y, SOLUK));
    let mut ust = BASLIK_H + 2;
    for (i, s) in satirlar.iter().enumerate() {
        match s {
            Satir::Ayirici => {
                for x in 8..lw - 8 {
                    put(x, ust + AYIRICI_H / 2, KENAR);
                }
            }
            Satir::Oge(yazi, isaretli) => {
                let ust_mu = uzerinde == Some((i, 0));
                if ust_mu {
                    for y in ust..ust + OGE_H {
                        for x in 1..lw - 1 {
                            put(x, y, UZERINDE);
                        }
                    }
                }
                let renk = if ust_mu { PARLAK } else { YAZI };
                let ty = ust + (OGE_H - font::TEXT_H) / 2;
                font::draw_text(yazi, SOL, ty, |x, y| put(x, y, renk));
                if *isaretli {
                    for (dx, dy) in [(0, 3), (1, 4), (2, 5), (3, 4), (4, 3), (5, 2), (6, 1)] {
                        put(lw - 16 + dx, ty + dy, renk);
                        put(lw - 16 + dx, ty + dy + 1, renk);
                    }
                }
            }
            Satir::Secim(d) => {
                for (j, ((yazi, secili), (bx, by, bw))) in d.iter().zip(dugmeler(d, lw)).enumerate() {
                    let ust_mu = uzerinde == Some((i, j));
                    let zemin = if *secili { Some(SECILI) } else if ust_mu { Some(UZERINDE) } else { None };
                    for y in 0..DUGME_H {
                        for x in 0..bw {
                            if let Some(z) = zemin {
                                put(bx + x, ust + by + y, z);
                            } else if x == 0 || y == 0 || x == bw - 1 || y == DUGME_H - 1 {
                                put(bx + x, ust + by + y, KENAR);
                            }
                        }
                    }
                    let renk = if *secili { SECILI_YAZI } else if ust_mu { PARLAK } else { SOLUK };
                    font::draw_text(yazi, bx + 5, ust + by + (DUGME_H - font::TEXT_H) / 2, |x, y| put(x, y, renk));
                }
            }
        }
        ust += boy(s, lw);
    }
    let (w, h) = (lw * olcek, lh * olcek);
    let mut bgra = vec![255u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (r, g, b) = px[((y / olcek) * lw + x / olcek) as usize];
            let o = ((y * w + x) * 4) as usize;
            bgra[o..o + 3].copy_from_slice(&[b, g, r]);
        }
    }
    (bgra, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vurus_ayiriciyi_atlar_dugmeyi_bulur() {
        let m = vec![Satir::Oge("a".into(), false), Satir::Ayirici, Satir::Secim(vec![("bir".into(), true), ("iki".into(), false)])];
        assert_eq!(vurus(&m, 5, BASLIK_H + 3), Some((0, 0)));
        assert_eq!(vurus(&m, 5, BASLIK_H + 2 + OGE_H + 1), None);
        let y = BASLIK_H + 2 + OGE_H + AYIRICI_H + 3;
        assert_eq!(vurus(&m, 10, y), Some((2, 0)));
        assert_eq!(vurus(&m, 8 + font::text_width("bir") + 10 + DUGME_ARA + 1, y), Some((2, 1)));
        assert_eq!(vurus(&m, 5, 2), None);
    }
}
