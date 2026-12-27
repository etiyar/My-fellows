//! Sahne üstüne çizilen efektler (şimdilik şarj şoku). Kabuklar ortak kullanır.

/// Şarj şoku efektinin toplam süresi.
pub const SOK_MS: i32 = 2500;
/// İlk aşama: parlama.
const FLASH_MS: i32 = 600;

/// `out`: `w*h*4` önceden çarpılmış alfa; `bgra`: kanal sırası (Windows true, Android false).
/// `xs`: kedilerin konumu (oyun pikseli), `t`: kare sayacı, `left_ms`: efektin kalan süresi.
#[allow(clippy::too_many_arguments)]
pub fn sparks(out: &mut [u8], w: i32, h: i32, scale: f32, ground: i32, xs: &[f32], t: u64, left_ms: i32, bgra: bool) {
    // The marks keep whole pixels, their places follow the size.
    let sc = scale.round().max(1.0) as i32;
    let far = |v: i32| (v as f32 * scale).round() as i32;
    let flash = left_ms > SOK_MS - FLASH_MS;
    // Parlama: ilk aşamada her iki karede bir sahne beyaza doğru açılır.
    if flash && (t / 2) % 2 == 0 {
        for p in out.chunks_exact_mut(4) {
            let a = p[3] as u32;
            if a > 0 {
                for c in p.iter_mut().take(3) {
                    let v = *c as u32;
                    *c = (v + (a - v.min(a)) * 45 / 100) as u8;
                }
            }
        }
    }
    let renk = |c: [u8; 3]| if bgra { [c[2], c[1], c[0]] } else { c };
    let put = |out: &mut [u8], x: i32, y: i32, size: i32, col: [u8; 3]| {
        for yy in y..y + size {
            for xx in x..x + size {
                if xx >= 0 && yy >= 0 && xx < w && yy < h {
                    let o = ((yy * w + xx) * 4) as usize;
                    out[o..o + 4].copy_from_slice(&{
                    let c = renk(col);
                    [c[0], c[1], c[2], 255]
                });
                }
            }
        }
    };
    for (i, &x) in xs.iter().enumerate() {
        let cx = (x * scale) as i32;
        let base = ground;
        // Çatallı yıldırım çizgileri: kedinin üstünden gövdesine doğru rastgele yürüyüş.
        for l in 0..2u64 {
            let hs = (t / 3).wrapping_mul(0x85EB_CA6B).wrapping_add(l * 31 + i as u64 * 977);
            let mut x = cx + ((hs % 31) as i32 - 15) * sc;
            let mut y = base - far(96);
            for seg in 0..7u64 {
                let r = (hs >> (seg * 4)) & 15;
                put(out, x, y, sc.max(2), [255, 255, 255]);
                put(out, x + sc, y, sc.max(2), [120, 200, 255]);
                x += (r as i32 % 7 - 3) * sc * 2;
                y += 9 * sc;
            }
        }
        // ⚡ simgesi: kedinin üstünde sarı şimşek.
        if left_ms < SOK_MS - FLASH_MS {
            const BOLT: [&str; 7] = ["...XXX.", "..XXX..", ".XXX...", "XXXXXX.", "..XXX..", ".XX....", "X......"];
            for (by, row) in BOLT.iter().enumerate() {
                for (bx, ch) in row.bytes().enumerate() {
                    if ch == b'X' {
                        put(out, cx - 4 * sc * 2 + bx as i32 * sc * 2, base - far(118) + by as i32 * sc * 2, sc * 2, [255, 214, 51]);
                    }
                }
            }
        }
        for k in 0..14u64 {
            let hsh = (t / 2).wrapping_mul(0x9E37_79B9).wrapping_add(k * 7919 + i as u64 * 104_729);
            let hsh = hsh ^ (hsh >> 13);
            let dx = (hsh % 41) as i32 - 20;
            let dy = ((hsh / 41) % 40) as i32;
            let px = cx + dx * sc;
            let py = base - (8 + dy) * sc;
            let col: [u8; 3] = if (hsh >> 7) & 1 == 0 { [255, 255, 255] } else { [120, 200, 255] };
            let size = if flash { 3 } else { 2 } * sc;
            for y in py..py + size {
                for x in px..px + size {
                    if x >= 0 && y >= 0 && x < w && y < h {
                        let o = ((y * w + x) * 4) as usize;
                        out[o..o + 4].copy_from_slice(&{
                    let c = renk(col);
                    [c[0], c[1], c[2], 255]
                });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparks_draw_and_swap_channels() {
        let (mut a, mut b) = (vec![0u8; 400 * 400 * 4], vec![0u8; 400 * 400 * 4]);
        sparks(&mut a, 400, 400, 2.0, 396, &[100.0], 8, 500, false);
        sparks(&mut b, 400, 400, 2.0, 396, &[100.0], 8, 500, true);
        assert!(a.iter().any(|v| *v != 0));
        assert!(a.chunks(4).zip(b.chunks(4)).all(|(x, y)| x[0] == y[2] && x[2] == y[0] && x[1] == y[1]));
    }
}
