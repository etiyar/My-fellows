use crate::behavior::Cat;
use crate::objeler::{Obj, World};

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


/// Kedi bu yatağın üstünde yatıyor ya da uyuyor mu? Yalnız o zaman yatağın ön kenarı kediyi örter. Ayakta ya da
/// oturan kedi yatağın önünde durur (ön kenar kediyi ortadan kesmesin).
fn on_bed(c: &Cat, o: &Obj, scale: u32) -> bool {
    use crate::objeler::Role;
    let d = o.def();
    if d.role != Role::Bed || d.front_y.is_none() {
        return false;
    }
    let n = c.clip_name();
    if !(n.starts_with("lie") || n.starts_with("sleep")) {
        return false;
    }
    let half = d.frame_w as f32 * o.draw_scale(scale) / scale.max(1) as f32 / 2.0;
    (c.x - o.x).abs() <= half * 0.8
}

/// Yatakta yatan kedi, yatağın ön kenarının arkasında kalıp yarısı kesilmiş görünmesin diye yukarı kaldırılır
/// (ekran pikseli): kenar yüksekliğinin yarısına yakın.
fn bed_rise(c: &Cat, world: Option<&World>, scale: u32) -> i32 {
    let Some(w) = world.filter(|w| w.visible) else { return 0 };
    for o in w.objs.iter().filter(|o| on_bed(c, o, scale)) {
        let d = o.def();
        let f = d.front_y.unwrap_or(0);
        return ((d.frame_h - f) as f32 * o.draw_scale(scale) * 0.45).round() as i32;
    }
    0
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
    scale: u32,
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
        (c.x * scale.max(1) as f32 + (dx - r) * s).round() as i32,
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
pub fn render_key(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32) -> u64 {
    render_key_opts(cats, width, height, scale, ground_px, 100)
}

pub fn render_key_opts(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32, opacity: u8) -> u64 {
    render_key_scene(cats, None, width, height, scale, ground_px, opacity)
}

/// Objelerle birlikte sahne özeti.
pub fn render_key_scene(
    cats: &[&Cat],
    world: Option<&World>,
    width: u32,
    height: u32,
    scale: u32,
    ground_px: i32,
    opacity: u8,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (width, height, scale.max(1), ground_px, opacity).hash(&mut h);
    if let Some(w) = world {
        w.key().hash(&mut h);
        w.edit.hash(&mut h);
    }
    for i in draw_order(cats) {
        let c = cats[i];
        i.hash(&mut h);
        c.clip_name().hash(&mut h);
        c.frame_index().hash(&mut h);
        placement(c, scale.max(1), ground_px).map(|(x, y, s)| (x, y, s.to_bits())).hash(&mut h);
        bed_rise(c, world, scale.max(1)).hash(&mut h);
        c.tilt().map(|(a, g)| (a.to_bits(), g.map(f32::to_bits))).hash(&mut h);
    }
    h.finish()
}

pub fn render(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32) -> Vec<u8> {
    render_opts(cats, width, height, scale, ground_px, 100)
}

/// Bir sprite'ı hedef tamponun üstüne bindirir (önceden çarpılmış alfa, en yakın komşu örnekleme).
/// `rows`: kaynak karede çizilecek satırlar [başla, bit). `amul`: ek saydamlık çarpanı, 0 ile 100.
#[allow(clippy::too_many_arguments)]
fn blit(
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

/// Objenin ekrandaki sol-üst köşesi (px) ve çizim ölçeği.
fn obj_placement(o: &Obj, world_scale: u32, ground_px: i32) -> (i32, i32, f32) {
    let s = o.draw_scale(world_scale);
    let d = o.def();
    let ws = world_scale.max(1) as f32;
    let x0 = (o.x * ws - d.frame_w as f32 * s / 2.0).round() as i32;
    let y0 = ground_px - ((o.lift * ws) + d.frame_h as f32 * s).round() as i32;
    (x0, y0, s)
}

/// Ekranda objenin kapladığı dikdörtgen: (sol, üst, genişlik, yükseklik).
pub fn obj_rect(o: &Obj, world_scale: u32, ground_px: i32) -> (i32, i32, i32, i32) {
    let (x0, y0, s) = obj_placement(o, world_scale, ground_px);
    let d = o.def();
    (x0, y0, (d.frame_w as f32 * s).round() as i32, (d.frame_h as f32 * s).round() as i32)
}

fn draw_obj(out: &mut [u8], width: u32, height: u32, o: &Obj, scale: u32, ground_px: i32, front: bool) {
    let d = o.def();
    let (x0, y0, s) = obj_placement(o, scale, ground_px);
    let frame = o.frame().min(d.frame_count - 1);
    let rows = match (d.front_y, front) {
        (Some(f), false) => (0, f),
        (Some(f), true) => (f, d.frame_h),
        (None, false) => (0, d.frame_h),
        (None, true) => (0, 0),
    };
    blit(out, width, height, (x0, y0), s, (d.frame_w, d.frame_h), rows, o.opacity as u32, &|x, y| d.pixel(frame, x, y));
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
pub fn render_opts(cats: &[&Cat], width: u32, height: u32, scale: u32, ground_px: i32, opacity: u8) -> Vec<u8> {
    render_scene(cats, None, width, height, scale, ground_px, opacity)
}

/// Katmanlar (arkadan öne): zemin objeleri ve ön kenarı olanların arka kısmı, karakterler,
/// ön kenarların ön kısmı, kelebek.
pub fn render_scene(
    cats: &[&Cat],
    world: Option<&World>,
    width: u32,
    height: u32,
    scale: u32,
    ground_px: i32,
    opacity: u8,
) -> Vec<u8> {
    render_scene_with(cats, world, width, height, scale, ground_px, opacity, 0)
}

/// Yumuşak zemin gölgesi: ağırlık merkezi `(cx, cy)`, yarıçaplar `(rx, ry)`, en koyu alfa `alpha` (0..=255).
/// Kenara doğru yumuşakça sönen elips; çıktı BGRA, önceden çarpılmış alfa (diğer çizimlerle aynı).
fn soft_shadow(out: &mut [u8], width: u32, height: u32, (cx, cy): (f32, f32), (rx, ry): (f32, f32), alpha: f32) {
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
            // Koyu mavimsi gri: siyahtan daha doğal.
            let (pr, pg, pb) = (28u32 * a / 255, 24 * a / 255, 40 * a / 255);
            let o = ((py as u32 * width + px as u32) * 4) as usize;
            let inv = 255 - a;
            out[o] = (pb + out[o] as u32 * inv / 255) as u8;
            out[o + 1] = (pg + out[o + 1] as u32 * inv / 255) as u8;
            out[o + 2] = (pr + out[o + 2] as u32 * inv / 255) as u8;
            out[o + 3] = (a + out[o + 3] as u32 * inv / 255) as u8;
        }
    }
}

/// Aynı sahne, ek olarak kedi ve objelerin altına yumuşak zemin gölgesi (`shadow_pct`: 0 kapalı, 100 en koyu).
pub fn render_scene_with(
    cats: &[&Cat],
    world: Option<&World>,
    width: u32,
    height: u32,
    scale: u32,
    ground_px: i32,
    opacity: u8,
    shadow_pct: u8,
) -> Vec<u8> {
    let mut out = vec![0u8; (width * height * 4) as usize];
    let scale = scale.max(1);
    use crate::objeler::Role;
    let objs: Vec<&Obj> = match world {
        Some(w) if w.visible => w.objs.iter().collect(),
        _ => Vec::new(),
    };
    if shadow_pct > 0 {
        let base = shadow_pct.min(100) as f32 * 0.8 * 255.0 / 100.0 * opacity as f32 / 100.0;
        let ws = scale as f32;
        for o in objs.iter().filter(|o| matches!(o.def().role, Role::Bed | Role::Box | Role::Scratch | Role::Food | Role::Water)) {
            let (ox, _, s) = obj_placement(o, scale, ground_px);
            let rx = o.def().frame_w as f32 * s * 0.5;
            let ry = (rx * 0.16).max(2.0 * ws * 0.5);
            let w = o.def().frame_w as f32 * s;
            soft_shadow(&mut out, width, height, (ox as f32 + w / 2.0, ground_px as f32 - ry * 0.55), (rx, ry), base * 0.8);
        }
        for i in draw_order(cats) {
            let c = cats[i];
            let Some(clip) = c.current_clip() else { continue };
            let s = draw_scale(c, scale);
            let lift = c.alt() * s;
            let fade = 1.0 / (1.0 + lift / (14.0 * ws));
            // Kare, kanat ya da kuyruk için geniş olabilir; gölge karakterin boyuna göre sınırlı kalır.
            let en = clip.frame_w.min(c.sit_w() * 5 / 4).max(1);
            let rx = (en as f32 * s * 0.30) * (0.6 + 0.4 * fade);
            let ry = (rx * 0.18).max(2.0 * ws * 0.5);
            soft_shadow(&mut out, width, height, (c.x * ws, ground_px as f32 - ry * 0.55), (rx, ry), base * fade);
        }
    }
    for o in objs.iter().filter(|o| o.def().role != Role::Butterfly) {
        draw_obj(&mut out, width, height, o, scale, ground_px, false);
        // Boş yatak bütün hâliyle kedilerin arkasında kalır; ön kenar yalnız yatan kediyi örter.
        if o.def().role == Role::Bed && !cats.iter().any(|c| on_bed(c, o, scale)) {
            draw_obj(&mut out, width, height, o, scale, ground_px, true);
        }
    }
    // Kelebek kedilerin yüzünü örtmesin diye arkalarında uçar.
    for o in objs.iter().filter(|o| o.def().role == Role::Butterfly) {
        draw_obj(&mut out, width, height, o, scale, ground_px, false);
    }
    for i in draw_order(cats) {
        let c = cats[i];
        let (Some(clip), Some((x0, y0, s))) = (c.current_clip(), placement(c, scale, ground_px)) else {
            continue;
        };
        let y0 = y0 - bed_rise(c, world, scale);
        let frame = c.frame_index().min(clip.frame_count - 1);
        if let Some((aci, gogus)) = c.tilt() {
            blit_tilted(&mut out, width, height, c, clip, frame, scale, ground_px, aci, gogus);
            continue;
        }
        blit(
            &mut out,
            width,
            height,
            (x0, y0),
            s,
            (clip.frame_w, clip.frame_h),
            (0, clip.frame_h),
            100,
            &|x, y| clip.pixel(frame, x, y),
        );
    }
    for o in objs.iter().filter(|o| o.def().role != Role::Butterfly) {
        if o.def().role == Role::Bed && !cats.iter().any(|c| on_bed(c, o, scale)) {
            continue;
        }
        draw_obj(&mut out, width, height, o, scale, ground_px, true);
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
