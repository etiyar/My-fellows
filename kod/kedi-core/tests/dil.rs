//! İngilizce arayüz. Dil bütün süreç için geçerlidir; bu yüzden hepsi tek sınamadadır ve ayrı dosyadadır.
use kedi_core::dil::{self, t, tf, Language};
use kedi_core::font::{glyph, text_width};
use kedi_core::modlar::{Rule, When};
use kedi_core::panel::{CatInfo, Panel, PanelEvent, Tab, TRIGGER_LIST};
use kedi_core::settings::Settings;
use std::path::{Path, PathBuf};

fn turkce_mi(s: &str) -> bool {
    s.chars().any(|c| "çğışöüÇĞİŞÖÜ".contains(c))
}

/// Bütün "Ayrıntı" bölümlerini açar.
fn ayrintilari_ac(p: &mut Panel) {
    for _ in 0..200 {
        p.scroll(-100_000);
        let mut oldu = false;
        for _ in 0..80 {
            if let Some(c) = p.controls().into_iter().find(|c| c.id.starts_with("Details") && (c.label.ends_with('+'))) {
                p.mouse_down(c.x + 3, c.y + 3);
                p.mouse_up(c.x + 3, c.y + 3);
                oldu = true;
                break;
            }
            p.scroll(40);
        }
        if !oldu {
            return;
        }
    }
}

fn dolu_panel() -> Panel {
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::Time { from: 540, to: 1050, days: 0b0001_1111 }, mode: "İş odağı".into(), enabled: true });
    s.rules.push(Rule { when: When::Time { from: 1380, to: 420, days: 0b0000_0101 }, mode: "Uyku".into(), enabled: true });
    let hepsi = CatInfo {
        tests: Vec::new(),
        strafe: false,
        key: "top".into(), name: "Top".into(), can_walk: true, can_run: true, can_stretch: true, can_yawn: true, can_roll: true,
        can_sleep: true, can_fly: true, can_flap: true, can_fire: true, riders: Vec::new(), together: vec![kedi_core::behavior::together::Offer { root: "yinyang".into(), label: "Yin yang uykusu".into() }],
    };
    let mut p = Panel::new(&s, &[hepsi], false);
    p.set_character_updates(vec![("top".into(), "Top".into())]);
    p.set_removed(vec!["bal".into()]);
    p
}

#[test]
fn ingilizce_arayuz() {
    // Seçim kuralı.
    assert!(!Language::Auto.is_english(true) && Language::Auto.is_english(false));
    assert!(!Language::Tr.is_english(false) && Language::En.is_english(true));

    assert_eq!(t("Kaldır"), "Kaldır");
    let turkce: Vec<Vec<String>> = Tab::ALL.iter().map(|tab| { let mut p = dolu_panel(); p.set_tab(*tab); ayrintilari_ac(&mut p); p.labels() }).collect();

    dil::set_english(true);
    assert_eq!(t("Kaldır"), "Remove");
    assert_eq!(t("Pamuk"), "Pamuk");
    assert_eq!(tf("{} ve {}", &["A", "B"]), "A and B");

    // Panelde Türkçe kalan yazı yok, hepsi yazı tipinde var ve panele sığıyor.
    for (i, tab) in Tab::ALL.iter().enumerate() {
        let mut p = dolu_panel();
        p.set_tab(*tab);
        ayrintilari_ac(&mut p);
        let yazilar = p.labels();
        assert_eq!(yazilar.len(), turkce[i].len(), "{tab:?}");
        for l in &yazilar {
            assert!(!turkce_mi(l) || l == "Türkçe", "{tab:?}: çevrilmemiş: {l}");
            assert!(l.chars().all(|c| c == ' ' || c == '?' || glyph(c) != glyph('?')), "{l}");
        }
        let sag = p.size().0 - 8;
        p.scroll(-100_000);
        loop {
            let c = p.controls();
            // Sabit başlık kayan içeriğin üstünü örter: ikisi birbiriyle karşılaştırılmaz.
            let sabit = |id: &str| id.starts_with("Tab(") || id.starts_with("QuickMode");
            for a in &c {
                assert!(a.x + a.w <= sag, "{tab:?}: taşıyor: {}", a.label);
                assert!(a.label.is_empty() || text_width(&a.label) <= a.w, "{tab:?}: düğmeye sığmıyor: {}", a.label);
                for b in &c {
                    let ayri = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                    assert!(a.id == b.id || ayri || sabit(&a.id) != sabit(&b.id), "{tab:?}: üst üste: {} / {}", a.label, b.label);
                }
            }
            let once = p.scroll_pos().0;
            p.scroll(60);
            if p.scroll_pos().0 == once {
                break;
            }
        }
        if *tab == Tab::Karakterler {
            assert!(yazilar.iter().any(|l| l == "Top"), "karakter adı çevrilmez");
        }
    }
    for (l, _) in TRIGGER_LIST {
        assert_ne!(t(l), l);
    }

    // Dil düğmesi olayı üretir ve seçili kalır.
    let mut p = dolu_panel();
    p.set_tab(Tab::Genel);
    let c = p.controls().into_iter().find(|c| c.label == "Türkçe").unwrap();
    p.mouse_down(c.x + 3, c.y + 3);
    assert_eq!(p.mouse_up(c.x + 3, c.y + 3), vec![PanelEvent::Language(Language::Tr)]);
    assert_eq!(p.settings().language, Language::Tr);
    dil::set_english(false);

    // Kaynaktaki her t("..."), tf("...") ve Kotlin'deki her Türkçe yazı sözlükte var.
    let kod = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut dosyalar: Vec<PathBuf> = Vec::new();
    for d in ["kedi-core/src", "kedi-core/src/behavior", "kedi-win/src", "kedi-android/src", "android/app/src/main/java/com/etiyar/kedimasaustu"] {
        dosyalar.extend(std::fs::read_dir(kod.join(d)).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file()));
    }
    let mut eksik = Vec::new();
    for f in dosyalar {
        let kotlin = f.extension().is_some_and(|e| e == "kt");
        for satir in std::fs::read_to_string(&f).unwrap().lines() {
            let s = satir.trim_start();
            if s.starts_with("//") || s.starts_with('*') || s.starts_with("/*") {
                continue;
            }
            let s = satir.split(" // ").next().unwrap();
            for (i, parca) in s.split('"').enumerate().filter(|(i, _)| i % 2 == 1) {
                let once: String = s.split('"').take(i).collect::<Vec<_>>().join("\"");
                let cagri = once.ends_with(" t(") || once.ends_with("(t(") || once.ends_with("tf(") || once.ends_with("Dil.t(");
                let yazi = parca.replace("\\n", "\n");
                if (cagri || (kotlin && turkce_mi(&yazi))) && yazi != "Türkçe" && !dil::dictionary().contains_key(&yazi) {
                    eksik.push(format!("{}: {yazi}", f.file_name().unwrap().to_string_lossy()));
                }
            }
        }
    }
    assert!(eksik.is_empty(), "sözlükte yok (data/dil/en.json): {eksik:#?}");
    // Sayı tutmayan boşluk yazıyı bozar.
    for (k, v) in dil::dictionary() {
        assert_eq!(k.matches("{}").count(), v.matches("{}").count(), "{k}");
        assert!(!turkce_mi(v), "{v}");
    }
}
