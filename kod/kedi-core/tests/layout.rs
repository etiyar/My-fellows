use kedi_core::layout::*;

#[test]
fn work_area_fallback_on_zero_size() {
    assert_eq!(normalize_work_area(0, 0, 0, 0), (0, 0, 1920, 1080));
    assert_eq!(normalize_work_area(100, 100, 90, 90), (0, 0, 1920, 1080));
    assert_eq!(normalize_work_area(0, 0, 2560, 1400), (0, 0, 2560, 1400));
    assert_eq!(normalize_work_area(-1920, 0, 0, 1040), (-1920, 0, 0, 1040));
}

#[test]
fn overlay_height_adds_margin() {
    assert_eq!(overlay_height(96, 3), 296);
    assert_eq!(overlay_height(88, 0), 96);
}

#[test]
fn hover_fires_once_after_hold() {
    let mut h = HoverTimer::new();
    assert!(!h.update(1000, true, 1200));
    assert!(h.update(300, true, 1200));
    assert!(!h.update(5000, true, 1200)); // aynı hover'da tekrar yok
    assert!(!h.update(50, false, 1200)); // ayrıldı, sıfırlandı
    assert!(!h.update(1000, true, 1200));
    assert!(h.update(300, true, 1200));
}
