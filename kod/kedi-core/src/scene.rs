use crate::behavior::Cat;

/// Önden arkaya çizim sırası: önce en eski hareket eden, en son en yeni hareket eden (önde).
fn draw_order(cats: &[&Cat]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..cats.len()).filter(|&i| cats[i].is_active()).collect();
    idx.sort_by_key(|&i| cats[i].last_moved_ms);
    idx
}

/// Kedi `c`'nin çıktı piksel koordinatındaki sol-üst köşesi ve (kare, ölçek) bilgisi.
fn placement(c: &Cat, scale: u32, ground_px: i32) -> Option<(i32, i32)> {
    let clip = c.current_clip()?;
    let x0 = ((c.x - clip.frame_w as f32 / 2.0) * scale as f32).round() as i32;
    let y0 = ground_px - (clip.ground_y * scale) as i32;
    Some((x0, y0))
}

/// BGRA, önceden çarpılmış alfa, `width * height * 4` bayt.
/// Sahnenin görüntüsünü belirleyen her şeyin özeti: iki çağrıda aynı çıkarsa `render` aynı
/// pikselleri üretir, kabuk çizimi ve ekrana vermeyi atlayabilir.
pub fn render_key(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (width, height, scale.max(1), ground_px).hash(&mut h);
    for i in draw_order(cats) {
        let c = cats[i];
        i.hash(&mut h);
        c.clip_name().hash(&mut h);
        c.frame_index().hash(&mut h);
        placement(c, scale.max(1), ground_px).hash(&mut h);
    }
    h.finish()
}

pub fn render(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32) -> Vec<u8> {
    let mut out = vec![0u8; (width * height * 4) as usize];
    let scale = scale.max(1);
    for i in draw_order(cats) {
        let c = cats[i];
        let (Some(clip), Some((x0, y0))) = (c.current_clip(), placement(c, scale, ground_px))
        else {
            continue;
        };
        let frame = c.frame_index().min(clip.frame_count - 1);
        for sy in 0..clip.frame_h {
            for sx in 0..clip.frame_w {
                let [r, g, b, a] = clip.pixel(frame, sx, sy);
                if a == 0 {
                    continue;
                }
                let (pr, pg, pb) = (
                    (r as u32 * a as u32 / 255) as u8,
                    (g as u32 * a as u32 / 255) as u8,
                    (b as u32 * a as u32 / 255) as u8,
                );
                for dy in 0..scale {
                    let py = y0 + (sy * scale + dy) as i32;
                    if py < 0 || py >= height as i32 {
                        continue;
                    }
                    for dx in 0..scale {
                        let px = x0 + (sx * scale + dx) as i32;
                        if px < 0 || px >= width as i32 {
                            continue;
                        }
                        let o = ((py as u32 * width + px as u32) * 4) as usize;
                        let inv = 255 - a as u32;
                        out[o] = (pb as u32 + out[o] as u32 * inv / 255) as u8;
                        out[o + 1] = (pg as u32 + out[o + 1] as u32 * inv / 255) as u8;
                        out[o + 2] = (pr as u32 + out[o + 2] as u32 * inv / 255) as u8;
                        out[o + 3] = (a as u32 + out[o + 3] as u32 * inv / 255) as u8;
                    }
                }
            }
        }
    }
    out
}

/// İmleç (px, py) hangi kedinin görünür pikselinin üstünde? Önde olan öncelikli.
pub fn hit_test(cats: &[&Cat], scale: u32, ground_px: i32, px: i32, py: i32) -> Option<usize> {
    let scale = scale.max(1) as i32;
    for &i in draw_order(cats).iter().rev() {
        let c = cats[i];
        let (Some(clip), Some((x0, y0))) =
            (c.current_clip(), placement(c, scale as u32, ground_px))
        else {
            continue;
        };
        let sx = (px - x0).div_euclid(scale);
        let sy = (py - y0).div_euclid(scale);
        if px < x0 || py < y0 || sx >= clip.frame_w as i32 || sy >= clip.frame_h as i32 {
            continue;
        }
        let frame = c.frame_index().min(clip.frame_count - 1);
        if clip.pixel(frame, sx as u32, sy as u32)[3] > 0 {
            return Some(i);
        }
    }
    None
}
