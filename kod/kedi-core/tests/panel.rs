use kedi_core::font::glyph;
use kedi_core::modlar::{Mode, Rule, When, ALL_DAYS};
use kedi_core::panel::{CatInfo, Panel, PanelEvent, Tab};
use kedi_core::settings::{FlightArea, Frequency, Profile, Settings};

fn cats() -> Vec<CatInfo> {
    vec![
        CatInfo { key: "hanim".into(), name: "Hanım".into(), ..Default::default() },
        CatInfo { key: "ejderya".into(), name: "Ejderya".into(), can_fly: true, can_flap: true, can_fire: true },
    ]
}
fn panel() -> Panel {
    Panel::new(&Settings::default(), &cats(), false)
}

/// Kimliği `id` olan parçanın merkezini bulur (gerekirse kaydırarak).
fn find(p: &mut Panel, id: &str) -> Option<(i32, i32)> {
    p.scroll(-100_000);
    for _ in 0..40 {
        if let Some(c) = p.controls().into_iter().find(|c| c.id == id) {
            return Some((c.x + c.w / 2, c.y + c.h / 2));
        }
        let before = p.scroll_pos().0;
        p.scroll(40);
        if p.scroll_pos().0 == before {
            break;
        }
    }
    None
}

fn click_at(p: &mut Panel, x: i32, y: i32) -> Vec<PanelEvent> {
    p.mouse_move(x, y);
    let mut ev = p.mouse_down(x, y);
    ev.extend(p.mouse_up(x, y));
    ev
}

fn click(p: &mut Panel, id: &str) -> Vec<PanelEvent> {
    let (x, y) = find(p, id).unwrap_or_else(|| panic!("{id} yok"));
    click_at(p, x, y)
}

#[test]
fn panel_has_fixed_size_and_renders_all_pixels() {
    let mut p = panel();
    let (w, h) = p.size();
    assert_eq!((w, h), (340, 344));
    let buf = p.render().to_vec();
    assert_eq!(buf.len(), (w * h * 4) as usize);
    assert!(buf.chunks(4).all(|px| px[3] == 255));
    // Tek karakterle de aynı boyut.
    assert_eq!(Panel::new(&Settings::default(), &cats()[..1], false).size(), (w, h));
}

#[test]
fn tabs_switch_content_and_reset_scroll() {
    let mut p = panel();
    assert_eq!(p.tab(), Tab::Karakterler);
    assert!(find(&mut p, "Size(0, 15)").is_some());
    assert!(find(&mut p, "Autostart").is_none());
    click(&mut p, "Tab(Genel)");
    assert_eq!(p.tab(), Tab::Genel);
    assert!(find(&mut p, "Autostart").is_some());
    assert!(find(&mut p, "Size(0, 15)").is_none());
    click(&mut p, "Tab(Davranis)");
    p.scroll(30);
    assert!(p.scroll_pos().0 > 0);
    click(&mut p, "Tab(Gorunum)");
    assert_eq!(p.scroll_pos().0, 0);
    assert!(find(&mut p, "Opacity(50)").is_some());
}

#[test]
fn scroll_is_clamped_and_changes_the_picture() {
    let mut p = panel();
    p.set_tab(Tab::Davranis);
    let (_, max) = p.scroll_pos();
    assert!(max > 0);
    let top = p.render().to_vec();
    p.scroll(-50);
    assert_eq!(p.scroll_pos().0, 0);
    p.scroll(1_000_000);
    assert_eq!(p.scroll_pos().0, max);
    assert_ne!(top, p.render().to_vec());
    // Kaydırma çubuğunu sürüklemek de kaydırır.
    p.scroll(-1_000_000);
    p.mouse_down(336, 150);
    p.mouse_move(336, 330);
    p.mouse_up(336, 330);
    assert!(p.scroll_pos().0 > 0);
}

#[test]
fn size_chip_emits_size_event_and_highlights() {
    let mut p = panel();
    assert_eq!(click(&mut p, "Size(1, 15)"), vec![PanelEvent::Size(1, 15)]);
    assert_eq!(click(&mut p, "Size(0, 60)"), vec![PanelEvent::Size(0, 60)]);
}

