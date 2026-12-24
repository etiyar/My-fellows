//! What the update bubble says at each step, and download progress.
#![cfg(not(target_os = "android"))]
use kedi_core::guncelleme::{kurulum, notice_lines, Stage};

#[test]
fn every_stage_says_what_happens_next() {
    assert_eq!(notice_lines(&Stage::Downloading(40)), ["İndiriliyor %40", "Bitince kendiliğinden kurulacak"]);
    assert_eq!(notice_lines(&Stage::Installing), ["Kuruluyor...", "Uygulama kapanıp yeniden açılacak"]);
    assert_eq!(notice_lines(&Stage::Updated("0.10.2".into())), ["v0.10.2 sürümüne güncellendi", "Neler değişti? Tıkla"]);
}

#[test]
fn progress_is_reported_in_rising_percentages() {
    let data = vec![7u8; 200_000];
    let mut seen = Vec::new();
    let got = kurulum::read_with_progress(&data[..], Some(200_000), 1_000_000, &mut |p| seen.push(p)).unwrap();
    assert_eq!(got, data);
    assert_eq!(seen.last(), Some(&100));
    assert!(seen.windows(2).all(|w| w[0] < w[1]), "{seen:?}");
}

#[test]
fn unknown_length_reports_nothing_and_the_limit_holds() {
    let mut seen = Vec::new();
    assert!(kurulum::read_with_progress(&[1u8; 100][..], None, 1000, &mut |p| seen.push(p)).is_ok());
    assert!(seen.is_empty());
    assert!(kurulum::read_with_progress(&[1u8; 100][..], None, 50, &mut |_| {}).is_err());
}
