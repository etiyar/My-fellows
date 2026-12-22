//! `.karakter` dosyalarını (tek dosyalık karakter paketi, aslında zip) `kediler/<anahtar>/` altına açar.
//!
//! Paket içeriği: `kedi.json`, `karakter.json` (ad ve sürüm bilgisi), `paketler/temel/runtime.json`,
//! `paketler/temel/sheets/*.png`.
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
        && !k.starts_with('-')
        // Windows'un ayrılmış aygıt adları klasör olamaz.
        && !matches!(k.as_str(), "con" | "prn" | "aux" | "nul")
        && !(k.len() == 4 && (k.starts_with("com") || k.starts_with("lpt")) && k.as_bytes()[3].is_ascii_digit());
    ok.then_some(k)
}

/// Paket içindeki göreli dosya adı kabul edilir mi (`gomulu` modülü de kullanır).
pub(crate) fn allowed_in_pack(name: &str) -> bool {
    allowed(name)
}

fn allowed(name: &str) -> bool {
    if name.contains('\\') || name.starts_with('/') || name.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return false;
    }
    match name {
        "kedi.json" | "karakter.json" | "paketler/temel/runtime.json" => true,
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

/// Paketin kimliği: içindeki `karakter.json` "anahtar" alanı, yoksa dosya adı. İndirirken adı değişen
/// dosya ("ejderya (1).karakter") aynı karakter olarak tanınır.
pub fn package_key(file: &Path) -> Option<String> {
    let icten = || {
        if fs::metadata(file).ok()?.len() > MAX_TOTAL {
            return None;
        }
        let mut zip = zip::ZipArchive::new(fs::File::open(file).ok()?).ok()?;
        if zip.len() > MAX_ENTRIES {
            return None;
        }
        let data = read_limited(zip.by_name("karakter.json").ok()?, 64 * 1024).ok()?;
        let v: serde_json::Value = serde_json::from_slice(&data).ok()?;
        key_from_name(v.get("anahtar")?.as_str()?)
    };
    icten().or_else(|| file.file_stem().and_then(|s| s.to_str()).and_then(key_from_name))
}

/// Tek bir `.karakter` dosyasını `kediler_root/<anahtar>/` altına açar.
pub fn import_file(file: &Path, kediler_root: &Path) -> ImportReport {
    let key = package_key(file).unwrap_or_default();
    let reject = |why: &str| ImportReport {
        file: file.to_path_buf(),
        key: key.clone(),
        status: ImportStatus::Rejected(why.to_string()),
    };
    if key.is_empty() {
        return reject("dosya adı yalnız küçük harf, rakam, _ ve - içermeli");
    }
    let target = kediler_root.join(&key);
    // Eski sürüm karakteri dosya adıyla kurmuş olabilir: aynı dosyayı ikinci kez, başka adla kurma.
    let dosya_adiyla = file.file_stem().and_then(|s| s.to_str()).and_then(key_from_name);
    if target.exists() || dosya_adiyla.is_some_and(|a| kediler_root.join(a).exists()) {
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
    // Oturuş her karakterin temelidir: yoksa karakter görünmez olur ya da oturacakken yürür.
    if rt["clips"].get("sit_breath").is_none() {
        return reject("oturma klibi (sit_breath) yok");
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

/// `kediler_root/<anahtar>/` klasörünü tek dosyalık `.karakter` paketi olarak yazar.
/// `ozel` fotoğrafları gibi pakete ait olmayan hiçbir dosya girmez. Hedef dosya varsa üstüne yazılır.
pub fn export(kediler_root: &Path, key: &str, out: &Path) -> Result<(), String> {
    use std::io::Write;
    if key_from_name(key).as_deref() != Some(key) {
        return Err("geçersiz karakter anahtarı".into());
    }
    let dir = kediler_root.join(key);
    let sheets = dir.join("paketler/temel/sheets");
    let runtime = dir.join("paketler/temel/runtime.json");
    let runtime_bytes = fs::read(&runtime).map_err(|e| format!("runtime.json okunamadı: {e}"))?;
    let name = fs::read(dir.join("kedi.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string))
        .unwrap_or_else(|| key.to_string());
    let tmp = out.with_extension("karakter.yeni");
    let f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(f);
    let opt = zip::write::SimpleFileOptions::default();
    let mut put = |name: &str, data: &[u8]| -> Result<(), String> {
        z.start_file(name, opt).map_err(|e| e.to_string())?;
        z.write_all(data).map_err(|e| e.to_string())
    };
    let info = serde_json::json!({ "ad": name, "anahtar": key, "bicim": 1 });
    put("karakter.json", info.to_string().as_bytes())?;
    if let Ok(b) = fs::read(dir.join("kedi.json")) {
        put("kedi.json", &b)?;
    }
    put("paketler/temel/runtime.json", &runtime_bytes)?;
    let mut names: Vec<_> = fs::read_dir(&sheets)
        .map_err(|e| format!("sheets okunamadı: {e}"))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |x| x == "png"))
        .collect();
    names.sort_by_key(|e| e.file_name());
    for e in names {
        let n = format!("paketler/temel/sheets/{}", e.file_name().to_string_lossy());
        put(&n, &fs::read(e.path()).map_err(|e| e.to_string())?)?;
    }
    z.finish().map_err(|e| e.to_string())?;
    fs::rename(&tmp, out).map_err(|e| e.to_string())
}

/// Karakteri silmeden kenara taşır: `kediler_root/<anahtar>` -> `removed_root/<anahtar>` (varsa
/// sonuna sayı eklenir). Geri almak için klasörü `kediler` altına geri taşımak yeter.
pub fn remove(kediler_root: &Path, key: &str, removed_root: &Path) -> Result<PathBuf, String> {
    if key_from_name(key).as_deref() != Some(key) {
        return Err("geçersiz karakter anahtarı".into());
    }
    let from = kediler_root.join(key);
    if !from.join("paketler/temel/runtime.json").exists() {
        return Err("böyle bir karakter yok".into());
    }
    fs::create_dir_all(removed_root).map_err(|e| e.to_string())?;
    let mut to = removed_root.join(key);
    let mut n = 2;
    while to.exists() {
        to = removed_root.join(format!("{key}-{n}"));
        n += 1;
    }
    fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(to)
}

/// Karakterin `.karakter` dosyası `dir` içinde duruyorsa onu da kenara taşır; yoksa açılışta
/// `import_dir` karakteri yeniden kurardı. Taşınan yolu döndürür (dosya yoksa `None`).
pub fn move_export_aside(dir: &Path, key: &str, removed_root: &Path) -> Option<PathBuf> {
    if key_from_name(key).as_deref() != Some(key) {
        return None;
    }
    // Aynı kimlikte birden çok dosya olabilir ("ejderya (1).karakter"): hepsi taşınır, yoksa açılışta yeniden kurulurdu.
    let mut dosyalar: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().map_or(false, |e| e.eq_ignore_ascii_case("karakter")))
        .filter(|p| {
            package_key(p).as_deref() == Some(key)
                || p.file_stem().and_then(|s| s.to_str()).and_then(key_from_name).as_deref() == Some(key)
        })
        .collect();
    dosyalar.sort();
    let mut ilk = None;
    for from in dosyalar {
        fs::create_dir_all(removed_root).ok()?;
        let mut to = removed_root.join(format!("{key}.karakter"));
        let mut n = 2;
        while to.exists() {
            to = removed_root.join(format!("{key}-{n}.karakter"));
            n += 1;
        }
        if fs::rename(&from, &to).is_ok() {
            ilk.get_or_insert(to);
        }
    }
    ilk
}

/// Kaldırılmış karakterlerin klasör adları (sıralı). Yalnız geçerli karakter klasörleri sayılır.
pub fn list_removed(removed_root: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(removed_root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("paketler/temel/runtime.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Kaldırılmış karakteri `kediler` altına geri koyar. `name` kaldırılanlar klasöründeki ad
/// ("pamuk" ya da çakışma son eki taşıyan "pamuk-2"). Asıl anahtar boşsa o kullanılır, aksi halde hata.
/// Başarıda yeni anahtarı döndürür.
pub fn restore(removed_root: &Path, name: &str, kediler_root: &Path) -> Result<String, String> {
    if name.contains(['/', '\\']) || name == ".." || name == "." || name.is_empty() {
        return Err("geçersiz ad".into());
    }
    let from = removed_root.join(name);
    if !from.join("paketler/temel/runtime.json").exists() {
        return Err("böyle bir kaldırılmış karakter yok".into());
    }
    // "pamuk-2" -> "pamuk" (çakışma eki), değilse adın kendisi.
    let base = match name.rsplit_once('-') {
        Some((b, n)) if n.chars().all(|c| c.is_ascii_digit()) && key_from_name(b).as_deref() == Some(b) => b,
        _ => name,
    };
    let key = if key_from_name(name).as_deref() == Some(name) && !kediler_root.join(name).exists() {
        name.to_string()
    } else {
        base.to_string()
    };
    if key_from_name(&key).as_deref() != Some(key.as_str()) {
        return Err("geçersiz karakter anahtarı".into());
    }
    let to = kediler_root.join(&key);
    if to.exists() {
        return Err(format!("{key} zaten kurulu"));
    }
    fs::create_dir_all(kediler_root).map_err(|e| e.to_string())?;
    fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(key)
}
