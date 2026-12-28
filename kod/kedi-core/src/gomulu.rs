//! Exe içine gömülü varsayılan karakterleri (Hanım, Refik) `kediler` klasörüne açar.
//!
//! Gömülü zip'in içinde her karakter `<anahtar>/kedi.json`, `<anahtar>/paketler/temel/...` olarak durur.
//! Açma kuralları (kullanıcının dosyalarına zarar vermemek için):
//! - `.gomulu_surum` dosyası yoksa (ilk kurulum): yalnız eksik karakterler açılır, var olana dokunulmaz.
//! - Dosya var ve sürüm farklıysa (uygulama güncellendi): yalnız diskte zaten bulunan gömülü karakterler
//!   yenisiyle değiştirilir (eskisi `onceki` klasörüne gider). `.karakter` dosyasından kurulan karaktere
//!   dokunulmaz. Kaldırılan karakter geri gelmez; sürümle yeni gelen karakter kurulur.
//! - Sürüm aynıysa hiçbir şey yapılmaz.
//!   Ayarlar (`kedi_ayarlar.json`) ayrı dosyadır, hiçbir zaman değişmez.

use crate::karakter::{allowed_in_pack, key_from_name};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

pub const STAMP_FILE: &str = ".gomulu_surum";
/// Bugüne dek gömülü gelmiş karakterler: listede olmayan yeni karakter güncellemede de kurulur.
const BILINEN_FILE: &str = ".gomulu_bilinen";
const MAX_FILE: u64 = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 2000;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SeedReport {
    /// Yeni kurulan karakterler.
    pub installed: Vec<String>,
    /// Yeni sürümle değiştirilen karakterler.
    pub updated: Vec<String>,
    /// Açılamayanlar: (anahtar, neden). Bu durumda sürüm damgası yazılmaz, sonraki açılışta yeniden denenir.
    pub failed: Vec<(String, String)>,
}

fn read_limited<R: Read>(r: R) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    r.take(MAX_FILE + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    if buf.len() as u64 > MAX_FILE {
        return Err("dosya çok büyük".into());
    }
    Ok(buf)
}

type Packs = BTreeMap<String, Vec<(String, Vec<u8>)>>;

fn parse(zip_bytes: &[u8]) -> Result<Packs, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|e| e.to_string())?;
    if zip.len() > MAX_ENTRIES {
        return Err("gömülü paket beklenenden büyük".into());
    }
    let mut packs: Packs = BTreeMap::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let full = entry.name().to_string();
        let Some((key, rest)) = full.split_once('/') else {
            return Err(format!("beklenmeyen kayıt: {full}"));
        };
        if key_from_name(key).as_deref() != Some(key) || !allowed_in_pack(rest) {
            return Err(format!("izin verilmeyen kayıt: {full}"));
        }
        packs.entry(key.to_string()).or_default().push((rest.to_string(), read_limited(entry)?));
    }
    Ok(packs)
}

fn write_pack(root: &Path, key: &str, files: &[(String, Vec<u8>)], replace: bool) -> std::io::Result<()> {
    let target = root.join(key);
    let tmp = root.join(format!(".{key}.yeni"));
    let old = root.join(format!(".{key}.eski"));
    let _ = fs::remove_dir_all(&tmp);
    let _ = fs::remove_dir_all(&old);
    let build = || -> std::io::Result<()> {
        for (name, data) in files {
            let p = tmp.join(name);
            if let Some(d) = p.parent() {
                fs::create_dir_all(d)?;
            }
            fs::write(p, data)?;
        }
        // Yapım zamanı: bundan eski bir .karakter dosyası "güncelleme" diye önerilmez (karakter::update_info).
        if !files.iter().any(|(n, _)| n == "karakter.json") {
            let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            fs::write(tmp.join("karakter.json"), format!("{{\"anahtar\":\"{key}\",\"gomulu\":true,\"yapim\":{simdi}}}"))?;
        }
        Ok(())
    };
    if let Err(e) = build() {
        let _ = fs::remove_dir_all(&tmp);
        return Err(e);
    }
    if replace {
        fs::rename(&target, &old)?;
        if let Err(e) = fs::rename(&tmp, &target) {
            let _ = fs::rename(&old, &target); // eskiyi geri koy
            let _ = fs::remove_dir_all(&tmp);
            return Err(e);
        }
        // Eski paket silinmez: elle değiştirilmiş bir şey varsa `onceki` klasöründe durur.
        let yedek = root.with_file_name("onceki").join(key);
        let _ = fs::remove_dir_all(&yedek);
        if fs::create_dir_all(root.with_file_name("onceki")).is_err() || fs::rename(&old, &yedek).is_err() {
            let _ = fs::remove_dir_all(&old);
        }
        Ok(())
    } else {
        fs::rename(&tmp, &target).inspect_err(|_| {
            let _ = fs::remove_dir_all(&tmp);
        })
    }
}

fn istege_bagli(files: &[(String, Vec<u8>)]) -> bool {
    files.iter().any(|(n, v)| {
        n == "kedi.json"
            && serde_json::from_slice::<serde_json::Value>(v).is_ok_and(|j| j["baslangicta_kapali"] == true)
    })
}

/// Kurulu karakter kullanıcının yüklediği bir dosyadan mı (karakter.json var, "gomulu" işareti yok)?
fn kullanicinin(dir: &Path) -> bool {
    fs::read(dir.join("karakter.json"))
        .ok()
        .and_then(|v| serde_json::from_slice::<serde_json::Value>(&v).ok())
        .is_some_and(|j| j["gomulu"] != true)
}

