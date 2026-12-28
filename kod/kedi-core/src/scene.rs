use crate::behavior::Cat;
use crate::objeler::{Obj, World};

/// Önden arkaya çizim sırası: önce bir objenin içindekiler, sonra en eski hareket edenden en yeniye (önde).
fn draw_order(cats: &[&Cat]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..cats.len()).filter(|&i| cats[i].is_active()).collect();
    // Whoever plays a scene stands in front of whoever only watches.
    idx.sort_by_key(|&i| (!cats[i].is_behind(), cats[i].inside().is_none(), cats[i].performs(), cats[i].last_moved_ms));
    idx
}

/// Karakterin ekran ölçeği: dünya ölçeği x karakterin oranı. Tam sayı olması gerekmez (ör. 1,5).
fn draw_scale(c: &Cat, world_scale: f32) -> f32 {
    world_scale * c.size_ratio()
}

/// Karakter `c`'nin çıktı piksel koordinatındaki sol-üst köşesi ve kendi çizim ölçeği.
/// Yükseklik (`alt`) karakterin kendi sprite pikselidir.
fn placement(c: &Cat, world_scale: f32, ground_px: i32) -> Option<(i32, i32, f32)> {
    place_of(c, c.current_clip()?, world_scale, ground_px)
}

fn place_of(c: &Cat, clip: &crate::pack::Clip, world_scale: f32, ground_px: i32) -> Option<(i32, i32, f32)> {
    let s = draw_scale(c, world_scale);
    let x0 = ((c.x + c.shiver()) * world_scale - clip.frame_w as f32 * s / 2.0).round() as i32;
    let y0 = ground_px - ((clip.ground_y as f32 + c.alt()) * s + c.shown_lift() * world_scale).round() as i32;
    Some((x0, y0, s))
}


/// Soot in patches, more of it the higher `level` (0 to 100).
fn blacken([r, g, b, a]: [u8; 4], x: u32, y: u32, level: u32) -> [u8; 4] {
    if level == 0 || a == 0 {
        return [r, g, b, a];
    }
    // Smudges without a pattern: two sizes of soft noise.
    let rnd = |x: u32, y: u32| {
        let mut v = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA6B);
        v = (v ^ (v >> 15)).wrapping_mul(0x2C1B_3C6D);
        ((v ^ (v >> 13)) & 1023) as f32 / 1023.0
    };
    let noise = |cell: u32| {
        let (i, j) = (x / cell, y / cell);
        let (u, v) = ((x % cell) as f32 / cell as f32, (y % cell) as f32 / cell as f32);
        let row = |j: u32| rnd(i, j) * (1.0 - u) + rnd(i + 1, j) * u;
        row(j) * (1.0 - v) + row(j + 1) * v
    };
    let dirt = noise(17) * 0.65 + noise(6) * 0.35;
    if dirt < 1.0 - level as f32 * 0.0058 {
        return [r, g, b, a];
    }
    let grey = ((r as u32 * 30 + g as u32 * 59 + b as u32 * 11) / 100 * 38 / 100 + 14) as u8;
    [grey, grey, grey + 3, a]
}

/// The part of the source pixels that one target pixel covers along one axis when a picture gets smaller: (first, shares).
/// Leaving out rows and columns instead would tear holes into the outlines.
fn shares(d: i32, s: f32, max: u32) -> (u32, [f32; 8]) {
    let (a, b) = (d as f32 / s, ((d + 1) as f32 / s).min(max as f32));
    let first = a.floor();
    let mut out = [0.0; 8];
    for (i, v) in out.iter_mut().enumerate() {
        *v = ((first + i as f32 + 1.0).min(b) - (first + i as f32).max(a)).max(0.0) * s;
    }
    (first as u32, out)
}

