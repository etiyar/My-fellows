use kedi_core::objeler::{ball_image, World};
use kedi_core::settings::Settings;

#[test]
fn top_resmi_boyutla_buyur() {
    let a = ball_image(3.0, 1.0, kedi_core::objeler::BallLook::DURGUN).unwrap();
    let b = ball_image(3.0, 2.0, kedi_core::objeler::BallLook::DURGUN).unwrap();
    assert!(a.w > 0 && b.w >= a.w * 2 - 2);
    assert_eq!(a.bgra.len(), (a.w * a.h * 4) as usize);
    assert!(a.bgra.chunks(4).any(|p| p[3] == 255), "opak piksel olmali");
}

#[test]
fn ust_sinir_acik_objelerle_artar() {
    let mut s = Settings::default();
    s.ensure_objects();
    let mut w = World::new();
    w.sync(&s, true, 56.0, 900.0);
    let a = w.top_px(3.0);
    for o in s.objects.iter_mut() {
        if o.id == "kelebek" {
            o.enabled = true;
            o.lift = 200.0;
        }
    }
    w.sync(&s, true, 56.0, 900.0);
    assert!(w.top_px(3.0) > a);
    w.visible = false;
    assert_eq!(w.top_px(3.0), 0);
}

#[test]
fn kelebek_duzenlemede_durur() {
    let mut s = Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        if o.id == "kelebek" {
            o.enabled = true;
        }
    }
    let mut w = World::new();
    w.sync(&s, true, 56.0, 900.0);
    w.edit = true;
    w.update(10, 56.0, 900.0);
    let (x0, l0) = {
        let o = w.get("kelebek").unwrap();
        (o.x, o.lift)
    };
    for _ in 0..200 {
        w.update(50, 56.0, 900.0);
    }
    let o = w.get("kelebek").unwrap();
    assert_eq!((o.x, o.lift), (x0, l0));
}
