//! Sürüm denetimi testleri (ağ kullanmaz).
use kedi_core::guncelleme::*;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn json(tag: &str, url: &str, draft: bool, pre: bool) -> String {
    format!(r#"{{"tag_name":"{tag}","html_url":"{url}","name":"x","draft":{draft},"prerelease":{pre}}}"#)
}
const URL: &str = "https://github.com/etiyar/My-fellows/releases/tag/v0.3.1";

#[test]
fn ayristir_normal() {
    let s = ayristir(&json("v0.3.1", URL, false, false)).unwrap();
    assert_eq!(s, Surum { etiket: "v0.3.1".into(), adres: URL.into() });
}

#[test]
fn ayristir_taslak_ve_on_surum() {
    assert_eq!(ayristir(&json("v1", URL, true, false)).unwrap_err(), "yayın sürümü yok");
    assert_eq!(ayristir(&json("v1", URL, false, true)).unwrap_err(), "yayın sürümü yok");
}

#[test]
fn ayristir_bozuk_yabanci_eksik() {
    assert!(ayristir("{bozuk").is_err());
    assert!(ayristir(&json("v1", "https://example.com/etiyar/My-fellows/x", false, false)).is_err());
    assert!(ayristir(&json("v1", "https://github.com/etiyar/My-fellows-evil/x", false, false)).is_err());
    assert!(ayristir(&format!(r#"{{"html_url":"{URL}"}}"#)).is_err());
    assert!(ayristir(r#"{"tag_name":"v1"}"#).is_err());
}

#[test]
fn surum_karsilastirma() {
    assert!(daha_yeni("0.3.0", "v0.3.1"));
    assert!(!daha_yeni("0.3.0", "0.3.0"));
    assert!(!daha_yeni("0.3.1", "v0.3.0"));
    assert!(daha_yeni("0.9.0", "0.10.0"));
    assert!(!daha_yeni("0.3.0", "v0.3"));
    assert!(!daha_yeni("v0.3", "0.3.0"));
    assert!(daha_yeni("V0.3", "0.3.1"));
    assert!(!daha_yeni("0.3.0", "v0.4.0-beta"));
    assert!(!daha_yeni("0.3.0", "bozuk"));
    assert!(!daha_yeni("bozuk", "0.4.0"));
    assert!(!daha_yeni("0.3.0", ""));
    assert!(!daha_yeni("0.3.0", "0..4"));
}

fn bitmesini_bekle(d: &Denetleyici) -> Durum {
    let t = Instant::now();
    loop {
        let s = d.durum();
        if s != Durum::Denetleniyor || t.elapsed() > Duration::from_secs(5) {
            return s;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn denetleyici_durumlari() {
    let d = Denetleyici::new();
    assert_eq!(d.durum(), Durum::Bekliyor);
    d.baslat_ile("0.3.0".into(), || Ok(json("v0.4.0", URL, false, false)));
    match bitmesini_bekle(&d) {
        Durum::YeniSurum(s) => assert_eq!(s.etiket, "v0.4.0"),
        o => panic!("beklenmeyen: {o:?}"),
    }
    let d = Denetleyici::new();
    d.baslat_ile("0.4.0".into(), || Ok(json("v0.4.0", URL, false, false)));
    assert_eq!(bitmesini_bekle(&d), Durum::Guncel);

    let d = Denetleyici::new();
    d.baslat_ile("0.4.0".into(), || Err("ağ yok".into()));
    assert_eq!(bitmesini_bekle(&d), Durum::Hata("ağ yok".into()));

    let d = Denetleyici::new();
    d.baslat_ile("0.4.0".into(), || panic!("deneme"));
    assert!(matches!(bitmesini_bekle(&d), Durum::Hata(_)));
}

#[test]
fn calisirken_ikinci_baslat_yok_sayilir() {
    let d = Denetleyici::new();
    let (tx, rx) = mpsc::channel::<()>();
    d.baslat_ile("0.3.0".into(), move || {
        rx.recv().ok();
        Ok(json("v0.4.0", URL, false, false))
    });
    assert_eq!(d.durum(), Durum::Denetleniyor);
    // İkincisi çalışırsa hata verirdi; yok sayılmalı.
    d.baslat_ile("0.3.0".into(), || Err("çalışmamalıydı".into()));
    tx.send(()).unwrap();
    assert!(matches!(bitmesini_bekle(&d), Durum::YeniSurum(_)));
}

fn release(tag: &str, draft: bool, asset: &str, url_tag: &str, digest: &str) -> String {
    format!(
        r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":true,"assets":[{{"name":"{asset}",
        "browser_download_url":"https://github.com/etiyar/My-fellows/releases/download/{url_tag}/{asset}",
        "digest":{digest}}}]}}"#
    )
}

fn android(tag: &str) -> String {
    let digest = format!("\"sha256:{}\"", "a".repeat(64));
    release(tag, false, &format!("MyFellows-{tag}.apk"), tag, &digest)
}

#[test]
fn newest_android_release_wins_and_windows_releases_are_ignored() {
    let windows = release("v9.0.0", false, "MyFellows-windows-x64.zip", "v9.0.0", "null");
    let list = format!("[{windows},{},{}]", android("android-v0.10.4"), android("android-v0.11.0"));
    let found = android_update(&list, "0.10.3").unwrap().unwrap();
    assert_eq!(found.version, "0.11.0");
    assert!(found.url.ends_with("/android-v0.11.0/MyFellows-android-v0.11.0.apk"));
    assert_eq!(found.sha256, "a".repeat(64));
    assert_eq!(android_update(&list, "0.11.0").unwrap(), None);
}

#[test]
fn drafts_foreign_addresses_and_missing_digests_are_refused() {
    let digest = format!("\"sha256:{}\"", "b".repeat(64));
    let draft = release("android-v9.0.0", true, "MyFellows-android-v9.0.0.apk", "android-v9.0.0", &digest);
    assert_eq!(android_update(&format!("[{draft}]"), "0.10.3").unwrap(), None);
    let foreign = android("android-v9.0.0").replace("github.com/etiyar/My-fellows/", "example.com/x/");
    assert!(android_update(&format!("[{foreign}]"), "0.10.3").is_err());
    let bare = release("android-v9.0.0", false, "MyFellows-android-v9.0.0.apk", "android-v9.0.0", "null");
    assert!(android_update(&format!("[{bare}]"), "0.10.3").is_err());
    let full = android("android-v9.0.0").replace("\"prerelease\":true", "\"prerelease\":false");
    assert_eq!(android_update(&format!("[{full}]"), "0.10.3").unwrap(), None);
    assert!(android_update("{\"message\":\"rate limit\"}", "0.10.3").is_err());
}

#[test]
fn a_character_comes_from_the_release_of_this_app_and_from_nowhere_else() {
    use kedi_core::guncelleme::character_source;
    let digest = "ab".repeat(32);
    let release = |v: &str, host: &str| {
        format!(r#"{{"tag_name":"android-v{v}","prerelease":true,"assets":[{{"name":"bal.karakter","browser_download_url":"{host}/releases/download/android-v{v}/bal.karakter","digest":"sha256:{digest}"}}]}}"#)
    };
    let own = "https://github.com/etiyar/My-fellows";
    let list = format!("[{},{},{}]", release("0.17.0", own), release("0.16.0", own), release("0.15.9", own));
    let (url, sha) = character_source(&list, "0.16.0", "bal").unwrap();
    assert_eq!((url.as_str(), sha.as_str()), ("https://github.com/etiyar/My-fellows/releases/download/android-v0.16.0/bal.karakter", digest.as_str()));
    assert!(character_source(&list, "0.16.3", "bal").unwrap().0.contains("v0.16.0"), "a release without the file falls back");
    assert!(character_source(&list, "0.15.0", "bal").is_err(), "never a newer one");
    assert!(character_source(&list, "0.16.0", "ejderya").is_err() && character_source(&list, "0.16.0", "../bal").is_err());
    assert!(character_source(&format!("[{}]", release("0.16.0", "https://example.com/x")), "0.16.0", "bal").is_err());
    assert!(character_source(&list.replace("sha256:", "md5:"), "0.16.0", "bal").is_err());
}

#[test]
fn the_mac_takes_only_mac_releases() {
    use kedi_core::guncelleme::mac_update;
    let sum = "ab".repeat(32);
    let release = |tag: &str, file: &str| {
        format!(
            r#"{{"tag_name":"{tag}","prerelease":true,"assets":[{{"name":"{file}","browser_download_url":"https://github.com/etiyar/My-fellows/releases/download/{tag}/{file}","digest":"sha256:{sum}"}}]}}"#
        )
    };
    let list = format!("[{},{},{}]", release("android-v9.0.0", "MyFellows-android-v9.0.0.apk"), release("mac-v0.18.1", "MyFellows-mac.zip"), release("mac-v0.18.0", "MyFellows-mac.zip"));
    let found = mac_update(&list, "0.18.0").unwrap().unwrap();
    assert_eq!((found.version.as_str(), found.sha256.as_str()), ("0.18.1", sum.as_str()));
    assert!(found.url.ends_with("/mac-v0.18.1/MyFellows-mac.zip"));
    assert_eq!(mac_update(&list, "0.18.1").unwrap(), None);
}