/// Hedef boyuttaki bir piksel için kaynak karedeki konum (merkezden örnekleme; tam sayı ölçekte
/// klasik "her piksel s x s" sonucunu verir, 1,5 gibi ölçeklerde en yakın komşu).
fn src_index(d: i32, s: f32, max: u32) -> u32 {
    (((d as f32 + 0.5) / s).floor() as i64).clamp(0, max as i64 - 1) as u32
}

/// Tutulan karakter: göğsünden yatık çizilir. Kareler sprite pikseline oturur, piksel boyu değişmez.
#[allow(clippy::too_many_arguments)]
fn blit_tilted(
    out: &mut [u8],
    width: u32,
    height: u32,
    c: &Cat,
    clip: &crate::pack::Clip,
    frame: u32,
    scale: f32,
    ground_px: i32,
    aci: f32,
    [dx, gogus]: [f32; 2],
) {
    let s = draw_scale(c, scale);
    let (px, py) = (clip.frame_w as f32 / 2.0 + dx, clip.ground_y as f32 - gogus);
    // Dönen karenin sığdığı yarıçap.
    let r = [(0.0, 0.0), (clip.frame_w as f32, 0.0), (0.0, clip.frame_h as f32), (clip.frame_w as f32, clip.frame_h as f32)]
        .iter()
        .map(|(x, y): &(f32, f32)| ((x - px).powi(2) + (y - py).powi(2)).sqrt())
        .fold(0.0, f32::max)
        .ceil();
    let (x0, y0) = (
        (c.x * scale + (dx - r) * s).round() as i32,
        ground_px - ((c.alt() + gogus + r) * s).round() as i32,
    );
    // Artı açı: göğsün altındaki ayaklar sağa savrulur (ekranda saat yönünün tersi).
    let (sin, cos) = aci.sin_cos();
    let n = 2 * r as u32;
    blit(out, width, height, (x0, y0), s, (n, n), (0, n), 100, &|x, y| {
        let (dx, dy) = (x as f32 + 0.5 - r, y as f32 + 0.5 - r);
        let (sx, sy) = (dx * cos - dy * sin + px, dx * sin + dy * cos + py);
        if sx < 0.0 || sy < 0.0 || sx >= clip.frame_w as f32 || sy >= clip.frame_h as f32 {
            return [0; 4];
        }
        clip.pixel(frame, sx as u32, sy as u32)
    });
}

/// BGRA, önceden çarpılmış alfa, `width * height * 4` bayt.
/// Sahnenin görüntüsünü belirleyen her şeyin özeti: iki çağrıda aynı çıkarsa `render` aynı
/// pikselleri üretir, kabuk çizimi ve ekrana vermeyi atlayabilir.
pub fn render_key(cats: &[&Cat], width: u32, height: u32, scale: f32, ground_px: i32) -> u64 {
    render_key_opts(cats, width, height, scale, ground_px, 100)
}

pub fn render_key_opts(cats: &[&Cat], width: u32, height: u32, scale: f32, ground_px: i32, opacity: u8) -> u64 {
    render_key_scene(cats, None, width, height, scale, ground_px, opacity)
}

/// Objelerle birlikte sahne özeti.
pub fn render_key_scene(
    cats: &[&Cat],
    world: Option<&World>,
    width: u32,
    height: u32,
    scale: f32,
    ground_px: i32,
    opacity: u8,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (width, height, scale.to_bits(), ground_px, opacity).hash(&mut h);
    if let Some(w) = world {
        w.key().hash(&mut h);
        w.edit.hash(&mut h);
    }
    for i in draw_order(cats) {
        let c = cats[i];
        i.hash(&mut h);
        c.clip_name().hash(&mut h);
        c.frame_index().hash(&mut h);
        placement(c, scale, ground_px).map(|(x, y, s)| (x, y, s.to_bits())).hash(&mut h);
        c.inside().hash(&mut h);
        if c.yangin().yaniyor() || c.ates_akisi().is_some() {
            (c.now_ms() / 45).hash(&mut h);
        }
        c.fx().key(c.now_ms()).hash(&mut h);
        c.fade().map(|f| (f.0, (f.1 * 12.0) as u32)).hash(&mut h);
        c.melting().map(|(k, f, p)| (k.name.as_str(), f, p / 12)).hash(&mut h);
        c.glows().hash(&mut h);
        c.chutes().for_each(|k| k.key(c.now_ms(), scale).hash(&mut h));
        (c.sky().key(c.now_ms(), scale), c.soot() / 10).hash(&mut h);
        if c.current_clip().and_then(|k| k.scene.as_ref()).is_some_and(|s| !s.blades.is_empty()) {
            (c.now_ms() / 90).hash(&mut h);
        }
        c.tilt().map(|(a, g)| (a.to_bits(), g.map(f32::to_bits))).hash(&mut h);
    }
    h.finish()
}

