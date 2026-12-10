use kedi_core::panel::{Panel, PanelEvent};
use kedi_core::settings::{Frequency, Profile, Settings};

fn keys() -> Vec<String> {
    vec!["hanim".to_string(), "refik".to_string()]
}
fn names() -> Vec<String> {
    vec!["Hanım".to_string(), "Refik".to_string()]
}
fn panel() -> Panel {
    Panel::new(&Settings::default(), &keys(), &names(), false)
}

/// Her etkileşimli parçanın merkezini bulmak için tarama: etiket konumları bilinmediğinden
/// panelin kendi hit-test'ini küçük adımlarla tarar ve tıklanabilir bölgeleri sayar.
fn click(p: &mut Panel, x: i32, y: i32) -> Vec<PanelEvent> {
    p.mouse_move(x, y);
    let mut ev = p.mouse_down(x, y);
    ev.extend(p.mouse_up(x, y));
    ev
}

fn find_events(p: &mut Panel, want: impl Fn(&PanelEvent) -> bool) -> Option<(i32, i32)> {
    let (w, h) = p.size();
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut q = Panel::new(&Settings::default(), &keys(), &names(), false);
            let ev = click(&mut q, x, y);
            if ev.iter().any(&want) {
                let _ = p;
                return Some((x, y));
            }
        }
    }
    None
}

#[test]
fn panel_has_a_sensible_size_and_renders_all_pixels() {
    let mut p = panel();
    let (w, h) = p.size();
    assert!((380..=520).contains(&w), "{w}");
    assert!((200..=330).contains(&h), "{h}");
    let buf = p.render().to_vec();
    assert_eq!(buf.len(), (w * h * 4) as usize);
    assert!(buf.chunks(4).all(|px| px[3] == 255), "saydam piksel var");
}

#[test]
fn clicking_every_kind_of_control_gives_the_right_event() {
    let mut p = panel();
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Scale(3))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Scale(4))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::MousePlay(Frequency::Often))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::MousePlay(Frequency::Off))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Profile(0, Profile::Tembel))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Profile(1, Profile::Hareketli))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Action(0, "run", _))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Action(1, "sleep", _))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Autostart(true))).is_some());
    assert!(find_events(&mut p, |e| matches!(e, PanelEvent::Trait(1, 5, _))).is_some());
}

#[test]
fn checkbox_toggles_each_click_and_reports_the_new_state() {
    let mut p = panel();
    let (x, y) = find_events(&mut p, |e| matches!(e, PanelEvent::Action(0, "stretch", _))).unwrap();
    // Varsayılan ayarda tüm eylemler açık: ilk tık kapatır, ikincisi açar.
    let a = click(&mut p, x, y);
    assert_eq!(a, vec![PanelEvent::Action(0, "stretch", false)]);
    let b = click(&mut p, x, y);
    assert_eq!(b, vec![PanelEvent::Action(0, "stretch", true)]);
}

#[test]
fn slider_drag_follows_the_mouse_and_makes_the_profile_custom() {
    let mut p = panel();
    let (x, y) = find_events(&mut p, |e| matches!(e, PanelEvent::Trait(0, 0, _))).unwrap();
    // Sürgünün satırında sola ve sağa sürükle.
    let mut vals = vec![];
    for e in p.mouse_down(x, y) {
        if let PanelEvent::Trait(0, 0, v) = e {
            vals.push(v);
        }
    }
    for dx in [20, 40, 60] {
        for e in p.mouse_move(x + dx, y) {
            if let PanelEvent::Trait(0, 0, v) = e {
                vals.push(v);
            }
        }
    }
    p.mouse_up(x + 60, y);
    assert!(vals.len() >= 2, "{vals:?}");
    assert!(vals.windows(2).all(|w| w[0] <= w[1]), "{vals:?}");
    assert!(vals.last().unwrap() > vals.first().unwrap());
    // Sürgüyü çok sağa çekince 100, çok sola çekince 0 olur (pencere dışına taşsa da).
    let mut seen = vec![];
    for e in p.mouse_down(x + 30, y) {
        if let PanelEvent::Trait(_, _, v) = e {
            seen.push(v);
        }
    }
    for mx in [900, -50] {
        for e in p.mouse_move(mx, y) {
            if let PanelEvent::Trait(_, _, v) = e {
                seen.push(v);
            }
        }
    }
    p.mouse_up(-50, y);
    assert!(seen.contains(&100), "{seen:?}");
    assert_eq!(*seen.last().unwrap(), 0, "{seen:?}");
}

