//! Every action that the test menu shows really plays, for every pet.
mod common;
use kedi_core::behavior::Cat;
use kedi_core::dene::Tryout;
use kedi_core::objeler::World;
use kedi_core::pack::Pack;
use kedi_core::panel::{CatInfo, Panel, PanelEvent, Tab};
use kedi_core::rng::Rng;
use kedi_core::settings::{Profile, Settings};
use kedi_core::temperament::Params;

fn beklenen(a: &str) -> &'static [&'static str] {
    match a {
        "walk" => &["walk"],
        "run" => &["run"],
        "swat" => &["swat"],
        "stretch" => &["stretch"],
        "yawn" => &["yawn"],
        "roll" => &["roll"],
        "lick" => &["lick"],
        "tail" => &["tail"],
        "ear" => &["ear"],
        "sleep" => &["sleep", "lie"],
        "warmbed" => &["warmbed"],
        "fly" => &["takeoff", "fly"],
        "fire" => &["breath"],
        "flap" => &["flap"],
        "strafe" => &["dive_", "strafe_"],
        "eat" => &["eat"],
        "drink" => &["drink"],
        "scratch" => &["scratch"],
        "bed" | "sun" => &["sleep", "lie"],
        "box" => &["sit_breath", "walk"],
        "scorch" => &["breath"],
        "pool" => &["pawdip", "lie"],
        "butterfly" => &["turn", "stalk", "gaze", "walk"],
        _ => &[],
    }
}

#[test]
fn gorunen_her_hareket_oynar() {
    let kok = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut s = Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        o.enabled = true;
    }
    let mut hata = Vec::new();
    for ad in common::PETS {
        let paket = std::sync::Arc::new(Pack::load(&kok.join(ad).join("paketler/temel")).0);
        s.cat_mut(ad).enabled = true;
        let panel = Panel::new(&s, &[CatInfo::from_pack(ad, ad, &paket)], false);
        // The weather is started by the shell in the world (tests/night.rs), not by a pet.
        for (_, a) in panel.test_actions().into_iter().filter(|t| t.1 != "weather") {
            for profil in [Profile::Dengeli, Profile::SakinNazli, Profile::EnerjikDeli] {
                let p = Params::from_temperament(&profil.preset().unwrap());
                let mut c = Cat::new(ad, paket.clone(), p, Rng::new(3), 400.0);
                let mut w = World::new();
                w.sync(&s, true, 0.0, 900.0);
                for _ in 0..50 {
                    w.update(100, 0.0, 900.0);
                    c.feed_objects(&w.infos());
                    c.update(100, 0.0, 900.0);
                }
                c.set_max_alt(200.0);
                c.dene(a);
                let mut oynadi = a == "wake";
                for _ in 0..600 {
                    w.update(100, 0.0, 900.0);
                    c.feed_objects(&w.infos());
                    c.update(100, 0.0, 900.0);
                    oynadi |= beklenen(a).iter().any(|b| c.clip_name().starts_with(b));
                    // A scene has no clip name of its own: the pack says which clips are scenes.
                    oynadi |= a == "scene" && paket.get(c.clip_name()).is_some_and(|k| k.scene.is_some());
                }
                if !oynadi {
                    hata.push(format!("{ad}/{a}/{profil:?}"));
                }
            }
        }
    }
    assert!(hata.is_empty(), "{hata:#?}");
}

#[test]
fn sirayla_deneme_secilenleri_dolasir() {
    let kok = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut s = Settings::default();
    s.ensure_objects();
    let cats: Vec<CatInfo> = ["hanim", "refik"]
        .iter()
        .map(|ad| CatInfo::from_pack(ad, ad, &Pack::load(&kok.join(ad).join("paketler/temel")).0))
        .collect();
    let mut p = Panel::new(&s, &cats, false);
    p.set_tab(Tab::Karakterler);
    p.scroll(200);
    let c = p.controls().into_iter().find(|c| c.id == "TestCycle").unwrap();
    p.mouse_down(c.x + 2, c.y + 2);
    let ev = p.mouse_up(c.x + 2, c.y + 2);
    let Some(PanelEvent::TestCycle(adimlar)) = ev.into_iter().next() else { panic!("döngü olayı yok") };
    assert_eq!(adimlar.len(), p.test_actions().len());
    assert!(adimlar.iter().all(|a| a.len() == 1 && a[0].0 == 0), "the pet whose page is open");

    // The round starts every action once for everybody and then says that it is over.
    let n: usize = adimlar.iter().map(|a| a.len()).sum();
    let mut d = common::Desk::new(853.0, 30, 1);
    let mut t = Tryout::default();
    t.cycle(&adimlar, &mut d.ball);
    let (mut started, mut ticks) = (0, 0);
    while !t.cycle_ended() {
        d.try_tick(&mut t);
        started += t.started().len();
        ticks += 1;
        assert!(ticks < 60_000, "the round never ends");
    }
    assert_eq!(started, n);
}