#[test]
fn area_chips_only_for_flyers() {
    let mut p = panel();
    assert!(find(&mut p, "Area(1, Half)").is_some());
    assert!(find(&mut p, "Area(0, Half)").is_none());
    assert_eq!(click(&mut p, "Area(1, Full)"), vec![PanelEvent::Area(1, FlightArea::Full)]);
}

#[test]
fn behaviour_tab_shows_extra_actions_only_when_available() {
    let mut p = panel();
    p.set_tab(Tab::Davranis);
    assert!(find(&mut p, "Action(0, \"walk\")").is_some());
    assert!(find(&mut p, "Action(0, \"fly\")").is_none());
    assert!(find(&mut p, "Action(1, \"fire\")").is_some());
    assert!(find(&mut p, "Action(1, \"flap\")").is_some());
    assert_eq!(click(&mut p, "Action(0, \"run\")"), vec![PanelEvent::Action(0, "run", false)]);
    assert_eq!(click(&mut p, "Action(0, \"run\")"), vec![PanelEvent::Action(0, "run", true)]);
    assert_eq!(click(&mut p, "Profile(0, Tembel)"), vec![PanelEvent::Profile(0, Profile::Tembel)]);
    assert_eq!(click(&mut p, "Mouse(Often)"), vec![PanelEvent::MousePlay(Frequency::Often)]);
    assert_eq!(click(&mut p, "Ball(Off)"), vec![PanelEvent::BallPlay(Frequency::Off)]);
}

#[test]
fn slider_drag_follows_the_mouse() {
    let mut p = panel();
    p.set_tab(Tab::Davranis);
    let (x, y) = find(&mut p, "Slider(0, 0)").unwrap();
    let mut vals = vec![];
    let grab = |evs: Vec<PanelEvent>, vals: &mut Vec<u8>| {
        for e in evs {
            if let PanelEvent::Trait(0, 0, v) = e {
                vals.push(v);
            }
        }
    };
    grab(p.mouse_down(x - 40, y), &mut vals);
    for dx in [-20, 0, 40, 900] {
        grab(p.mouse_move(x + dx, y), &mut vals);
    }
    p.mouse_up(x, y);
    assert!(vals.windows(2).all(|w| w[0] <= w[1]), "{vals:?}");
    assert_eq!(*vals.last().unwrap(), 100);
}

#[test]
fn look_tab_opacity_and_ground_offset() {
    let mut p = panel();
    p.set_tab(Tab::Gorunum);
    assert_eq!(click(&mut p, "Opacity(60)"), vec![PanelEvent::Opacity(60)]);
    assert_eq!(click(&mut p, "GroundStep(5)"), vec![PanelEvent::GroundOffset(5)]);
    assert_eq!(click(&mut p, "GroundStep(-5)"), vec![PanelEvent::GroundOffset(0)]);
    let mut s = Settings::default();
    s.ground_offset = 60;
    p.sync(&s, false);
    assert!(click(&mut p, "GroundStep(5)").is_empty(), "sınırda olay yok");
}

#[test]
fn general_tab_has_autostart() {
    let mut p = panel();
    p.set_tab(Tab::Genel);
    assert_eq!(click(&mut p, "Autostart"), vec![PanelEvent::Autostart(true)]);
    assert_eq!(click(&mut p, "Autostart"), vec![PanelEvent::Autostart(false)]);
}

#[test]
fn remove_needs_two_clicks_and_card_disappears_at_once() {
    let mut p = panel();
    assert!(click(&mut p, "Remove(0)").is_empty());
    // Başka yere tıklamak onayı iptal eder.
    click(&mut p, "Size(0, 20)");
    assert!(click(&mut p, "Remove(0)").is_empty());
    assert_eq!(click(&mut p, "Remove(0)"), vec![PanelEvent::Remove(0)]);
    // Kart hemen kayboldu; eski sıra artık Ejderya'ya ait ve onay istiyor.
    assert!(find(&mut p, "Remove(1)").is_none());
    assert!(click(&mut p, "Remove(0)").is_empty());
    assert!(p.labels().iter().any(|l| l == "Emin misin?"));
}

