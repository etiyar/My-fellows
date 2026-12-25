//! Tepsideki her deneme öğesi gerçekten bir şey yaptırır: gömülü her karakter, her öğe.
use kedi_core::behavior::Cat;
use kedi_core::pack::Pack;
use kedi_core::panel::triggers_for;
use kedi_core::rng::Rng;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

#[test]
fn her_oge_klibini_oynatir() {
    let kok = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut bozuk = Vec::new();
    for ad in ["hanim", "refik", "bal", "ejderya"] {
        let paket = Arc::new(Pack::load(&kok.join(ad).join("paketler/temel")).0);
        for (etiket, eylem) in triggers_for(&paket) {
            // Obje, imleç, top ve kelebek isteyenler kendi testlerinde.
            let beklenen: &[&str] = match eylem {
                "walk" => &["walk"], "run" => &["run"], "stretch" => &["stretch"], "yawn" => &["yawn"],
                "roll" => &["roll"], "sleep" => &["sleep"], "lick" => &["lick"], "tail" => &["tail"],
                "ear" => &["ear"], "fly" => &["takeoff", "fly"], "fire" => &["breath"], "flap" => &["flap"],
                "shock" => &["shock"], "scene" => &[], _ => continue,
            };
            let p = Params::from_temperament(&Temperament::sakin_nazli());
            let mut c = Cat::new(ad, paket.clone(), p, Rng::new(3), 500.0);
            c.update(100, 0.0, 1920.0);
            c.set_max_alt(200.0);
            c.request_action(eylem);
            let mut iz: Vec<String> = Vec::new();
            let oynadi = (0..600).any(|_| {
                if iz.last().map(String::as_str) != Some(c.clip_name()) { iz.push(c.clip_name().to_string()); }
                c.update(100, 0.0, 1920.0);
                // A scene has no clip name of its own: the pack says which clips are scenes.
                (eylem == "scene" && paket.get(c.clip_name()).is_some_and(|k| k.scene.is_some()))
                    || beklenen.iter().any(|b| c.clip_name().starts_with(b))
            });
            if !oynadi {
                bozuk.push(format!("{ad}: {etiket} ({eylem}) {:?}", &iz[..iz.len().min(12)]));
            }
        }
    }
    assert!(bozuk.is_empty(), "{bozuk:?}");
}
