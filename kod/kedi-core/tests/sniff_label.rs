use kedi_core::panel::relabel_sniff;

#[test]
fn a_pet_that_sniffs_does_not_say_lick() {
    let mut t = vec![("Yalan", "lick"), ("Yürü", "walk")];
    relabel_sniff(&mut t);
    assert_eq!(t, [("Yeri kokla", "lick"), ("Yürü", "walk")]);
}

#[test]
fn a_bird_has_words_of_its_own_in_the_menu() {
    let words = |pet: &str| {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../kediler/{pet}/paketler/temel"));
        kedi_core::panel::triggers_for(&kedi_core::pack::Pack::load(&dir).0)
    };
    for w in kedi_core::panel::BIRD_WORDS {
        assert!(words("berk").contains(&w) && !words("hanim").contains(&w), "{w:?}");
    }
}