#[test]
fn set_cats_rebuilds_without_stale_cards() {
    let mut p = panel();
    p.set_icons(&[Default::default(), Default::default()]);
    p.set_cats(&cats()[1..]);
    assert!(find(&mut p, "Remove(0)").is_some());
    assert!(find(&mut p, "Remove(1)").is_none());
    assert!(!p.labels().iter().any(|l| l == "Hanım"));
    assert!(p.labels().iter().any(|l| l == "Ejderya"));
    // Ejderya şimdi 0 numara: uçuş alanı düğmesi 0 için.
    assert!(find(&mut p, "Area(0, Half)").is_some());
    p.set_cats(&[]);
    let _ = p.render();
}

#[test]
fn removed_list_restore_and_add_character() {
    let mut p = panel();
    p.set_removed(vec!["Refik".into()]);
    assert!(p.labels().iter().any(|l| l == "Refik"));
    assert_eq!(click(&mut p, "Restore(\"Refik\")"), vec![PanelEvent::Restore("Refik".into())]);
    assert!(!p.labels().iter().any(|l| l == "Refik"));
    assert_eq!(click(&mut p, "AddCharacter"), vec![PanelEvent::AddCharacter]);
    assert_eq!(click(&mut p, "Export(1)"), vec![PanelEvent::Export(1)]);
}

#[test]
fn header_shows_active_mode_and_quick_chips_work_on_every_tab() {
    let mut p = panel();
    p.set_active_mode("İş odağı");
    assert!(p.labels().iter().any(|l| l == "Şu an: İş odağı"));
    for t in Tab::ALL {
        p.set_tab(t);
        assert_eq!(click(&mut p, "QuickMode(Some(\"Uyku\"))"), vec![PanelEvent::ModeSelect(Some("Uyku".into()))]);
        assert_eq!(click(&mut p, "QuickMode(None)"), vec![PanelEvent::ModeSelect(None)]);
    }
}

#[test]
fn modes_tab_edits_adds_and_deletes_modes() {
    let mut p = panel();
    p.set_tab(Tab::Modlar);
    assert_eq!(click(&mut p, "ModeChoose(Some(\"Sessiz\"))"), vec![PanelEvent::ModeSelect(Some("Sessiz".into()))]);
    // Seçilen mod düzenlenen mod olur.
    let ev = click(&mut p, "ModeFlag(1)");
    match &ev[..] {
        [PanelEvent::ModeSet(m)] => {
            assert_eq!(m.name, "Sessiz");
            assert!(m.sleep && m.hidden);
        }
        e => panic!("{e:?}"),
    }
    let ev = click(&mut p, "ModeOpacity(Some(50))");
    assert!(matches!(&ev[..], [PanelEvent::ModeSet(m)] if m.opacity == Some(50)));
    let ev = click(&mut p, "ModeSize(67)");
    assert!(matches!(&ev[..], [PanelEvent::ModeSet(m)] if m.size_pct == 67));
    let ev = click(&mut p, "ModeMouse(Some(Off))");
    assert!(matches!(&ev[..], [PanelEvent::ModeSet(m)] if m.mouse_play == Some(Frequency::Off)));
    // Sil iki tık ister.
    assert!(click(&mut p, "ModeDelete").is_empty());
    assert_eq!(click(&mut p, "ModeDelete"), vec![PanelEvent::ModeRemove("Sessiz".into())]);
    // Normal silinemez.
    click(&mut p, "ModeEdit(\"Normal\")");
    assert!(find(&mut p, "ModeDelete").is_none());
    assert_eq!(click(&mut p, "ModeNew"), vec![PanelEvent::ModeAdd("Mod 3".into())]);
    // Yeni mod düzenlenen mod; silinebilir.
    assert!(find(&mut p, "ModeDelete").is_some());
}

