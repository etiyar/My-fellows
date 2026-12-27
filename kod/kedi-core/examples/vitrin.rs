//! Tanıtım görsellerinin kareleri: `cargo run --release -p kedi-core --example vitrin -- <sahne> <cikti.bin>`.
//! Sahneler: tasima, av, yumak, ev, dost. Zemini ve imleci `kod/araclar/vitrin.py` çizer.
//! Dosya: genişlik, yükseklik (u32), sonra her kare: imleç x, y (f32, yoksa -1), önceden çarpılmış BGRA.
use kedi_core::ball::Ball;
use kedi_core::behavior::{update_all, Cat, CursorInfo};
use kedi_core::objeler::{ball_image, BallLook, World};
use kedi_core::pack::{Facing, Pack};
use kedi_core::rng::Rng;
use kedi_core::scene::render_scene_with;
use kedi_core::settings::Settings;
use kedi_core::temperament::{Params, Temperament};
use std::{io::Write, path::Path, sync::Arc};

const DT: u32 = 40;
const ZEMIN: i32 = 26;

fn kedi(ad: &str, x: f32, tohum: u64) -> Cat {
    let yol = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{ad}/paketler/temel"));
    Cat::new(ad, Arc::new(Pack::load(&yol).0), Params::from_temperament(&Temperament::dengeli()), Rng::new(tohum), x)
}