pub fn render(cats: &[&Cat], width: u32, height: u32, scale: f32, ground_px: i32) -> Vec<u8> {
    render_opts(cats, width, height, scale, ground_px, 100)
}

/// Bir sprite'ı hedef tamponun üstüne bindirir (önceden çarpılmış alfa, en yakın komşu örnekleme).
/// `rows`: kaynak karede çizilecek satırlar [başla, bit). `amul`: ek saydamlık çarpanı, 0 ile 100.
#[allow(clippy::too_many_arguments)]
pub(crate) fn blit(
    out: &mut [u8],
    width: u32,
    height: u32,
    (x0, y0): (i32, i32),
    s: f32,
    (fw, fh): (u32, u32),
    rows: (u32, u32),
    amul: u32,
    pix: &dyn Fn(u32, u32) -> [u8; 4],
) {
    if (0.13..0.995).contains(&s) {
        return blit_smaller(out, width, height, (x0, y0), s, (fw, fh), rows, amul, pix);
    }
    let dw = (fw as f32 * s).round() as i32;
    let dh = (fh as f32 * s).round() as i32;
    for dy in 0..dh {
        let py = y0 + dy;
        if py < 0 || py >= height as i32 {
            continue;
        }
        let sy = src_index(dy, s, fh);
        if sy < rows.0 || sy >= rows.1 {
            continue;
        }
        for dx in 0..dw {
            let px = x0 + dx;
            if px < 0 || px >= width as i32 {
                continue;
            }
            let sx = src_index(dx, s, fw);
            let [r, g, b, a0] = pix(sx, sy);
            let a = (a0 as u32 * amul / 100) as u8;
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
            out[o + 3] = (a as u32 + out[o + 3] as u32 * inv / 255) as u32 as u8;
        }
    }
}

/// `blit` for a picture that is drawn smaller than it is: every target pixel is the mean of what it covers.
#[allow(clippy::too_many_arguments)]
fn blit_smaller(
    out: &mut [u8],
    width: u32,
    height: u32,
    (x0, y0): (i32, i32),
    s: f32,
    (fw, fh): (u32, u32),
    rows: (u32, u32),
    amul: u32,
    pix: &dyn Fn(u32, u32) -> [u8; 4],
) {
    let (dw, dh) = ((fw as f32 * s).ceil() as i32, (fh as f32 * s).ceil() as i32);
    let across: Vec<_> = (0..dw).map(|dx| shares(dx, s, fw)).collect();
    for dy in (-y0).max(0)..dh.min(height as i32 - y0) {
        let (top, down) = shares(dy, s, fh);
        for dx in (-x0).max(0)..dw.min(width as i32 - x0) {
            let (left, along) = across[dx as usize];
            // Colours weighted by their alpha: blue, green, red, alpha.
            let mut sum = [0.0f32; 4];
            for (j, v) in down.iter().enumerate().filter(|v| *v.1 > 0.0) {
                let y = top + j as u32;
                if y < rows.0 || y >= rows.1.min(fh) {
                    continue;
                }
                for (i, u) in along.iter().enumerate().filter(|u| *u.1 > 0.0) {
                    let x = left + i as u32;
                    if x >= fw {
                        continue;
                    }
                    let [r, g, b, a] = pix(x, y);
                    let k = u * v * a as f32 / 255.0;
                    for (t, c) in sum.iter_mut().zip([b, g, r, 255]) {
                        *t += k * c as f32;
                    }
                }
            }
            let a = (sum[3] * amul as f32 / 100.0).min(255.0);
            if a < 1.0 {
                continue;
            }
            let o = (((y0 + dy) as u32 * width + (x0 + dx) as u32) * 4) as usize;
            for (t, c) in out[o..o + 4].iter_mut().zip(sum) {
                *t = (c * amul as f32 / 100.0 + *t as f32 * (255.0 - a) / 255.0).round().min(255.0) as u8;
            }
        }
    }
}