#[test]
fn rules_add_edit_cycle_and_remove() {
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::Time { from: 23 * 60, to: 7 * 60, days: ALL_DAYS }, mode: "Uyku".into(), enabled: true });
    s.rules.push(Rule { when: When::App { exe: "chrome.exe".into() }, mode: "Sessiz".into(), enabled: true });
    let mut p = Panel::new(&s, &cats(), false);
    p.set_tab(Tab::Modlar);
    let labels = p.labels();
    assert!(labels.iter().any(|l| l == "23:00-07:00 her gün -> Uyku"), "{labels:?}");
    assert!(labels.iter().any(|l| l == "chrome.exe -> Sessiz"));
    // Şalter ve mod döngüsü (Uyku sonrası Sessiz).
    match &click(&mut p, "RuleSwitch(0)")[..] {
        [PanelEvent::RuleSet(0, r)] => assert!(!r.enabled),
        e => panic!("{e:?}"),
    }
    match &click(&mut p, "RuleMode(0)")[..] {
        [PanelEvent::RuleSet(0, r)] => assert_eq!(r.mode, "Sessiz"),
        e => panic!("{e:?}"),
    }
    // Saat kuralını seçince düzenleyici açılır.
    click(&mut p, "RuleSelect(0)");
    match &click(&mut p, "RuleTime(0, 0, 1)")[..] {
        [PanelEvent::RuleSet(0, Rule { when: When::Time { from, .. }, .. })] => assert_eq!(*from, 0),
        e => panic!("{e:?}"),
    }
    match &click(&mut p, "RuleTime(0, 3, 1)")[..] {
        [PanelEvent::RuleSet(0, Rule { when: When::Time { to, .. }, .. })] => assert_eq!(*to, 7 * 60 + 15),
        e => panic!("{e:?}"),
    }
    match &click(&mut p, "RuleDay(0, 5)")[..] {
        [PanelEvent::RuleSet(0, Rule { when: When::Time { days, .. }, .. })] => assert_eq!(*days, ALL_DAYS & !(1 << 5)),
        e => panic!("{e:?}"),
    }
    assert_eq!(click(&mut p, "RuleDelete(1)"), vec![PanelEvent::RuleRemove(1)]);
    assert!(find(&mut p, "RuleSelect(1)").is_none(), "silinen kural satırı kalmadı");
    // Yeni saat kuralı varsayılanları.
    match &click(&mut p, "AddTimeRule")[..] {
        [PanelEvent::RuleAdd(Rule { when: When::Time { from, to, days }, mode, enabled: true })] => {
            assert_eq!((*from, *to, *days), (23 * 60, 7 * 60, ALL_DAYS));
            assert_eq!(mode, "Uyku");
        }
        e => panic!("{e:?}"),
    }
}

#[test]
fn app_rule_uses_the_running_apps_pick_list() {
    let mut p = panel();
    p.set_tab(Tab::Modlar);
    p.set_running_apps(vec!["Code.exe".into(), "chrome.exe".into(), "code.exe".into()]);
    assert!(find(&mut p, "AppPick(\"chrome.exe\")").is_none(), "liste kapalı");
    assert!(click(&mut p, "AddAppRule").is_empty());
    assert!(find(&mut p, "AppPick(\"Code.exe\")").is_some());
    assert!(find(&mut p, "AppPick(\"code.exe\")").is_none(), "tekrar elendi");
    match &click(&mut p, "AppPick(\"chrome.exe\")")[..] {
        [PanelEvent::RuleAdd(Rule { when: When::App { exe }, enabled: true, .. })] => assert_eq!(exe, "chrome.exe"),
        e => panic!("{e:?}"),
    }
    // Liste kapandı ve yeni kural satırı panelde görünür.
    assert!(find(&mut p, "AppPick(\"Code.exe\")").is_none());
    assert!(p.labels().iter().any(|l| l.starts_with("chrome.exe ->")));
}