#[test]
fn releasing_the_mouse_elsewhere_cancels_the_click() {
    let mut p = panel();
    let (x, y) = find_events(&mut p, |e| matches!(e, PanelEvent::Scale(4))).unwrap();
    p.mouse_move(x, y);
    assert!(p.mouse_down(x, y).is_empty(), "tık fare bırakılınca olmalı");
    assert!(p.mouse_up(1, 1).is_empty());
}

#[test]
fn leaving_the_window_clears_hover_and_pressed() {
    let mut p = panel();
    let (x, y) = find_events(&mut p, |e| matches!(e, PanelEvent::Scale(4))).unwrap();
    p.mouse_move(x, y);
    p.mouse_down(x, y);
    p.mouse_leave();
    assert!(p.mouse_up(x, y).is_empty());
}

#[test]
fn sync_follows_the_settings_and_marks_the_panel_dirty() {
    let mut p = panel();
    p.take_dirty();
    let mut s = Settings::default();
    s.cat_mut("hanim").set_trait(2, 90);
    s.cat_mut("refik").actions.set("run", false);
    p.sync(&s, true);
    assert!(p.take_dirty());
    assert!(!p.take_dirty());
    // Özel profil: hazır profil düğmelerinden hiçbiri seçili değil, çizim hata vermeden yenilenir.
    let _ = p.render();
}

#[test]
fn panel_with_one_cat_is_narrower() {
    let one = Panel::new(&Settings::default(), &keys()[..1], &names()[..1], false);
    let two = panel();
    assert!(one.size().0 < two.size().0);
}

#[test]
fn hover_and_press_change_the_picture() {
    let mut p = panel();
    let (x, y) = find_events(&mut p, |e| matches!(e, PanelEvent::Scale(4))).unwrap();
    let base = p.render().to_vec();
    p.mouse_move(x, y);
    let hovered = p.render().to_vec();
    assert_ne!(base, hovered);
    p.mouse_down(x, y);
    let pressed = p.render().to_vec();
    assert_ne!(hovered, pressed);
}

/// Görmek için: KEDI_PANEL_PNG=/yol/panel.png cargo test -p kedi-core --test panel
#[test]
fn panel_preview_png() {
    let Ok(path) = std::env::var("KEDI_PANEL_PNG") else {
        return;
    };
    let mut s = Settings::default();
    s.cat_mut("refik").set_trait(5, 80);
    s.cat_mut("hanim").actions.set("roll", false);
    let mut p = Panel::new(&s, &keys(), &names(), true);
    let (w, h) = p.size();
    p.mouse_move(w / 2, 14);
    let buf = p.render().to_vec();
    let sc = 3usize;
    let (w, h) = (w as usize, h as usize);
    let mut rgb = vec![0u8; w * sc * h * sc * 3];
    for y in 0..h * sc {
        for x in 0..w * sc {
            let s = ((y / sc) * w + x / sc) * 4;
            let d = (y * w * sc + x) * 3;
            rgb[d] = buf[s + 2];
            rgb[d + 1] = buf[s + 1];
            rgb[d + 2] = buf[s];
        }
    }
    image::save_buffer(path, &rgb, (w * sc) as u32, (h * sc) as u32, image::ColorType::Rgb8).unwrap();
}

#[test]
fn panel_icons_follow_each_pets_own_colours() {
    use kedi_core::pet::IconStyle;
    let mut p = panel();
    p.set_icons(&[
        IconStyle { body: (10, 200, 30), mark: (250, 0, 0), marks: vec![(2, 2)] },
        IconStyle { body: (30, 10, 200), mark: (0, 0, 0), marks: vec![] },
    ]);
    let (w, _h) = p.size();
    let buf = p.render().to_vec();
    let has = |b: u8, g: u8, r: u8| buf.chunks(4).any(|px| px[0] == b && px[1] == g && px[2] == r);
    assert!(has(30, 200, 10), "ilk simgenin yüz rengi (BGRA) yok");
    assert!(has(200, 10, 30), "ikinci simgenin yüz rengi yok");
    assert!(has(0, 0, 250), "ilk simgenin leke rengi yok");
    assert!(w > 0);
}

