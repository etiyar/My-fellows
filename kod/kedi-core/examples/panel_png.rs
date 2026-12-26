//! Draws every page of the settings window: cargo run -p kedi-core --example panel_png -- OUT_FOLDER [en] [SCALE]
use kedi_core::modlar::{Rule, When, ALL_DAYS};
use kedi_core::pack::Pack;
use kedi_core::panel::{CatInfo, Panel, Tab};
use kedi_core::pet::{self, PetInfo};
use kedi_core::settings::Settings;

fn save(p: &mut Panel, path: &std::path::Path, scale: f32) {
    let (buf, w, h) = p.render(scale);
    let rgb: Vec<u8> = buf.chunks(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    image::save_buffer(path, &rgb, w as u32, h as u32, image::ColorType::Rgb8).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = std::path::PathBuf::from(args.first().map_or(".", |a| a.as_str()));
    std::fs::create_dir_all(&dir).unwrap();
    kedi_core::dil::set_english(args.iter().any(|a| a == "en"));
    let scale: f32 = args.iter().find_map(|a| a.parse().ok()).unwrap_or(1.0);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut s = Settings::default();
    s.rules.push(Rule { when: When::Time { from: 23 * 60, to: 7 * 60, days: ALL_DAYS }, mode: "Uyku".into(), enabled: true });
    s.rules.push(Rule { when: When::App { exe: "chrome.exe".into() }, mode: "Sessiz".into(), enabled: false });
    s.ensure_objects();
    let (mut cats, mut thumbs) = (Vec::new(), Vec::new());
    for key in ["hanim", "refik", "bal", "ejderya"] {
        let info = PetInfo::load(&root, key);
        let pack = Pack::load(&root.join(key).join("paketler/temel")).0;
        s.cat_mut(key).enabled = key != "bal";
        s.cat_mut(key).size = Some(info.default_size.unwrap_or(30));
        let c = pack.get("sit_breath").unwrap();
        thumbs.push(pet::thumbnail(&c.rgba[..(c.frame_w * c.frame_h * 4) as usize], c.frame_w, c.frame_h, Panel::THUMB_W, Panel::THUMB_H));
        cats.push(CatInfo::from_pack(key, &info.name, &pack));
    }
    let mut p = Panel::new(&s, &cats, true);
    p.set_thumbs(&thumbs);
    p.set_running_apps(vec!["chrome.exe".into(), "Code.exe".into(), "WindowsTerminal.exe".into()]);
    let pages = |p: &mut Panel, name: &str| {
        p.scroll(-100_000);
        let mut n = 1;
        loop {
            save(p, &dir.join(format!("{name}_{n}.png")), scale);
            let before = p.scroll_pos().0;
            p.scroll(500);
            if p.scroll_pos().0 == before {
                break;
            }
            n += 1;
        }
    };
    for (t, name) in [(Tab::Karakterler, "pets"), (Tab::Sahneler, "scenes"), (Tab::Ortam, "world"), (Tab::Modlar, "modes"), (Tab::Genel, "general")] {
        p.set_tab(t);
        pages(&mut p, name);
    }
    // Things that are closed at first.
    let click = |p: &mut Panel, id: &str| {
        p.scroll(-100_000);
        let c = loop {
            if let Some(c) = p.controls().into_iter().find(|c| c.id == id) {
                break c;
            }
            let before = p.scroll_pos().0;
            p.scroll(40);
            assert_ne!(before, p.scroll_pos().0, "{id}");
        };
        let (x, y) = (c.x + c.w / 2, c.y + c.h / 2);
        p.mouse_move(x, y);
        p.mouse_down(x, y);
        p.mouse_up(x, y);
        p.mouse_leave();
    };
    p.set_tab(Tab::Karakterler);
    click(&mut p, "CatPick(3)");
    click(&mut p, "Details(\"kedi:ejderya\")");
    p.set_character_updates(vec![("bal".into(), "Bal".into())]);
    p.set_removed(vec!["Pamuk".into()]);
    p.set_add_status("ejderya (1).karakter: dosya adı yalnız küçük harf, rakam, _ ve - içermeli");
    pages(&mut p, "pets_open");
    p.set_tab(Tab::Modlar);
    click(&mut p, "RuleSelect(0)");
    click(&mut p, "AddAppRule");
    pages(&mut p, "modes_open");
}