#[test]
fn sync_follows_the_settings_incl_modes_and_rules() {
    let mut p = panel();
    p.take_dirty();
    let mut s = Settings::default();
    s.modes.push(Mode::named("Oyun"));
    s.mode = Some("Oyun".into());
    s.rules.push(Rule::default());
    s.cat_mut("hanim").set_trait(2, 90);
    p.sync(&s, true);
    assert!(p.take_dirty());
    assert!(!p.take_dirty());
    assert!(find(&mut p, "QuickMode(Some(\"Oyun\"))").is_some());
    let _ = p.render();
}

#[test]
fn hover_and_press_change_the_picture() {
    let mut p = panel();
    let (x, y) = find(&mut p, "Size(0, 40)").unwrap();
    let base = p.render().to_vec();
    p.mouse_move(x, y);
    let hovered = p.render().to_vec();
    assert_ne!(base, hovered);
    p.mouse_down(x, y);
    assert_ne!(hovered, p.render().to_vec());
    p.mouse_leave();
    assert!(p.mouse_up(x, y).is_empty());
}

#[test]
fn releasing_the_mouse_elsewhere_cancels_the_click() {
    let mut p = panel();
    let (x, y) = find(&mut p, "Size(0, 40)").unwrap();
    p.mouse_move(x, y);
    assert!(p.mouse_down(x, y).is_empty());
    assert!(p.mouse_up(1, 1).is_empty());
}

#[test]
fn clicks_on_scrolled_away_content_hit_nothing() {
    let mut p = panel();
    p.set_tab(Tab::Davranis);
    // Üst bölümün altında kalan (kaydırılıp gizlenen) parçalar tıklanamaz.
    let (x, y) = find(&mut p, "Mouse(Off)").unwrap();
    p.scroll(10_000);
    assert!(click_at(&mut p, x, y).iter().all(|e| !matches!(e, PanelEvent::MousePlay(_))));
}

#[test]
fn every_label_in_every_tab_uses_known_glyphs() {
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::Time { from: 540, to: 1050, days: 0b0001_1111 }, mode: "İş odağı".into(), enabled: true });
    s.rules.push(Rule { when: When::Time { from: 0, to: 60, days: 0b0000_0101 }, mode: "Uyku".into(), enabled: true });
    s.rules.push(Rule { when: When::App { exe: "chrome.exe".into() }, mode: "Sessiz".into(), enabled: true });
    let mut p = Panel::new(&s, &cats(), true);
    p.set_removed(vec!["Refik".into()]);
    p.set_running_apps(vec!["chrome.exe".into()]);
    let q = glyph('?');
    for round in 0..2 {
        for t in Tab::ALL {
            p.set_tab(t);
            if t == Tab::Modlar {
                if round == 0 {
                    click(&mut p, "RuleSelect(0)");
                    click(&mut p, "AddAppRule");
                } else {
                    click(&mut p, "ModeEdit(\"Uyku\")");
                    click(&mut p, "ModeDelete");
                }
            }
            if t == Tab::Karakterler {
                click(&mut p, "Remove(0)");
            }
            for l in p.labels() {
                for ch in l.chars() {
                    if ch == ' ' || ch == '?' {
                        continue;
                    }
                    assert_ne!(glyph(ch), q, "{ch:?} yok, yazı: {l:?}, sekme {t:?}");
                }
            }
            let _ = p.render();
        }
    }
}

#[test]
fn thumbnails_follow_the_card_and_fade_when_off() {
    use kedi_core::pet::Thumb;
    let t = Thumb { w: 10, h: 10, rgba: [255u8, 0, 0, 255].repeat(100) };
    let reds = |b: &[u8]| b.chunks(4).filter(|p| p[2] == 255 && p[1] == 0 && p[0] == 0).count();
    let mut on = panel();
    on.set_thumbs(&[Some(t.clone()), None]);
    assert_eq!(reds(on.render()), 100);
    let mut s = Settings::default();
    s.cat_mut("hanim").enabled = false;
    let mut off = Panel::new(&s, &cats(), false);
    off.set_thumbs(&[Some(t.clone()), None]);
    assert_eq!(reds(off.render()), 0);
    // set_cats ile sıra değişince küçük resim kendi karakterini izler.
    let mut p = panel();
    p.set_thumbs(&[Some(t), None]);
    p.set_cats(&cats()[1..]);
    assert_eq!(reds(p.render()), 0, "Hanım gitti, küçük resmi de gitti");
}