/// Objenin ekrandaki sol-üst köşesi (px) ve çizim ölçeği.
fn obj_placement(o: &Obj, world_scale: f32, ground_px: i32) -> (i32, i32, f32) {
    let s = o.draw_scale(world_scale);
    let d = o.def();
    let ws = world_scale;
    let x0 = (o.x * ws - d.frame_w as f32 * s / 2.0).round() as i32;
    let lift = o.lift + o.blaze.as_ref().and_then(|b| b.coming).unwrap_or(0.0);
    let y0 = ground_px - ((lift * ws) + d.frame_h as f32 * s).round() as i32;
    (x0, y0, s)
}

/// Ekranda objenin kapladığı dikdörtgen: (sol, üst, genişlik, yükseklik).
pub fn obj_rect(o: &Obj, world_scale: f32, ground_px: i32) -> (i32, i32, i32, i32) {
    let (x0, y0, s) = obj_placement(o, world_scale, ground_px);
    let d = o.def();
    (x0, y0, (d.frame_w as f32 * s).round() as i32, (d.frame_h as f32 * s).round() as i32)
}

fn draw_obj(out: &mut [u8], width: u32, height: u32, o: &Obj, scale: f32, ground_px: i32, front: bool) {
    let d = o.def();
    let (x0, y0, s) = obj_placement(o, scale, ground_px);
    let frame = o.frame().min(d.frame_count - 1);
    let rows = match (d.front_y, front) {
        (Some(f), false) => (0, f),
        (Some(f), true) => (f, d.frame_h),
        (None, false) => (0, d.frame_h),
        (None, true) => (0, 0),
    };
    blit(out, width, height, (x0, y0), s, (d.frame_w, d.frame_h), rows, o.opacity as u32, &|x, y| o.pixel(frame, if o.left { d.frame_w - 1 - x } else { x }, y));
}

/// Düzenleme modunda tutulabilir objelerin çevresine ince çerçeve.
fn draw_frame(out: &mut [u8], width: u32, height: u32, r: (i32, i32, i32, i32)) {
    let (x, y, w, h) = r;
    let mut put = |px: i32, py: i32| {
        if px >= 0 && py >= 0 && px < width as i32 && py < height as i32 {
            let o = ((py as u32 * width + px as u32) * 4) as usize;
            out[o..o + 4].copy_from_slice(&[255, 255, 255, 230]);
        }
    };
    for dx in 0..w {
        if (dx / 4) % 2 == 0 {
            put(x + dx, y);
            put(x + dx, y + h - 1);
        }
    }
    for dy in 0..h {
        if (dy / 4) % 2 == 0 {
            put(x, y + dy);
            put(x + w - 1, y + dy);
        }
    }
}

/// `opacity`: yüzde (20 ile 100). 100'den azsa tüm sahne bu oranda saydamlaşır (önceden çarpılmış alfa).
pub fn render_opts(cats: &[&Cat], width: u32, height: u32, scale: f32, ground_px: i32, opacity: u8) -> Vec<u8> {
    render_scene(cats, None, width, height, scale, ground_px, opacity)
}

