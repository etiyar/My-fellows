//! Ayar panelinin her sekmesini PNG olarak yazar: cargo run -p kedi-core --example panel_png -- CIKTI_KLASORU
use kedi_core::modlar::{Rule, When, ALL_DAYS};
use kedi_core::panel::{CatInfo, Panel, Tab};
use kedi_core::settings::Settings;

fn save(p: &mut Panel, path: &std::path::Path) {
    let (w, h) = p.size();
    let buf = p.render().to_vec();
    let sc = 2usize;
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

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    // İkinci değer "en" ise panel İngilizce çizilir.
    kedi_core::dil::set_english(std::env::args().nth(2).as_deref() == Some("en"));
    let mut s = Settings::default();
    s.cat_mut("ejderya").size = Some(15);
    s.cat_mut("hanim").size = Some(30);
    s.rules.push(Rule { when: When::Time { from: 23 * 60, to: 7 * 60, days: ALL_DAYS }, mode: "Uyku".into(), enabled: true });
    s.rules.push(Rule { when: When::App { exe: "chrome.exe".into() }, mode: "Sessiz".into(), enabled: false });
    s.rules.push(Rule { when: When::Time { from: 9 * 60, to: 17 * 60 + 30, days: 0b0001_1111 }, mode: "İş odağı".into(), enabled: true });
    s.ensure_objects();
    for (id, size, op) in [("kutu", 150u16, 100u8), ("gunes", 100, 60)] {
        if let Some(o) = s.object_mut(id) {
            o.enabled = true;
            o.size_pct = size;
            o.opacity = op;
        }
    }
    s.ball_size_pct = 150;
    let ground = CatInfo { can_walk: true, can_run: true, can_stretch: true, can_yawn: true, can_roll: true, can_sleep: true, ..Default::default() };
    let deneme = |ad: &str| CatInfo::from_pack(ad, ad, &kedi_core::pack::Pack::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{ad}/paketler/temel"))).0).tests;
    let cats = vec![
        CatInfo { key: "hanim".into(), name: "Hanım".into(), tests: deneme("hanim"), ..ground },
        CatInfo { key: "ejderya".into(), name: "Ejderya".into(), can_fly: true, can_flap: true, can_fire: true, strafe: true, can_walk: true, can_stretch: true, can_yawn: true, tests: deneme("ejderya"), ..Default::default() },
    ];
    let mut p = Panel::new(&s, &cats, true);
    p.set_character_updates(vec![("bal".into(), "Bal".into())]);
    p.set_active_mode("İş odağı");
    p.set_removed(vec!["Refik".into()]);
    p.set_add_status("ejderya (1).karakter: dosya adı yalnız küçük harf, rakam, _ ve - içermeli");
    p.set_running_apps(vec!["chrome.exe".into(), "Code.exe".into(), "WindowsTerminal.exe".into()]);
    let click = |p: &mut Panel, id: &str| {
        let c = p.controls().into_iter().find(|c| c.id == id).expect(id);
        let (x, y) = (c.x + c.w / 2, c.y + c.h / 2);
        p.mouse_move(x, y);
        p.mouse_down(x, y);
        p.mouse_up(x, y);
    };
    p.set_tab(Tab::Modlar);
    p.scroll(10_000);
    click(&mut p, "RuleSelect(0)");
    p.scroll(10_000);
    click(&mut p, "AddAppRule");
    p.scroll(10_000);
    save(&mut p, &dir.join("modlar_kural.png"));
    p.scroll(-10_000);
    for (t, name) in [
        (Tab::Karakterler, "karakterler"),
        (Tab::Davranis, "davranis"),
        (Tab::Gorunum, "gorunum"),
        (Tab::Objeler, "objeler"),
        (Tab::Modlar, "modlar"),
        (Tab::Genel, "genel"),
        (Tab::Dene, "dene"),
    ] {
        p.set_tab(t);
        save(&mut p, &dir.join(format!("{name}.png")));
        // Uzun sekmeler için kaydırılmış görüntü de.
        let (_, max) = p.scroll_pos();
        if max > 0 {
            p.scroll(10_000);
            save(&mut p, &dir.join(format!("{name}_alt.png")));
            p.scroll(-10_000);
        }
    }
    // Ayrıntı bölümleri açıkken.
    for (t, id, name) in [
        (Tab::Davranis, "Details(\"kedi:hanim\")", "davranis_ayrinti"),
        (Tab::Objeler, "Details(\"obje:yatak\")", "objeler_ayrinti"),
        (Tab::Modlar, "Details(\"mod\")", "modlar_ayrinti"),
    ] {
        p.set_tab(t);
        click(&mut p, id);
        save(&mut p, &dir.join(format!("{name}.png")));
    }
    // Özel mizaç etiketi.
    p.set_tab(Tab::Davranis);
    let c = p.controls().into_iter().find(|c| c.id == "Slider(0, 0)").expect("sürgü");
    p.mouse_down(c.x + 10, c.y + 5);
    p.mouse_up(c.x + 10, c.y + 5);
    p.sync(&p.settings().clone(), true);
    save(&mut p, &dir.join("davranis_ozel.png"));
}