#[test]
fn icons_follow_each_pets_own_colours() {
    use kedi_core::pet::IconStyle;
    let mut p = panel();
    p.set_icons(&[
        IconStyle { body: (10, 200, 30), mark: (250, 0, 0), marks: vec![(2, 2)] },
        IconStyle { body: (30, 10, 200), mark: (0, 0, 0), marks: vec![] },
    ]);
    let buf = p.render().to_vec();
    let has = |b: u8, g: u8, r: u8| buf.chunks(4).any(|px| px[0] == b && px[1] == g && px[2] == r);
    assert!(has(30, 200, 10));
    assert!(has(200, 10, 30));
    assert!(has(0, 0, 250));
}

// ---- Objeler, mod objeler bayrağı, güncelleme ----

fn first_obj() -> String {
    kedi_core::objeler::placeable().next().expect("obje yok").id.clone()
}

#[test]
fn objects_tab_switches_and_lists_every_placeable_object() {
    let mut p = panel();
    p.set_tab(Tab::Objeler);
    assert_eq!(p.tab(), Tab::Objeler);
    assert!(find(&mut p, "EditObjects").is_some());
    assert!(find(&mut p, "BallStep(1)").is_some());
    for d in kedi_core::objeler::placeable() {
        assert!(find(&mut p, &format!("ObjEnabled({:?})", d.id)).is_some(), "{} yok", d.id);
        assert!(find(&mut p, &format!("ObjReset({:?})", d.id)).is_some());
    }
    // Sekme çubuğu: tüm sekmeler panel genişliğine sığar.
    for c in p.controls().into_iter().filter(|c| c.id.starts_with("Tab(")) {
        assert!(c.x + c.w <= p.size().0, "{} taşıyor", c.label);
    }
    // Sekmeye tıklayarak da geçilir.
    let mut q = panel();
    click(&mut q, "Tab(Objeler)");
    assert_eq!(q.tab(), Tab::Objeler);
}

#[test]
fn object_events_update_panel_settings() {
    let mut p = panel();
    p.set_tab(Tab::Objeler);
    let id = first_obj();
    let was = p.settings().objects.iter().find(|o| o.id == id).unwrap().enabled;
    assert_eq!(click(&mut p, &format!("ObjEnabled({id:?})")), vec![PanelEvent::ObjectEnabled(id.clone(), !was)]);
    assert_eq!(p.settings().objects.iter().find(|o| o.id == id).unwrap().enabled, !was);

    // Boyut: 100 -> 150 -> 200, geri 150.
    assert_eq!(click(&mut p, &format!("ObjSizeStep({id:?}, 1)")), vec![PanelEvent::ObjectSize(id.clone(), 150)]);
    assert_eq!(click(&mut p, &format!("ObjSizeStep({id:?}, 1)")), vec![PanelEvent::ObjectSize(id.clone(), 200)]);
    assert_eq!(p.settings().objects.iter().find(|o| o.id == id).unwrap().size_pct, 200);
    assert_eq!(click(&mut p, &format!("ObjSizeStep({id:?}, -1)")), vec![PanelEvent::ObjectSize(id.clone(), 150)]);

    // Saydamlık: 10'ar adım, 20..100.
    let cur = p.settings().objects.iter().find(|o| o.id == id).unwrap().opacity;
    assert_eq!(cur, 100);
    assert!(click(&mut p, &format!("ObjOpacityStep({id:?}, 1)")).is_empty());
    assert_eq!(click(&mut p, &format!("ObjOpacityStep({id:?}, -1)")), vec![PanelEvent::ObjectOpacity(id.clone(), 90)]);
    assert_eq!(p.settings().objects.iter().find(|o| o.id == id).unwrap().opacity, 90);
    for _ in 0..10 {
        click(&mut p, &format!("ObjOpacityStep({id:?}, -1)"));
    }
    assert_eq!(p.settings().objects.iter().find(|o| o.id == id).unwrap().opacity, 20);

    // Top boyutu: 100 -> 150, 100'e dönüş.
    assert_eq!(click(&mut p, "BallStep(1)"), vec![PanelEvent::BallSize(150)]);
    assert_eq!(p.settings().ball_size_pct, 150);
    click(&mut p, "BallStep(-1)");
    assert_eq!(click(&mut p, "BallStep(-1)"), vec![PanelEvent::BallSize(75)]);
    assert_eq!(p.settings().ball_size_pct, 75);

    // Objeleri düzenle yalnız olay üretir.
    assert_eq!(click(&mut p, "EditObjects"), vec![PanelEvent::EditObjects]);
}

