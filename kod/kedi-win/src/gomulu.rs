//! Exe içine gömülü Hanım, Refik, Bal, Ejderya ve Berk (bkz. build.rs). İlk açılışta exe yanındaki `kediler` klasörüne açılır.
//! Bu dosya her platformda derlenir, böylece Linux'ta da tür denetimine girer.

#![cfg_attr(not(windows), allow(dead_code))]

use std::path::Path;

static VARSAYILAN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/varsayilan_karakterler.zip"));

/// Uygulama sürümü: sürüm değişince gömülü karakterler yenilenir.
pub const SURUM: &str = env!("CARGO_PKG_VERSION");

/// Gömülü karakterleri `root` altına kurar ya da günceller. Her sonucu `log`'a yazar.
pub fn kur(root: &Path, log: &dyn Fn(&str)) {
    let r = kedi_core::gomulu::seed(VARSAYILAN, root, SURUM);
    for k in &r.installed {
        log(&format!("varsayılan karakter kuruldu: {k}"));
    }
    for k in &r.updated {
        log(&format!("varsayılan karakter güncellendi: {k}"));
    }
    for (k, why) in &r.failed {
        log(&format!("varsayılan karakter kurulamadı ({k}): {why}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gomulu_paket_dort_karakteri_tam_olarak_icerir() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("kediler");
        let r = kedi_core::gomulu::seed(VARSAYILAN, &root, "test");
        assert!(r.failed.is_empty(), "{:?}", r.failed);
        assert_eq!(r.installed, vec!["bal", "berk", "ejderya", "hanim", "refik"]);
        let pets = kedi_core::pet::PetInfo::discover(&root);
        assert_eq!(pets.len(), r.installed.len());
        // Her klibin sheet'i diskte var mı (runtime.json ile sheets tutarlı)?
        for p in &pets {
            let (_pack, warns) = kedi_core::pack::Pack::load(&root.join(&p.key).join("paketler").join("temel"));
            assert!(warns.is_empty(), "{}: {warns:?}", p.key);
        }
    }
}