/// Katmanlar (arkadan öne): zemin objeleri ve ön kenarı olanların arka kısmı, karakterler,
/// ön kenarların ön kısmı, kelebek.
pub fn render_scene(
    cats: &[&Cat],
    world: Option<&World>,
    width: u32,
    height: u32,
    scale: f32,
    ground_px: i32,
    opacity: u8,
) -> Vec<u8> {
    render_scene_with(cats, world, width, height, scale, ground_px, opacity, 0)
}

/// Yumuşak zemin gölgesi: ağırlık merkezi `(cx, cy)`, yarıçaplar `(rx, ry)`, en koyu alfa `alpha` (0..=255).
/// Kenara doğru yumuşakça sönen elips; çıktı BGRA, önceden çarpılmış alfa (diğer çizimlerle aynı).
fn soft_shadow(out: &mut [u8], width: u32, height: u32, at: (f32, f32), size: (f32, f32), alpha: f32) {
    // Koyu mavimsi gri: siyahtan daha doğal.
    soft_spot(out, width, height, at, size, alpha, (28, 24, 40));
}

fn soft_spot(out: &mut [u8], width: u32, height: u32, (cx, cy): (f32, f32), (rx, ry): (f32, f32), alpha: f32, (r, g, b): (u32, u32, u32)) {
    if rx < 1.0 || ry < 1.0 || alpha <= 0.0 {
        return;
    }
    let (x0, x1) = ((cx - rx).floor().max(0.0) as i32, (cx + rx).ceil().min(width as f32 - 1.0) as i32);
    let (y0, y1) = ((cy - ry).floor().max(0.0) as i32, (cy + ry).ceil().min(height as f32 - 1.0) as i32);
    for py in y0..=y1 {
        for px in x0..=x1 {
            let (dx, dy) = ((px as f32 + 0.5 - cx) / rx, (py as f32 + 0.5 - cy) / ry);
            let d2 = dx * dx + dy * dy;
            if d2 >= 1.0 {
                continue;
            }
            let t = 1.0 - d2;
            let a = (alpha * t * t.sqrt()).round() as u32;
            if a == 0 {
                continue;
            }
            let (pr, pg, pb) = (r * a / 255, g * a / 255, b * a / 255);
            let o = ((py as u32 * width + px as u32) * 4) as usize;
            let inv = 255 - a;
            out[o] = (pb + out[o] as u32 * inv / 255) as u8;
            out[o + 1] = (pg + out[o + 1] as u32 * inv / 255) as u8;
            out[o + 2] = (pr + out[o + 2] as u32 * inv / 255) as u8;
            out[o + 3] = (a + out[o + 3] as u32 * inv / 255) as u8;
        }
    }
}

/// Ateş geçişinde ağızdan yere uzanan ateş akışı.
fn draw_stream(out: &mut [u8], width: u32, height: u32, c: &Cat, scale: f32, ground_px: i32) {
    let Some(boy) = c.ates_akisi() else { return };
    let Some(agiz) = c.current_clip().and_then(|k| k.mouth.first()) else { return };
    let yon = if c.facing() == crate::pack::Facing::Left { "left" } else { "right" };
    let Some(akis) = c.pack.get(&format!("stream_{yon}")) else { return };
    let Some(uc) = akis.mouth.first() else { return };
    let s = draw_scale(c, scale);
    let (mx, my) = (c.x * scale + agiz[0] * s, ground_px as f32 - (c.alt() + agiz[1]) * s);
    let k = s * boy;
    let frame = ((c.now_ms() / akis.frame_ms as u64) % akis.frame_count as u64) as u32;
    let x0 = mx - (akis.frame_w as f32 / 2.0 + uc[0]) * k;
    let y0 = my - (akis.ground_y as f32 - uc[1]) * k;
    let boyut = ((akis.frame_w as f32 * k).round() as i32, (akis.frame_h as f32 * k).round() as i32);
    crate::gecis::kare(out, width, height, akis, frame, (x0.round() as i32, y0.round() as i32), boyut, false);
}

