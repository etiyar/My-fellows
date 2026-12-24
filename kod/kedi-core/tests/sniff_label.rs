use kedi_core::panel::relabel_sniff;

#[test]
fn a_pet_that_sniffs_does_not_say_lick() {
    let mut t = vec![("Yalan", "lick"), ("Yürü", "walk")];
    relabel_sniff(&mut t);
    assert_eq!(t, [("Yeri kokla", "lick"), ("Yürü", "walk")]);
}
