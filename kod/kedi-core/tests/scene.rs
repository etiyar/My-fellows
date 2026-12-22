use kedi_core::behavior::Cat;
use kedi_core::pack::{Clip, Facing, Pack};
use kedi_core::rng::Rng;
use kedi_core::scene::{hit_test, render, render_key};
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

/// Tek karelik klip: yalnızca (px,py) opak, renk (r,g,b).
fn one_pixel_clip(w: u32, h: u32, ground_y: u32, px: u32, py: u32, rgb: [u8; 3]) -> Clip {
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let o = ((py * w + px) * 4) as usize;
    rgba[o..o + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    Clip {
        name: "sit_breath".into(),
        frame_w: w,
        frame_h: h,
        frame_count: 1,
        ground_y,
        frame_ms: 500,
        looped: true,
        facing: Facing::None,
        ground_speed: None,
        grip: None,
        frame_durations: Vec::new(),
        rgba,
    }
}

fn cat_with(clip: Clip, x: f32, seed: u64) -> Cat {
    let mut p = Pack::default();
    p.clips.insert("sit_breath".into(), clip);
    Cat::new(
        "t",
        Arc::new(p),
        Params::from_temperament(&Temperament::sakin_nazli()),
        Rng::new(seed),
        x,
    )
}

fn px(buf: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let o = ((y * w + x) * 4) as usize;
    [buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]
}

#[test]
fn scale_is_integer_nearest() {
    let c = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [200, 100, 50]), 4.0, 1);
    let buf = render(&[&c], 60, 60, 3, 40);
    // kaynak (3,2): x0=0, y0=40-6*3=22 -> hedef x 9..12, y 28..31
    for y in 28..31 {
        for x in 9..12 {
            assert_eq!(px(&buf, 60, x, y), [50, 100, 200, 255]);
        }
    }
    assert_eq!(px(&buf, 60, 12, 28)[3], 0);
    assert_eq!(px(&buf, 60, 8, 28)[3], 0);
}

#[test]
fn later_mover_is_in_front() {
    let mut a = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [255, 0, 0]), 4.0, 1);
    let mut b = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [0, 255, 0]), 4.0, 2);
    // last_moved_ms alanı herkese açık: b daha yakın zamanda hareket etti
    a.last_moved_ms = 10;
    b.last_moved_ms = 500;
    let buf = render(&[&a, &b], 40, 40, 1, 20);
    let y = 20 - 6 + 2;
    assert_eq!(px(&buf, 40, 3, y as u32), [0, 255, 0, 255]);
    let buf2 = render(&[&b, &a], 40, 40, 1, 20);
    assert_eq!(px(&buf2, 40, 3, y as u32), [0, 255, 0, 255]);
}

#[test]
fn hit_test_ignores_transparent() {
    let c = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [1, 2, 3]), 4.0, 1);
    // 2x ölçek: kaynak (3,2) -> hedef x 6..8, y (30-12)+4=22..24
    assert_eq!(hit_test(&[&c], 2, 30, 7, 23), Some(0));
    assert_eq!(hit_test(&[&c], 2, 30, 0, 0), None);
    assert_eq!(hit_test(&[&c], 2, 30, 9, 23), None);
    assert_eq!(hit_test(&[&c], 2, 30, -5, 23), None);
}

#[test]
fn ground_alignment_with_different_canvases() {
    let a = cat_with(one_pixel_clip(8, 8, 6, 0, 6, [9, 9, 9]), 4.0, 1);
    let b = cat_with(one_pixel_clip(10, 12, 10, 0, 10, [9, 9, 9]), 30.0, 2);
    let buf = render(&[&a, &b], 80, 40, 1, 25);
    // ground_y satırı her iki kedide de ground_px satırına düşer
    assert_eq!(px(&buf, 80, 0, 25)[3], 255);
    assert_eq!(px(&buf, 80, 25, 25)[3], 255);
}

#[test]
fn render_clips_offscreen_without_panic() {
    let c = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [1, 2, 3]), -100.0, 1);
    let _ = render(&[&c], 20, 20, 4, 15);
}

#[test]
fn inactive_cat_is_neither_drawn_nor_hit() {
    let mut c = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [200, 100, 50]), 4.0, 1);
    let on = render(&[&c], 60, 60, 3, 40);
    assert!(on.iter().any(|&b| b != 0));
    assert_eq!(hit_test(&[&c], 3, 40, 10, 29), Some(0));
    c.set_active(false);
    let off = render(&[&c], 60, 60, 3, 40);
    assert!(off.iter().all(|&b| b == 0), "kapali hayvan cizilmez");
    assert_eq!(hit_test(&[&c], 3, 40, 10, 29), None);
}

#[test]
fn render_key_is_stable_until_the_picture_changes() {
    let mut c = cat_with(one_pixel_clip(8, 8, 6, 3, 2, [200, 100, 50]), 4.0, 1);
    let k0 = render_key(&[&c], 60, 60, 3, 40);
    assert_eq!(k0, render_key(&[&c], 60, 60, 3, 40));
    // ölçek, tuval ya da zemin değişince değişir
    assert_ne!(k0, render_key(&[&c], 60, 60, 4, 40));
    assert_ne!(k0, render_key(&[&c], 61, 60, 3, 40));
    assert_ne!(k0, render_key(&[&c], 60, 60, 3, 41));
    // kedi kayınca değişir
    c.x += 5.0;
    assert_ne!(k0, render_key(&[&c], 60, 60, 3, 40));
    // kapalı kedi sahnede yoksa anahtar boş sahneyle aynıdır
    let mut cs = kedi_core::settings::CatSettings::for_profile(kedi_core::settings::Profile::Dengeli);
    cs.enabled = false;
    c.apply_settings(&cs);
    assert_eq!(render_key(&[&c], 60, 60, 3, 40), render_key(&[], 60, 60, 3, 40));
}
