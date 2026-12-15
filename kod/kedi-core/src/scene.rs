use crate::behavior::Cat;

/// Önden arkaya çizim sırası: önce en eski hareket eden, en son en yeni hareket eden (önde).
fn draw_order(cats: &[&Cat]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..cats.len()).filter(|&i| cats[i].is_active()).collect();
    idx.sort_by_key(|&i| cats[i].last_moved_ms);
    idx
}

/// Karakterin ekran ölçeği: dünya ölçeği x karakterin oranı. Tam sayı olması gerekmez (ör. 1,5).
fn draw_scale(c: &Cat, world_scale: u32) -> f32 {
    world_scale.max(1) as f32 * c.size_ratio()
}

/// Karakter `c`'nin çıktı piksel koordinatındaki sol-üst köşesi ve kendi çizim ölçeği.
/// Yükseklik (`alt`) karakterin kendi sprite pikselidir.
fn placement(c: &Cat, world_scale: u32, ground_px: i32) -> Option<(i32, i32, f32)> {
    let clip = c.current_clip()?;
    let s = draw_scale(c, world_scale);
    let x0 = (c.x * world_scale.max(1) as f32 - clip.frame_w as f32 * s / 2.0).round() as i32;
    let y0 = ground_px - ((clip.ground_y as f32 + c.alt()) * s).round() as i32;
    Some((x0, y0, s))
}

/// Hedef boyuttaki bir piksel için kaynak karedeki konum (merkezden örnekleme; tam sayı ölçekte
/// klasik "her piksel s x s" sonucunu verir, 1,5 gibi ölçeklerde en yakın komşu).
fn src_index(d: i32, s: f32, max: u32) -> u32 {
    (((d as f32 + 0.5) / s).floor() as i64).clamp(0, max as i64 - 1) as u32
}

/// BGRA, önceden çarpılmış alfa, `width * height * 4` bayt.
/// Sahnenin görüntüsünü belirleyen her şeyin özeti: iki çağrıda aynı çıkarsa `render` aynı
/// pikselleri üretir, kabuk çizimi ve ekrana vermeyi atlayabilir.
pub fn render_key(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32) -> u64 {
    render_key_opts(cats, width, height, scale, ground_px, 100)
}

pub fn render_key_opts(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32, opacity: u8) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (width, height, scale.max(1), ground_px, opacity).hash(&mut h);
    for i in draw_order(cats) {
        let c = cats[i];
        i.hash(&mut h);
        c.clip_name().hash(&mut h);
        c.frame_index().hash(&mut h);
        placement(c, scale.max(1), ground_px).map(|(x, y, s)| (x, y, s.to_bits())).hash(&mut h);
    }
    h.finish()
}

pub fn render(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32) -> Vec<u8> {
    render_opts(cats, width, height, scale, ground_px, 100)
}

/// `opacity`: yüzde (20 ile 100). 100'den azsa tüm sahne bu oranda saydamlaşır (önceden çarpılmış alfa).
pub fn render_opts(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32, opacity: u8) -> Vec<u8> {
    let mut out = vec![0u8; (width * height * 4) as usize];
    let scale = scale.max(1);
    for i in draw_order(cats) {
        let c = cats[i];
        let (Some(clip), Some((x0, y0, s))) = (c.current_clip(), placement(c, scale, ground_px)) else {
            continue;
        };
        let frame = c.frame_index().min(clip.frame_count - 1);
        let dw = (clip.frame_w as f32 * s).round() as i32;
        let dh = (clip.frame_h as f32 * s).round() as i32;
        for dy in 0..dh {
            let py = y0 + dy;
            if py < 0 || py >= height as i32 {
                continue;
            }
            let sy = src_index(dy, s, clip.frame_h);
            for dx in 0..dw {
                let px = x0 + dx;
                if px < 0 || px >= width as i32 {
                    continue;
                }
                let sx = src_index(dx, s, clip.frame_w);
                let [r, g, b, a] = clip.pixel(frame, sx, sy);
                if a == 0 {
                    continue;
                }
                let (pr, pg, pb) = (
                    (r as u32 * a as u32 / 255) as u8,
                    (g as u32 * a as u32 / 255) as u8,
                    (b as u32 * a as u32 / 255) as u8,
                );
                let o = ((py as u32 * width + px as u32) * 4) as usize;
                let inv = 255 - a as u32;
                out[o] = (pb as u32 + out[o] as u32 * inv / 255) as u8;
                out[o + 1] = (pg as u32 + out[o + 1] as u32 * inv / 255) as u8;
                out[o + 2] = (pr as u32 + out[o + 2] as u32 * inv / 255) as u8;
                out[o + 3] = (a as u32 + out[o + 3] as u32 * inv / 255) as u8;
            }
        }
    }
    if opacity < 100 {
        let k = opacity.clamp(0, 100) as u32;
        for v in out.iter_mut() {
            *v = (*v as u32 * k / 100) as u8;
        }
    }
    out
}

/// İmleç (px, py) hangi karakterin görünür pikselinin üstünde? Önde olan öncelikli.
pub fn hit_test(cats: &[&Cat], scale: u32, ground_px: i32, px: i32, py: i32) -> Option<usize> {
    let scale = scale.max(1);
    for &i in draw_order(cats).iter().rev() {
        let c = cats[i];
        let (Some(clip), Some((x0, y0, s))) = (c.current_clip(), placement(c, scale, ground_px)) else {
            continue;
        };
        let (dx, dy) = (px - x0, py - y0);
        let dw = (clip.frame_w as f32 * s).round() as i32;
        let dh = (clip.frame_h as f32 * s).round() as i32;
        if dx < 0 || dy < 0 || dx >= dw || dy >= dh {
            continue;
        }
        let frame = c.frame_index().min(clip.frame_count - 1);
        if clip.pixel(frame, src_index(dx, s, clip.frame_w), src_index(dy, s, clip.frame_h))[3] > 0 {
            return Some(i);
        }
    }
    None
}