#[test]
fn panel_without_icons_uses_neutral_default() {
    let mut p = panel();
    let buf = p.render().to_vec();
    // Varsayılan yüz rengi (200,196,190) BGRA = 190,196,200
    assert!(buf.chunks(4).any(|px| px[0] == 190 && px[1] == 196 && px[2] == 200));
}

#[test]
fn panel_can_switch_a_pet_off_and_on_and_reflects_saved_state() {
    let mut s = Settings::default();
    s.cat_mut("refik").enabled = false;
    let mut p = Panel::new(&s, &keys(), &names(), false);
    // Panel kaydedilmis durumu gosterir: hanim acik, refik kapali. Ilk "Masaustunde" tiklamasi hanim'i kapatir.
    let (w, h) = p.size();
    let mut found = Vec::new();
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut q = Panel::new(&s, &keys(), &names(), false);
            for e in click(&mut q, x, y) {
                if let PanelEvent::Enabled(i, on) = e {
                    found.push((i, on));
                }
            }
        }
    }
    assert!(found.contains(&(0, false)), "hanim acikti, tiklayinca kapanir: {found:?}");
    assert!(found.contains(&(1, true)), "refik kapaliydi, tiklayinca acilir: {found:?}");
    // sync ile disaridan degisen ayar panele yansir
    s.cat_mut("refik").enabled = true;
    p.sync(&s, false);
    assert!(p.take_dirty());
}


#[test]
fn panel_draws_a_pet_thumbnail_in_the_card_and_fades_it_when_the_pet_is_off() {
    use kedi_core::pet::Thumb;
    let t = Thumb { w: 10, h: 10, rgba: [255u8, 0, 0, 255].repeat(100) };
    let mut on = Panel::new(&Settings::default(), &keys(), &names(), false);
    let plain = on.render().to_vec();
    on.set_thumbs(&[Some(t.clone()), None]);
    let with = on.render().to_vec();
    assert_ne!(plain, with, "onizleme cizilir");
    let reds = |b: &[u8]| b.chunks(4).filter(|p| p[2] == 255 && p[1] == 0 && p[0] == 0).count();
    assert_eq!(reds(&with), 100, "tam renkli");
    let mut s = Settings::default();
    s.cat_mut("hanim").enabled = false;
    let mut off = Panel::new(&s, &keys(), &names(), false);
    off.set_thumbs(&[Some(t), None]);
    assert_eq!(reds(off.render()), 0, "kapali hayvanin onizlemesi soluk");
}

#[test]
fn add_character_button_emits_an_event_and_fits_in_the_panel() {
    let mut p = panel();
    let (w, h) = p.size();
    let hit = find_events(&mut p, |e| matches!(e, PanelEvent::AddCharacter)).expect("Karakter ekle düğmesi yok");
    assert!(hit.0 < w && hit.1 < h);
}

#[test]
fn remove_needs_two_clicks_and_export_is_one() {
    let (w, h) = panel().size();
    let hit_ex = find_events(&mut panel(), |e| matches!(e, PanelEvent::Export(0))).expect("Dışa aktar yok");
    assert!(hit_ex.0 < w && hit_ex.1 < h);
    // Kaldır: ilk tık olay vermez, ikinci tık verir. Başka yere tıklamak onayı iptal eder.
    let mut p = panel();
    let mut found = None;
    'a: for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut q = panel();
            click(&mut q, x, y);
            if click(&mut q, x, y).iter().any(|e| matches!(e, PanelEvent::Remove(0))) {
                found = Some((x, y));
                break 'a;
            }
        }
    }
    let (x, y) = found.expect("Kaldır iki tıkta çalışmıyor");
    assert!(click(&mut p, x, y).iter().all(|e| !matches!(e, PanelEvent::Remove(_))));
    let sc = find_events(&mut panel(), |e| matches!(e, PanelEvent::Scale(_))).unwrap();
    click(&mut p, sc.0, sc.1);
    assert!(click(&mut p, x, y).iter().all(|e| !matches!(e, PanelEvent::Remove(_))));
}