#[test]
fn object_reset_returns_to_default_position() {
    let mut s = Settings::default();
    s.ensure_objects();
    let id = first_obj();
    let def = kedi_core::objeler::ObjectSettings::for_def(kedi_core::objeler::def(&id).unwrap());
    {
        let o = s.object_mut(&id).unwrap();
        o.x = 0.77;
        o.lift = 33.0;
        o.size_pct = 200;
    }
    let mut p = Panel::new(&s, &cats(), false);
    p.set_tab(Tab::Objeler);
    assert_eq!(click(&mut p, &format!("ObjReset({id:?})")), vec![PanelEvent::ObjectReset(id.clone())]);
    let o = p.settings().objects.iter().find(|o| o.id == id).unwrap();
    assert_eq!((o.x, o.lift), (def.x, def.lift));
    // Boyut ve açık/kapalı değişmez.
    assert_eq!(o.size_pct, 200);
}

#[test]
fn mode_objects_flag_toggles() {
    let mut p = panel();
    p.set_tab(Tab::Modlar);
    let name = p.settings().modes[0].name.clone();
    click(&mut p, &format!("ModeEdit({name:?})"));
    let before = p.settings().mode_named(&name).objects;
    assert_ne!(before, Some(false), "ilk mod objeleri göstermeli");
    let ev = click(&mut p, "ModeObjects");
    match ev.as_slice() {
        [PanelEvent::ModeSet(m)] => {
            assert_eq!(m.name, name);
            assert_eq!(m.objects, Some(false));
        }
        e => panic!("beklenmeyen olay: {e:?}"),
    }
    assert_eq!(p.settings().mode_named(&name).objects, Some(false));
    let ev = click(&mut p, "ModeObjects");
    assert!(matches!(ev.as_slice(), [PanelEvent::ModeSet(m)] if m.objects == Some(true)));
    assert_eq!(p.settings().mode_named(&name).objects, Some(true));
}

#[test]
fn update_check_toggle_now_and_status() {
    let mut p = panel();
    p.set_tab(Tab::Genel);
    assert!(p.settings().update_check);
    assert_eq!(click(&mut p, "UpdateCheck"), vec![PanelEvent::UpdateCheck(false)]);
    assert!(!p.settings().update_check);
    assert_eq!(click(&mut p, "UpdateCheck"), vec![PanelEvent::UpdateCheck(true)]);
    assert_eq!(click(&mut p, "UpdateNow"), vec![PanelEvent::UpdateNow]);
    assert!(p.labels().iter().any(|l| l.contains("denetlenmedi")));
    p.set_update_status("Yeni sürüm var: v0.3.1");
    assert!(p.labels().iter().any(|l| l == "Yeni sürüm var: v0.3.1"));
    p.set_update_status("Denetlenemedi");
    assert!(p.labels().iter().any(|l| l == "Denetlenemedi"));
    assert!(!p.labels().iter().any(|l| l.contains("v0.3.1")));
}

#[test]
fn new_labels_use_only_glyphs_in_font() {
    for t in [Tab::Objeler, Tab::Modlar, Tab::Genel] {
        let mut p = panel();
        p.set_tab(t);
        p.set_update_status("Güncel (0.3.0)");
        for l in p.labels() {
            for ch in l.chars() {
                assert!(ch == ' ' || ch == '?' || glyph(ch) != glyph('?'), "{ch:?} fontta yok: {l}");
            }
        }
    }
}