/// Writes `karakterler/<key>.karakter` when the built-in pack brings something the installed character
/// lacks; the settings window then asks "Update?". The installed character never changes by itself.
/// A waiting file is kept only if it brings all of that too; otherwise it moves to `onceki/`.
fn oner(root: &Path, key: &str, files: &[(String, Vec<u8>)]) -> std::io::Result<()> {
    let dir = root.join(key);
    if brings_all(files, |n| fs::read(dir.join(n)).ok()) {
        return Ok(());
    }
    let klasor = root.with_file_name("karakterler");
    let hedef = klasor.join(format!("{key}.karakter"));
    if hedef.exists() {
        let waiting = crate::karakter::read_package(&hedef).ok().map(|p| p.files);
        let complete = waiting
            .is_some_and(|w| brings_all(files, |n| w.iter().find(|(m, _)| m == n).map(|(_, d)| d.clone())));
        if complete && crate::karakter::update_info(&hedef, root).is_some() {
            return Ok(());
        }
        if !complete {
            let aside = root.with_file_name("onceki");
            fs::create_dir_all(&aside)?;
            fs::rename(&hedef, aside.join(format!("{key}.karakter")))?;
        }
    }
    fs::create_dir_all(&klasor)?;
    let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let kimlik = format!("{{\"anahtar\":\"{key}\",\"bicim\":1,\"yapim\":{simdi}}}");
    let tmp = klasor.join(format!(".{key}.yazilan"));
    let mut z = zip::ZipWriter::new(fs::File::create(&tmp)?);
    let secenek = zip::write::SimpleFileOptions::default();
    let kayitlar = files.iter().filter(|(n, _)| n != "karakter.json").map(|(n, v)| (n.as_str(), v.as_slice()));
    for (ad, veri) in kayitlar.chain([("karakter.json", kimlik.as_bytes())]) {
        z.start_file(ad, secenek).map_err(std::io::Error::other)?;
        std::io::Write::write_all(&mut z, veri)?;
    }
    z.finish().map_err(std::io::Error::other)?;
    fs::rename(&tmp, &hedef)
}

/// True if `other` has every file of the built-in pack and every key of its `kedi.json`.
fn brings_all(files: &[(String, Vec<u8>)], other: impl Fn(&str) -> Option<Vec<u8>>) -> bool {
    let keys = |d: &[u8]| -> Vec<String> {
        serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(d)
            .map(|m| m.into_iter().map(|(k, _)| k).filter(|k| k != "baslangicta_kapali").collect())
            .unwrap_or_default()
    };
    files.iter().filter(|(n, _)| n != "karakter.json").all(|(n, data)| {
        other(n).is_some_and(|found| n != "kedi.json" || {
            let have = keys(&found);
            keys(data).iter().all(|k| have.contains(k))
        })
    })
}

/// Gömülü zip'teki karakter anahtarları (kabuk bunları "kaldırılamaz" sayar).
pub fn keys(zip_bytes: &[u8]) -> Vec<String> {
    parse(zip_bytes).map(|p| p.into_keys().collect()).unwrap_or_default()
}

/// Gömülü paketleri `root` altına kurar ya da günceller. `version`: uygulama sürümü.
pub fn seed(zip_bytes: &[u8], root: &Path, version: &str) -> SeedReport {
    let mut report = SeedReport::default();
    let stamp_path = root.join(STAMP_FILE);
    let stamp = fs::read_to_string(&stamp_path).ok().map(|s| s.trim().to_string());
    if stamp.as_deref() == Some(version) {
        return report;
    }
    let packs = match parse(zip_bytes) {
        Ok(p) => p,
        Err(e) => {
            report.failed.push(("*".into(), e));
            return report;
        }
    };
    if let Err(e) = fs::create_dir_all(root) {
        report.failed.push(("*".into(), format!("klasör oluşturulamadı: {e}")));
        return report;
    }
    let bilinen = fs::read_to_string(root.join(BILINEN_FILE)).ok();
    for (key, files) in &packs {
        let bilinir = match &bilinen {
            Some(l) => l.lines().any(|s| s == key),
            // Liste yoksa (eski kurulum): isteğe bağlı gelenler yeni sayılır.
            None => !istege_bagli(files),
        };
        let exists = root.join(key).exists();
        let replace = match (&stamp, exists) {
            (None, true) => continue,       // ilk kurulum: var olana dokunma
            (None, false) => false,         // ilk kurulum: eksik olanı kur
            (Some(_), true) if kullanicinin(&root.join(key)) => {
                // .karakter ile kurulmuş: dokunma. Uygulamayla yeni çizim geldiyse güncellemeyi öner.
                if let Err(e) = oner(root, key, files) {
                    report.failed.push((key.clone(), e.to_string()));
                }
                continue;
            }
            (Some(_), true) => true,        // güncelleme: diskteki gömülüyü yenile
            (Some(_), false) if !bilinir => false, // bu sürümle yeni gelen karakter
            (Some(_), false) => continue,   // güncelleme: kullanıcı kaldırmış, geri getirme
        };
        match write_pack(root, key, files, replace) {
            Ok(()) if replace => report.updated.push(key.clone()),
            Ok(()) => report.installed.push(key.clone()),
            Err(e) => report.failed.push((key.clone(), e.to_string())),
        }
    }
    if report.failed.is_empty() {
        let mut l: Vec<&str> = bilinen.iter().flat_map(|l| l.lines()).chain(packs.keys().map(String::as_str)).collect();
        l.sort_unstable();
        l.dedup();
        let _ = fs::write(root.join(BILINEN_FILE), l.join("\n"));
        if let Err(e) = fs::write(&stamp_path, version) {
            report.failed.push(("*".into(), format!("sürüm damgası yazılamadı: {e}")));
        }
    }
    report
}
