//! Alone in its file: it switches the language of the whole process, which tests beside it would notice.
use kedi_core::panel::{CatInfo, Panel};
use kedi_core::settings::Settings;

#[test]
fn every_scene_of_our_pets_has_an_icon_and_room_for_it() {
    use kedi_core::pack::Pack;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    let mut infos = Vec::new();
    for p in kedi_core::pet::PetInfo::discover(&root) {
        let pack = Pack::load(&root.join(&p.key).join("paketler/temel")).0;
        for o in kedi_core::behavior::together::offers(&pack) {
            let icon = kedi_core::scene_icons::icon(&o.root).unwrap_or_else(|| panic!("no icon for {} ({})", o.root, o.label));
            assert_eq!((icon.w, icon.h), (32, 32), "{}", o.root);
        }
        infos.push(CatInfo::from_pack(&p.key, &p.name, &pack));
    }
    assert!(kedi_core::scene_icons::icon("tease").is_some());
    // No name is cut because of the icon, in both languages.
    for english in [false, true] {
        kedi_core::dil::set_english(english);
        let mut p = Panel::new(&Settings::default(), &infos, false);
        p.set_tab(kedi_core::panel::Tab::Sahneler);
        let cut: Vec<String> = p.labels().into_iter().filter(|l| l.contains('…')).collect();
        kedi_core::dil::set_english(false);
        assert!(cut.is_empty(), "{cut:?}");
    }
}
