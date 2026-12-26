//! `karakterler` klasörünü izler: yeni ya da değişen `.karakter` dosyası, boyutu ve tarihi iki
//! bakışta aynı kalınca (kopyalama bitti) bir kez kurulur. Her dosya sürümü yalnız bir kez denenir;
//! reddedilen dosya değişmedikçe yeniden denenmez ve günlüğe yeniden yazılmaz.
//! Platformdan bağımsız, Linux'ta da derlenip sınanır.

#![cfg_attr(not(windows), allow(dead_code))]

use kedi_core::dil::tf;
use kedi_core::karakter::{import_file, update_info, ImportStatus, Update};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

type Sig = (u64, Option<SystemTime>);

#[derive(Default)]
pub struct Watcher {
    /// Dosya -> (son görülen boyut ve tarih, bu haliyle denendi mi).
    seen: BTreeMap<PathBuf, (Sig, bool)>,
    /// Reddedilen dosyalar ve nedenleri.
    rejected: BTreeMap<PathBuf, String>,
    /// Installed, but with something the user should know.
    remarks: BTreeMap<PathBuf, String>,
    /// Kurulu karakterin başka sürümü: kullanıcıya sorulur.
    updates: BTreeMap<PathBuf, Update>,
}

fn list(dir: &Path) -> Vec<(PathBuf, Sig)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<(PathBuf, Sig)> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("karakter")))
        .filter_map(|p| {
            let m = std::fs::metadata(&p).ok()?;
            m.is_file().then(|| (p, (m.len(), m.modified().ok())))
        })
        .collect();
    v.sort();
    v
}

impl Watcher {
    /// Açılışta: klasördeki her dosyayı beklemeden dener. Zaten kurulu olanlar sessiz geçilir.
    pub fn scan_now(&mut self, dir: &Path, root: &Path, log: &dyn Fn(&str)) -> Vec<String> {
        let mut new = Vec::new();
        for (file, sig) in list(dir) {
            self.try_file(file, sig, root, log, false, &mut new);
        }
        new
    }

    /// Bir bakış. Yeni kurulan karakterlerin anahtarlarını döndürür.
    pub fn poll(&mut self, dir: &Path, root: &Path, log: &dyn Fn(&str)) -> Vec<String> {
        let now = list(dir);
        self.seen.retain(|p, _| now.iter().any(|(f, _)| f == p));
        self.rejected.retain(|p, _| now.iter().any(|(f, _)| f == p));
        self.remarks.retain(|p, _| now.iter().any(|(f, _)| f == p));
        self.updates.retain(|p, _| now.iter().any(|(f, _)| f == p));
        let mut new = Vec::new();
        for (file, sig) in now {
            match self.seen.get(&file) {
                Some((old, true)) if *old == sig => {}
                Some((old, false)) if *old == sig && sig.0 > 0 => self.try_file(file, sig, root, log, true, &mut new),
                _ => {
                    self.seen.insert(file, (sig, false));
                }
            }
        }
        new
    }

    fn try_file(&mut self, file: PathBuf, sig: Sig, root: &Path, log: &dyn Fn(&str), dropped: bool, new: &mut Vec<String>) {
        // Başka süreç dosyayı hâlâ tutuyorsa sonraki bakışta yeniden denenir.
        if std::fs::File::open(&file).is_err() && dropped {
            return;
        }
        self.seen.insert(file.clone(), (sig, true));
        self.updates.remove(&file);
        self.rejected.remove(&file);
        self.remarks.remove(&file);
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let r = import_file(&file, root);
        match r.status {
            ImportStatus::Imported => {
                log(&format!("karakter kuruldu: {}", r.key));
                for f in &r.skipped {
                    log(&format!("  unknown file left out: {f}"));
                }
                for c in &r.lost_clips {
                    log(&format!("  clip left out: {c}"));
                }
                if let Some(remark) = r.remark() {
                    self.remarks.insert(file, format!("{name}: {remark}"));
                }
                new.push(r.key);
            }
            // Aynı karakter kurulu. Atılan dosya farklıysa sorulur, aynıysa söylenir. Açılışta aynı dosyanın durması
            // olağandır; orada yalnız kesin yeni sürüm sorulur.
            ImportStatus::AlreadyInstalled => match update_info(&file, root) {
                Some(u) if dropped || u.newer => {
                    self.updates.insert(file, u);
                }
                _ if dropped => {
                    self.rejected.insert(file, format!("{name}: {}", tf("{} zaten kurulu", &[&r.key])));
                }
                _ => {}
            },
            ImportStatus::Rejected(why) => {
                log(&format!("karakter kurulamadı ({}): {why}", file.display()));
                self.rejected.insert(file, format!("{name}: {why}"));
            }
        }
    }