/// `t` saniyesinde imlecin yeri: (saniye, x, zeminden yükseklik) noktaları arasında yumuşak geçiş.
fn imlec(yol: &[(f32, f32, f32)], t: f32) -> (f32, f32) {
    let i = yol.iter().rposition(|p| p.0 <= t).unwrap_or(0);
    let (a, b) = (yol[i], yol[(i + 1).min(yol.len() - 1)]);
    let k = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
    let k = k * k * (3.0 - 2.0 * k);
    (a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sahne = a[1].as_str();
    let (w, h) = if sahne == "tasima" { (640u32, 240u32) } else { (320, 150) };
    let (lo, hi) = (46.0, w as f32 - 46.0);
    let mut f = std::fs::File::create(&a[2]).unwrap();
    f.write_all(&w.to_le_bytes()).unwrap();
    f.write_all(&h.to_le_bytes()).unwrap();
    let mut dunya = World::new();
    let mut top: Option<Ball> = None;
    let (mut kediler, saniye) = match sahne {
        "tasima" => (vec![kedi("hanim", 170.0, 3), kedi("refik", 400.0, 4)], 9.6),
        "av" => (vec![kedi("refik", 70.0, 4)], 7.0),
        "yumak" => (vec![kedi("refik", 80.0, 4)], 8.0),
        "ev" => (vec![kedi("hanim", 236.0, 3), kedi("refik", 80.0, 8)], 7.0),
        "dost" => (vec![kedi("hanim", 137.0, 3), kedi("refik", 183.0, 4)], 6.4),
        _ => panic!("bilinmeyen sahne"),
    };
    if sahne == "ev" {
        let mut s = Settings::default();
        s.ensure_objects();
        s.object_mut("yatak").unwrap().enabled = false;
        for (id, x) in [("mama", 274.0f32)] {
            let o = s.object_mut(id).unwrap();
            (o.enabled, o.x) = (true, (x - lo) / (hi - lo));
        }
        s.object_mut("su").unwrap().enabled = false;
        dunya.sync(&s, true, lo, hi);
        // Refik kıvrılıp uyusun: kayıttan önce yatması beklenir.
        kediler[1].request_action("sleep");
        for _ in 0..400 {
            let bilgi = dunya.infos();
            kediler[1].feed_objects(&bilgi);
            kediler[1].update(DT, lo, hi);
        }
    }
    let yol: &[(f32, f32, f32)] = match sahne {
        "tasima" => &[(0.0, 560.0, 150.0), (1.0, 402.0, 60.0), (1.5, 402.0, 60.0), (2.5, 400.0, 160.0), (3.0, 400.0, 160.0), (3.5, 300.0, 165.0), (3.9, 300.0, 165.0), (4.4, 440.0, 165.0), (4.8, 440.0, 165.0), (5.3, 350.0, 160.0), (5.9, 350.0, 160.0), (6.25, 440.0, 172.0), (7.2, 590.0, 150.0)],
        "av" => &[(0.0, 262.0, 60.0), (0.8, 240.0, 22.0), (1.4, 250.0, 30.0), (2.0, 236.0, 20.0), (2.8, 248.0, 26.0), (3.6, 238.0, 20.0), (4.4, 246.0, 24.0), (4.9, 290.0, 84.0)],
        "yumak" => &[(0.0, 230.0, 96.0), (0.9, 196.0, 80.0), (1.3, 270.0, 110.0)],
        _ => &[],
    };
    for i in 0..(saniye * 1000.0) as u32 / DT {
        let t = i as f32 * DT as f32 / 1000.0;
        let el = (!yol.is_empty()).then(|| imlec(yol, t));
        let an = |s: f32| (t - s).abs() < DT as f32 / 2000.0;
        match sahne {
            "tasima" => {
                let (x, y) = el.unwrap();
                if an(1.2) {
                    kediler[1].grab(x, y);
                }
                kediler[1].drag_to(x, y);
                if an(6.2) {
                    kediler[1].let_go();
                }
            }
            "av" => {
                let (x, y) = el.unwrap();
                kediler[0].feed_cursor(Some(CursorInfo { x, above: y, moved: true }));
                if an(0.8) {
                    kediler[0].request_action("hunt");
                }
            }
            "yumak" => {
                let (x, y) = el.unwrap();
                if i == 0 {
                    let mut b = Ball::new(x);
                    b.set_radius(kedi_core::objeler::ball_radius(1.5).unwrap());
                    top = Some(b);
                }
                let b = top.as_mut().unwrap();
                if t < 1.0 {
                    b.hold(x, y - 8.0, DT);
                } else if an(1.0) {
                    b.release();
                }
                b.update(DT, 14.0, w as f32 - 14.0);
                kediler[0].feed_ball(Some(b.info()), true);
                if an(1.8) {
                    kediler[0].request_action("ball");
                }
            }
            "ev" => {
                dunya.update(DT, lo, hi);
                let bilgi = dunya.infos();
                kediler.iter_mut().for_each(|c| c.feed_objects(&bilgi));
                if an(0.4) {
                    kediler[0].request_action("eat");
                }
            }
            _ => {
                let cift = |k: &mut Vec<Cat>, ad: &str| {
                    k[0].start_pair(ad, Facing::Right);
                    k[1].start_pair(ad, Facing::Left);
                };
                if an(0.4) {
                    cift(&mut kediler, "pair_greet");
                }
                if an(3.0) {
                    cift(&mut kediler, "pair_groom");
                }
            }
        }
        update_all(&mut kediler, DT, lo, hi);
        if let (Some(b), Some(v)) = (top.as_mut(), kediler[0].take_kick()) {
            b.kick(v, v.abs());
        }
        let _ = kediler[0].take_object_events();
        let sira: Vec<&Cat> = kediler.iter().collect();
        let mut kare = render_scene_with(&sira, Some(&dunya), w, h, 1.0, h as i32 - ZEMIN, 100, 30);
        if let Some(b) = &top {
            if let Some(g) = ball_image(1.0, 1.5, BallLook::of(b)) {
                yumak_bas(&mut kare, w, h, &g, b);
            }
        }
        if i % 25 == 0 {
            eprintln!("{t:.1} {}", kediler.iter().map(|c| format!("{}@{:.0}", c.clip_name(), c.x)).collect::<Vec<_>>().join(" "));
        }
        let (ex, ey) = el.unwrap_or((-1.0, -1.0));
        f.write_all(&ex.to_le_bytes()).unwrap();
        f.write_all(&ey.to_le_bytes()).unwrap();
        f.write_all(&kare).unwrap();
    }
}

/// Yumağı kareye bindirir (gövde yatayda ortada, alt kenar yerde).
fn yumak_bas(kare: &mut [u8], w: u32, h: u32, g: &kedi_core::objeler::BallImage, b: &Ball) {
    let (x0, y0) = (b.x().round() as i32 - g.w / 2, h as i32 - ZEMIN - b.h().round() as i32 - g.h);
    for y in 0..g.h {
        for x in 0..g.w {
            let (px, py) = (x0 + x, y0 + y);
            let s = ((y * g.w + x) * 4) as usize;
            if g.bgra[s + 3] > 0 && px >= 0 && py >= 0 && px < w as i32 && py < h as i32 {
                let o = ((py as u32 * w + px as u32) * 4) as usize;
                kare[o..o + 4].copy_from_slice(&g.bgra[s..s + 4]);
            }
        }
    }
}
