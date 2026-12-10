//! `.karakter` dosyalarını (tek dosyalık karakter paketi, aslında zip) `kediler/<anahtar>/` altına açar.
//!
//! Paket içeriği: `kedi.json`, `paketler/temel/runtime.json`, `paketler/temel/sheets/*.png`.
//! Dışarıdan gelen dosya güvenilmez sayılır: yalnız bu üç türde, bilinen adlarla, sınırlı boyutta
//! dosya kabul edilir; var olan bir karakterin üstüne hiçbir zaman yazılmaz.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_ENTRIES: usize = 120;
const MAX_FILE: u64 = 8 * 1024 * 1024;
const MAX_TOTAL: u64 = 64 * 1024 * 1024;
const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, PartialEq, Eq)]
pub enum ImportStatus {
    Imported,
    /// Aynı anahtarlı karakter zaten kurulu; dokunulmadı.
    AlreadyInstalled,
    Rejected(String),
}

#[derive(Debug)]
pub struct ImportReport {
    pub file: PathBuf,
    pub key: String,
    pub status: ImportStatus,
}

/// Dosya adından (uzantısız) güvenli karakter anahtarı: küçük harf, rakam, `_`, `-`.
pub fn key_from_name(stem: &str) -> Option<String> {
    let k: String = stem.to_lowercase();
    let ok = !k.is_empty()
        && k.len() <= 40
        && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        && !k.starts_with('-');
    ok.then_some(k)
}

fn allowed(name: &str) -> bool {
    if name.contains('\\') || name.starts_with('/') || name.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return false;
    }
    match name {
        "kedi.json" | "paketler/temel/runtime.json" => true,
        _ => {
            let Some(rest) = name.strip_prefix("paketler/temel/sheets/") else { return false };
            rest.ends_with(".png")
                && rest.len() <= 60
                && !rest.contains('/')
                && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
        }
    }
}

fn read_limited<R: Read>(r: R, limit: u64) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    r.take(limit + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    if buf.len() as u64 > limit {
        return Err("dosya çok büyük".into());
    }
    Ok(buf)
}

/// Tek bir `.karakter` dosyasını `kediler_root/<anahtar>/` altına açar.
pub fn import_file(file: &Path, kediler_root: &Path) -> ImportReport {
    let key = file
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(key_from_name)
        .unwrap_or_default();
    let reject = |why: &str| ImportReport {
        file: file.to_path_buf(),
        key: key.clone(),
        status: ImportStatus::Rejected(why.to_string()),
    };
    if key.is_empty() {
        return reject("dosya adı yalnız küçük harf, rakam, _ ve - içermeli");
    }
    let target = kediler_root.join(&key);
    if target.exists() {
        return ImportReport { file: file.to_path_buf(), key, status: ImportStatus::AlreadyInstalled };
    }
    let Ok(f) = fs::File::open(file) else { return reject("dosya açılamadı") };
    let Ok(mut zip) = zip::ZipArchive::new(f) else { return reject("geçerli bir zip değil") };
    if zip.len() == 0 || zip.len() > MAX_ENTRIES {
        return reject("dosya sayısı uygun değil");
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let Ok(entry) = zip.by_index(i) else { return reject("bozuk kayıt") };
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        if !allowed(&name) {
            return reject(&format!("izin verilmeyen dosya: {name}"));
        }
        if entry.size() > MAX_FILE {
            return reject(&format!("çok büyük dosya: {name}"));
        }
        let data = match read_limited(entry, MAX_FILE) {
            Ok(d) => d,
            Err(e) => return reject(&format!("{name}: {e}")),
        };
        total += data.len() as u64;
        if total > MAX_TOTAL {
            return reject("toplam boyut çok büyük");
        }
        if name.ends_with(".png") && !data.starts_with(&PNG_MAGIC) {
            return reject(&format!("{name} gerçek bir PNG değil"));
        }
        if name.ends_with(".json") && serde_json::from_slice::<serde_json::Value>(&data).is_err() {
            return reject(&format!("{name} geçerli JSON değil"));
        }
        files.push((name, data));
    }
    let Some((_, rt)) = files.iter().find(|(n, _)| n == "paketler/temel/runtime.json") else {
        return reject("runtime.json yok");
    };
    let rt: serde_json::Value = serde_json::from_slice(rt).unwrap_or_default();
    if !rt.get("clips").map_or(false, |c| c.is_object()) {
        return reject("runtime.json içinde clips yok");
    }
    // Önce geçici klasöre yaz, sonra yerine taşı: yarım karakter kalmasın.
    let tmp = kediler_root.join(format!(".{key}.yeni"));
    let _ = fs::remove_dir_all(&tmp);
    let write = || -> std::io::Result<()> {
        for (name, data) in &files {
            let p = tmp.join(name);
            if let Some(d) = p.parent() {
                fs::create_dir_all(d)?;
            }
            fs::write(p, data)?;
        }
        fs::rename(&tmp, &target)
    };
    if let Err(e) = write() {
        let _ = fs::remove_dir_all(&tmp);
        return reject(&format!("yazılamadı: {e}"));
    }
    ImportReport { file: file.to_path_buf(), key, status: ImportStatus::Imported }
}

/// `dir` içindeki tüm `*.karakter` dosyalarını içe aktarır. Klasör yoksa boş döner.
pub fn import_dir(dir: &Path, kediler_root: &Path) -> Vec<ImportReport> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()).map_or(false, |e| e.eq_ignore_ascii_case("karakter")))
        .collect();
    files.sort();
    files.iter().map(|f| import_file(f, kediler_root)).collect()
}