    /// Kullanıcının kararını bekleyen güncellemeler.
    pub fn updates(&self) -> Vec<Update> {
        let mut v: Vec<Update> = Vec::new();
        for u in self.updates.values() {
            if !v.iter().any(|x| x.key == u.key) {
                v.push(u.clone());
            }
        }
        v
    }

    /// Kullanıcı karar verdi: sorudan düşürür, güncellenecek dosyayı döndürür (aynı karakterden birkaç dosya varsa
    /// en son değişeni).
    pub fn take_update(&mut self, key: &str) -> Option<PathBuf> {
        let dosya = self.updates.iter().filter(|(_, u)| u.key == key).map(|(p, _)| p.clone()).max_by_key(|p| self.seen.get(p).and_then(|s| s.0 .1));
        self.updates.retain(|_, u| u.key != key);
        dosya
    }

    /// What to show in the panel: files that were refused first, then remarks, three lines at most.
    pub fn message(&self) -> String {
        let refused = self.status();
        refused.lines().chain(self.remarks.values().map(String::as_str)).take(3).collect::<Vec<_>>().join("\n")
    }

    /// Panelde gösterilecek yazı: en çok üç dosya, her biri bir satır.
    pub fn status(&self) -> String {
        self.rejected.values().take(3).cloned().collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Gerçek bir `.karakter` dosyasının baytları (depodaki Hanım'dan).
    fn pack_bytes(d: &Path) -> Vec<u8> {
        // Kimlik paketin içindedir: `pamuk` olarak dışa aktarmak için Hanım `pamuk` klasörüne kopyalanır.
        let kaynak = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler/hanim");
        let kediler = d.join("kaynak");
        let sheets = "paketler/temel/sheets";
        std::fs::create_dir_all(kediler.join("pamuk").join(sheets)).unwrap();
        for f in ["kedi.json", "paketler/temel/runtime.json", "paketler/temel/sheets/sit_breath.png"] {
            std::fs::copy(kaynak.join(f), kediler.join("pamuk").join(f)).unwrap();
        }
        let out = d.join("ornek.zip");
        kedi_core::karakter::export(&kediler, "pamuk", &out).unwrap();
        std::fs::read(out).unwrap()
    }

    #[test]
    fn yarim_dosya_beklenir_tamamlaninca_bir_kez_kurulur() {
        let d = tempfile::tempdir().unwrap();
        let (dir, root) = (d.path().join("karakterler"), d.path().join("kediler"));
        std::fs::create_dir_all(&dir).unwrap();
        let data = pack_bytes(d.path());
        let mut w = Watcher::default();
        let quiet = |_: &str| {};
        let f = dir.join("pamuk.karakter");
        std::fs::write(&f, &data[..100]).unwrap();
        assert!(w.poll(&dir, &root, &quiet).is_empty(), "ilk bakışta denenmez");
        assert!(w.status().is_empty());
        std::fs::write(&f, &data).unwrap();
        assert!(w.poll(&dir, &root, &quiet).is_empty(), "boyut değişti, bekle");
        assert_eq!(w.poll(&dir, &root, &quiet), vec!["pamuk"]);
        assert!(w.poll(&dir, &root, &quiet).is_empty(), "var olan yeniden kurulmaz");
        assert!(w.status().is_empty());
    }

    #[test]
    fn bozuk_dosya_bir_kez_denenir_neden_gosterilir() {
        let d = tempfile::tempdir().unwrap();
        let (dir, root) = (d.path().join("karakterler"), d.path().join("kediler"));
        std::fs::create_dir_all(&dir).unwrap();
        let lines = RefCell::new(Vec::new());
        let log = |m: &str| lines.borrow_mut().push(m.to_string());
        let mut w = Watcher::default();
        let f = dir.join("bozuk.karakter");
        std::fs::write(&f, b"zip degil").unwrap();
        for _ in 0..5 {
            assert!(w.poll(&dir, &root, &log).is_empty());
        }
        assert_eq!(lines.borrow().len(), 1);
        assert_eq!(w.status(), "bozuk.karakter: geçerli bir zip değil");
        // Düzeltilen dosya yeniden denenir; silinen dosyanın yazısı kalkar.
        std::fs::write(&f, pack_bytes(d.path())).unwrap();
        w.poll(&dir, &root, &log);
        assert_eq!(w.poll(&dir, &root, &log), vec!["pamuk"], "kimlik paketin içinden gelir");
        assert!(w.status().is_empty());
        std::fs::write(dir.join("x.karakter"), b"abc").unwrap();
        w.poll(&dir, &root, &log);
        w.poll(&dir, &root, &log);
        std::fs::remove_file(dir.join("x.karakter")).unwrap();
        w.poll(&dir, &root, &log);
        assert!(w.status().is_empty());
    }

    #[test]
    fn farkli_surum_sorulur_onayla_degisir() {
        let d = tempfile::tempdir().unwrap();
        let (dir, root, onceki) = (d.path().join("karakterler"), d.path().join("kediler"), d.path().join("onceki"));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("pamuk.karakter");
        std::fs::write(&f, pack_bytes(d.path())).unwrap();
        let quiet = |_: &str| {};
        let mut w = Watcher::default();
        w.scan_now(&dir, &root, &quiet);
        // Kurulu olanın adı değişmiş: dosya artık farklı bir sürüm.
        std::fs::write(root.join("pamuk/kedi.json"), br#"{"name":"Eski"}"#).unwrap();
        let g = dir.join("pamuk (1).karakter");
        std::fs::rename(&f, &g).unwrap();
        for _ in 0..3 {
            assert!(w.poll(&dir, &root, &quiet).is_empty());
        }
        // Yapım zamanı aynı: güncelleme sayılmaz.
        assert!(w.updates().is_empty());
        std::fs::remove_file(root.join("pamuk/karakter.json")).unwrap();
        let mut w = Watcher::default();
        w.scan_now(&dir, &root, &quiet);
        assert_eq!(w.updates().len(), 1);
        assert!(std::fs::read_to_string(root.join("pamuk/kedi.json")).unwrap().contains("Eski"), "sormadan yazılmaz");
        let dosya = w.take_update("pamuk").unwrap();
        assert!(w.updates().is_empty());
        kedi_core::karakter::update_file(&dosya, &root, &onceki).unwrap();
        assert!(!std::fs::read_to_string(root.join("pamuk/kedi.json")).unwrap().contains("Eski"));
        assert!(std::fs::read_to_string(onceki.join("pamuk/kedi.json")).unwrap().contains("Eski"));
        for _ in 0..3 {
            assert!(w.poll(&dir, &root, &quiet).is_empty());
        }
        assert!(w.updates().is_empty());
    }

    #[test]
    fn kaldirilan_karakter_geri_gelmez() {
        let d = tempfile::tempdir().unwrap();
        let (dir, root, gone) = (d.path().join("karakterler"), d.path().join("kediler"), d.path().join("kaldirilan"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("pamuk.karakter"), pack_bytes(d.path())).unwrap();
        let quiet = |_: &str| {};
        let mut w = Watcher::default();
        assert_eq!(w.scan_now(&dir, &root, &quiet), vec!["pamuk"]);
        kedi_core::karakter::remove(&root, "pamuk", &gone).unwrap();
        kedi_core::karakter::move_export_aside(&dir, "pamuk", &gone).unwrap();
        for _ in 0..3 {
            assert!(w.poll(&dir, &root, &quiet).is_empty());
        }
        assert!(!root.join("pamuk").exists());
    }
}
