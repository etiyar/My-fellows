use kedi_core::behavior::Cat;
use kedi_core::modlar::{Context, Mode};
use kedi_core::pack::{Clip, Facing, Pack};
use kedi_core::rng::Rng;
use kedi_core::settings::{FlightArea, Settings};
use kedi_core::temperament::{Params, Temperament};
use kedi_core::uygula::{apply, max_alt, overlay_h};
use std::sync::Arc;

fn cat(name: &str, h: u32) -> Cat {
    let mut p = Pack::default();
    p.clips.insert(
        "sit_breath".into(),
        Clip {
            name: "sit_breath".into(),
            frame_w: 16,
            frame_h: h,
            frame_count: 2,
            ground_y: h - 2,
            frame_ms: 100,
            looped: true,
            facing: Facing::None,
            ground_speed: None,
            grip: None,
            frame_durations: Vec::new(),
            mouth: Vec::new(),
            contact: None,
            order: Vec::new(),
            scene: None,
            rgba: vec![255; (16 * 2 * h * 4) as usize],
        },
    );
    Cat::new(name, Arc::new(p), Params::from_temperament(&Temperament::dengeli()), Rng::new(1), 300.0)
}

fn ctx() -> Context {
    Context { minute: 600, weekday: 1, app: None }
}

#[test]
fn alan_secenekleri_yuksekligi_siniflar() {
    assert_eq!(max_alt(FlightArea::Ground, 100, 120, 3.0, 1000), 0.0);
    assert_eq!(max_alt(FlightArea::Low, 100, 120, 3.0, 1000), 200.0);
    assert!((max_alt(FlightArea::Half, 100, 120, 2.0, 1000) - 250.0).abs() < 0.01);
    // Full: tuval ve payı düşer, sprite pikseline çevrilir.
    assert!((max_alt(FlightArea::Full, 100, 120, 2.0, 1000) - (1000.0 - 240.0 - 8.0) / 2.0).abs() < 0.01);
    assert_eq!(max_alt(FlightArea::Full, 100, 120, 4.0, 100), 0.0, "ekrana sığmayan negatif olmaz");
}

#[test]
fn mod_boyut_oranini_ve_bayraklari_uygular() {
    let mut s = Settings::default();
    s.scale = 3;
    s.cat_mut("a").size = Some(40);
    let mut cats = vec![cat("a", 64), cat("b", 64)];
    let eff = s.effective(&ctx());
    apply(&mut cats, &s, &eff, 1000);
    assert!((cats[0].size_ratio() - 40.0 / 10.0 / 3.0).abs() < 1e-4);
    assert!((cats[1].size_ratio() - 1.0).abs() < 1e-4, "kendi boyutu yoksa genel ölçek");
    // İş odağı yalnız kaçar, boyut aynı kalır. Küçülme ayrı bir mod seçeneğidir.
    s.mode = Some("İş odağı".into());
    let eff = s.effective(&ctx());
    apply(&mut cats, &s, &eff, 1000);
    assert!((cats[0].size_ratio() - 40.0 / 10.0 / 3.0).abs() < 1e-4);
    let mut small = Mode::named("Küçük");
    small.size_pct = 50;
    s.modes.push(small);
    s.mode = Some("Küçük".into());
    let eff = s.effective(&ctx());
    apply(&mut cats, &s, &eff, 1000);
    assert!(cats[0].size_ratio() < 40.0 / 10.0 / 3.0);
    let _ = Mode::default;
}

#[test]
fn overlay_yuksekligi_ucus_payi_ve_ofseti_icerir_ve_ekrani_asmaz() {
    let mut s = Settings::default();
    s.scale = 2;
    let mut cats = vec![cat("a", 100)];
    let eff = s.effective(&ctx());
    apply(&mut cats, &s, &eff, 1000);
    let ground = overlay_h(&cats, &s, &eff, 1000);
    assert!(ground >= 100 * 2 + 8);
    s.cat_mut("a").area = FlightArea::Half;
    apply(&mut cats, &s, &eff, 1000);
    let half = overlay_h(&cats, &s, &eff, 1000);
    assert!(half > ground);
    s.ground_offset = 30;
    assert!(overlay_h(&cats, &s, &eff, 1000) >= half.min(1000) || half == 1000);
    s.cat_mut("a").area = FlightArea::Full;
    apply(&mut cats, &s, &eff, 1000);
    assert!(overlay_h(&cats, &s, &eff, 1000) <= 1000);
}