/// Aynı sahne, ek olarak kedi ve objelerin altına yumuşak zemin gölgesi (`shadow_pct`: 0 kapalı, 100 en koyu).
pub fn render_scene_with(
    cats: &[&Cat],
    world: Option<&World>,
    width: u32,
    height: u32,
    scale: f32,
    ground_px: i32,
    opacity: u8,
    shadow_pct: u8,
) -> Vec<u8> {
    let mut out = vec![0u8; (width * height * 4) as usize];
    use crate::objeler::Role;
    let objs: Vec<&Obj> = match world {
        Some(w) if w.visible => w.objs.iter().collect(),
        _ => Vec::new(),
    };
    // İçinde görünen bir karakter var mı?
    let dolu = |o: &Obj| cats.iter().any(|c| c.is_active() && c.inside() == Some(o.id.as_str()));
    // Dolu objelerin ön kenarı: içindekilerin önünde, dışarıdakilerin arkasında.
    let on_kenarlar = |out: &mut [u8]| {
        for o in objs.iter().filter(|o| dolu(o)) {
            draw_obj(out, width, height, o, scale, ground_px, true);
        }
        for c in cats.iter().filter(|c| c.is_active()) {
            if let Some(b) = &c.sky().balloon {
                b.draw_front(out, width, height, scale, draw_scale(c, scale), ground_px);
            }
        }
    };
    if shadow_pct > 0 {
        let base = shadow_pct.min(100) as f32 * 0.8 * 255.0 / 100.0 * opacity as f32 / 100.0;
        let ws = scale;
        for o in objs.iter().filter(|o| matches!(o.def().role, Role::Bed | Role::Box | Role::Scratch | Role::Food | Role::Water | Role::Pool)) {
            let (ox, _, s) = obj_placement(o, scale, ground_px);
            let rx = o.def().frame_w as f32 * s * 0.5;
            let ry = (rx * 0.16).max(2.0 * ws * 0.5);
            let w = o.def().frame_w as f32 * s;
            soft_shadow(&mut out, width, height, (ox as f32 + w / 2.0, ground_px as f32 - ry * 0.55), (rx, ry), base * 0.8);
        }
        for i in draw_order(cats) {
            let c = cats[i];
            if c.inside().is_some() {
                continue; // gölgesini obje yapar
            }
            let Some(clip) = c.current_clip() else { continue };
            let s = draw_scale(c, scale);
            let lift = c.alt() * s + c.lift() * ws;
            let fade = 1.0 / (1.0 + lift / (14.0 * ws));
            // Kare, kanat ya da kuyruk için geniş olabilir; gölge karakterin boyuna göre sınırlı kalır.
            let en = clip.frame_w.min(c.sit_w() * 5 / 4).max(1);
            let rx = (en as f32 * s * 0.30) * (0.6 + 0.4 * fade);
            let ry = (rx * 0.18).max(2.0 * ws * 0.5);
            let mut place = (c.x * ws, rx);
            if clip.scene.is_some() {
                // A drawn scene moves inside its frame and may show two pets: the shadow lies under what touches the ground.
                let Some((a, b)) = clip.on_ground(c.frame_index().min(clip.frame_count - 1)) else { continue };
                let half = (b - a) as f32 * s / 2.0;
                place = ((c.x * ws - clip.frame_w as f32 * s / 2.0) + a as f32 * s + half, (half * 1.1).max(rx * 0.5));
            }
            soft_shadow(&mut out, width, height, (place.0, ground_px as f32 - ry * 0.55), (place.1, ry), base * fade);
        }
    }
    if let Some(w) = world.filter(|w| w.visible) {
        w.festive.draw_back(&mut out, width, height, scale, ground_px);
        w.ambient.draw_back(&mut out, width, height, scale, ground_px);
    }
    for o in objs.iter().filter(|o| o.def().role != Role::Butterfly) {
        draw_obj(&mut out, width, height, o, scale, ground_px, false);
        // Boş obje bütün hâliyle karakterlerin arkasında kalır; ön kenar yalnız içindekini örter.
        if !dolu(o) {
            draw_obj(&mut out, width, height, o, scale, ground_px, true);
        }
    }
    for o in objs.iter().filter(|o| o.blaze.is_some()) {
        let (x0, y0, s) = obj_placement(o, scale, ground_px);
        let (mid, d) = (x0 as f32 + o.def().frame_w as f32 * s / 2.0, o.def());
        if let Some(b) = &o.blaze {
            if b.coming.is_some() {
                crate::props::draw(&mut out, width, height, crate::props::Pic::Canopy, (mid, y0 as f32 + 3.0 * s), s);
            }
            b.draw(&mut out, width, height, mid, ground_px as f32 - o.lift * scale, s.max(1.0), d.frame_h as f32 * (s / s.max(1.0)));
        }
    }
    for c in cats.iter().filter(|c| c.is_active() && !c.sky().props.is_empty()) {
        crate::sky::draw_props(&mut out, width, height, c.sky(), false, scale, draw_scale(c, scale), ground_px);
    }
    for c in cats.iter().filter(|c| c.is_active()) {
        crate::sky::draw_tube(&mut out, width, height, c.sky(), scale, draw_scale(c, scale), ground_px);
    }
    let balloons = |out: &mut [u8]| {
        for c in cats.iter().filter(|c| c.is_active()) {
            if let Some(b) = &c.sky().balloon {
                b.draw_back(out, width, height, c.now_ms(), scale, draw_scale(c, scale), ground_px);
            }
        }
    };
    // Whoever flies behind the balloon is drawn before it.
    let behind = cats.iter().filter(|c| c.is_active() && c.is_behind()).count();
    if behind == 0 {
        balloons(&mut out);
    }
    // Kelebek kedilerin yüzünü örtmesin diye arkalarında uçar.
    for o in objs.iter().filter(|o| o.def().role == Role::Butterfly) {
        draw_obj(&mut out, width, height, o, scale, ground_px, false);
    }
    // The warmth of a sleeping fire breather, in the rhythm of its breath.
    for c in cats.iter().filter(|c| c.is_active() && c.glows()) {
        let s = draw_scale(c, scale);
        let breath = if c.frame_index() % 2 == 0 { 1.0 } else { 0.86 };
        soft_spot(&mut out, width, height, (c.x * scale, ground_px as f32 - 14.0 * s), (150.0 * s, 46.0 * s), 74.0 * breath * opacity as f32 / 100.0, (255, 150, 62));
    }
    for c in cats.iter().filter(|c| c.is_active() && c.yangin().yaniyor()) {
        let s = draw_scale(c, scale);
        crate::gecis::ciz(&mut out, width, height, &c.pack, c.yangin(), c.now_ms(), scale, s, ground_px);
    }
    for c in cats.iter().filter(|c| c.is_active()) {
        for k in c.chutes() {
            crate::chute::draw(&mut out, width, height, k, c.now_ms(), scale, ground_px);
        }
    }
    let sira = draw_order(cats);
    let icerde = behind + sira.iter().filter(|&&i| cats[i].inside().is_some() && !cats[i].is_behind()).count();
    for (n, i) in sira.iter().copied().enumerate() {
        if n == behind && behind > 0 {
            balloons(&mut out);
        }
        if n == icerde {
            on_kenarlar(&mut out);
        }
        let c = cats[i];
        let (Some(clip), Some((x0, y0, s))) = (c.current_clip(), placement(c, scale, ground_px)) else {
            continue;
        };
        let frame = c.frame_index().min(clip.frame_count - 1);
        if let Some((aci, gogus)) = c.tilt() {
            blit_tilted(&mut out, width, height, c, clip, frame, scale, ground_px, aci, gogus);
            continue;
        }
        // In a box nothing of the pet shows beside or under the rim.
        let rim = objs.iter().filter(|o| o.def().role == Role::Box && c.inside() == Some(o.id.as_str())).find_map(|o| {
            let (_, y, k) = obj_placement(o, scale, ground_px);
            Some(y as f32 + o.def().front_y? as f32 * k)
        });
        let rows = rim.map_or(clip.frame_h, |y| (((y - y0 as f32) / s).ceil().max(0.0) as u32).min(clip.frame_h));
        // A drawn scene may melt from one frame into the next instead of jumping.
        let layers = match c.fade() {
            Some((before, p)) => [(before, ((1.0 - p * p) * 100.0) as u32), (frame, ((1.0 - (1.0 - p) * (1.0 - p)) * 100.0) as u32)],
            None => [(frame, 100), (frame, 0)],
        };
        for (frame, percent) in layers.into_iter().filter(|l| l.1 > 0) {
            blit(
                &mut out,
                width,
                height,
                (x0, y0),
                s,
                (clip.frame_w, clip.frame_h),
                (0, rows),
                percent,
                &|x, y| blacken(clip.pixel(frame, x, y), x, y, c.soot()),
            );
        }
        if let Some(w) = world.filter(|w| w.visible) {
            w.festive.draw_hat(&mut out, width, height, c, (x0, y0), s);
        }
        if let Some(list) = clip.scene.as_ref().and_then(|s| s.blades.get(frame as usize)) {
            let d = if clip.facing == crate::pack::Facing::Left { -s } else { s };
            let at = |x: f32, up: f32| (c.x * scale + x * d, ground_px as f32 - (up + c.alt()) * s);
            for b in list {
                crate::sky::blade(&mut out, width, height, at(b[0], b[1]), at(b[2], b[3]), s.max(1.0), b[4] > 0.5, c.now_ms());
            }
        }
        // The pose before the scene, or the last one of it, melts away on top.
        if let Some((old, frame, percent)) = c.melting() {
            if let Some((x, y, s)) = place_of(c, old, scale, ground_px) {
                blit(&mut out, width, height, (x, y), s, (old.frame_w, old.frame_h), (0, old.frame_h), percent, &|x, y| old.pixel(frame, x, y));
            }
        }
        draw_stream(&mut out, width, height, c, scale, ground_px);
    }
    if behind > 0 && behind == sira.len() {
        balloons(&mut out);
    }
    if icerde == sira.len() {
        on_kenarlar(&mut out);
    }
    for c in cats.iter().filter(|c| c.is_active()) {
        crate::fx::draw(&mut out, width, height, c.fx(), c.now_ms(), scale, draw_scale(c, scale), ground_px);
    }
    for c in cats.iter().filter(|c| c.is_active() && !c.sky().is_empty()) {
        crate::sky::draw_props(&mut out, width, height, c.sky(), true, scale, draw_scale(c, scale), ground_px);
        crate::sky::draw(&mut out, width, height, c.sky(), c.now_ms(), scale, draw_scale(c, scale), ground_px);
    }
    if let Some(w) = world.filter(|w| w.visible) {
        w.festive.draw_front(&mut out, width, height, scale, ground_px);
        w.ambient.draw_front(&mut out, width, height, scale, ground_px);
    }
    if let Some(w) = world {
        if w.visible && w.edit {
            for o in &w.objs {
                draw_frame(&mut out, width, height, obj_rect(o, scale, ground_px));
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
pub fn hit_test(cats: &[&Cat], scale: f32, ground_px: i32, px: i32, py: i32) -> Option<usize> {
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
