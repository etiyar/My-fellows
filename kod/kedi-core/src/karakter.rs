//! `.karakter` dosyalarını (tek dosyalık karakter paketi, aslında zip) `kediler/<anahtar>/` altına açar.
//!
//! Paket içeriği: `kedi.json`, `karakter.json` (ad ve sürüm bilgisi), `paketler/temel/runtime.json`,
//! `paketler/temel/sheets/*.png`.
//! A file from outside is not trusted: only known names of limited size reach the disk, and an installed
//! character is only replaced by `update_file`.
//! `ek/` holds PNG and JSON files of later versions: kept and exported again, not used. Any other unknown
//! file is left out and reported. A name that leaves the folder rejects the whole package.

use crate::dil::{t, tf};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The newest package format this version can read (`bicim` in `karakter.json`).
pub const FORMAT: u64 = 1;
const MAX_ENTRIES: usize = 600;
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
    /// Files of the package that this version does not know; they were not written.
    pub skipped: Vec<String>,
    /// Clips that cannot be played, with the reason.
    pub lost_clips: Vec<String>,
}

impl ImportReport {
    /// What the user should know although the character was installed.
    pub fn remark(&self) -> Option<String> {
        (self.status == ImportStatus::Imported && !self.lost_clips.is_empty())
            .then(|| tf("{} hareket bozuk, atlandı", &[&self.lost_clips.len().to_string()]))
    }
}

/// Names that Windows keeps for devices, whatever comes after the dot.
fn is_device(stem: &str) -> bool {
    let k = stem.to_ascii_lowercase();
    matches!(k.as_str(), "con" | "prn" | "aux" | "nul") || k.len() == 4 && (k.starts_with("com") || k.starts_with("lpt")) && k.as_bytes()[3].is_ascii_digit()
}

/// Dosya adından (uzantısız) güvenli karakter anahtarı: küçük harf, rakam, `_`, `-`.
pub fn key_from_name(stem: &str) -> Option<String> {
    let k: String = stem.to_lowercase();
    let ok = !k.is_empty()
        && k.len() <= 40
        && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        && !k.starts_with('-')
        && !is_device(&k);
    ok.then_some(k)
}

/// Paket içindeki göreli dosya adı kabul edilir mi (`gomulu` modülü de kullanır).
pub(crate) fn allowed_in_pack(name: &str) -> bool {
    allowed(name)
}

/// Stays inside the folder of the character, whatever it is.
pub(crate) fn safe_path(name: &str) -> bool {
    !name.contains(['\\', ':', '\0']) && !name.split('/').any(|p| p.is_empty() || p == "." || p == "..")
}

fn plain_name(name: &str) -> bool {
    !is_device(name.split('.').next().unwrap_or("")) && name.len() <= 60 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
}

fn allowed(name: &str) -> bool {
    if !safe_path(name) {
        return false;
    }
    match name {
        "kedi.json" | "karakter.json" | "paketler/temel/runtime.json" => true,
        _ => {
            if let Some(rest) = name.strip_prefix("ek/") {
                return (rest.ends_with(".png") || rest.ends_with(".json")) && plain_name(rest);
            }
            name.strip_prefix("paketler/temel/sheets/").is_some_and(|rest| rest.ends_with(".png") && plain_name(rest))
        }
    }
}

fn read_limited<R: Read>(r: R, limit: u64) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    r.take(limit + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    if buf.len() as u64 > limit {
        return Err(t("dosya çok büyük").into());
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

type Dosyalar = Vec<(String, Vec<u8>)>;

/// A package that passed the checks.
pub(crate) struct Package {
    pub files: Dosyalar,
    pub skipped: Vec<String>,
    pub lost_clips: Vec<String>,
}

/// Opens and checks a package; writes nothing.
pub(crate) fn read_package(file: &Path) -> Result<Package, String> {
    let f = fs::File::open(file).map_err(|_| t("dosya açılamadı").to_string())?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| t("geçerli bir zip değil").to_string())?;
    if zip.len() == 0 || zip.len() > MAX_ENTRIES {
        return Err(t("dosya sayısı uygun değil").into());
    }
    // The format comes first: a newer package may break any rule below.
    if let Ok(info) = zip.by_name("karakter.json") {
        let info = read_limited(info, 64 * 1024)?;
        let format = serde_json::from_slice::<serde_json::Value>(&info).ok().and_then(|v| v.get("bicim").cloned());
        if format.is_some_and(|f| f.as_u64().is_none_or(|n| n > FORMAT)) {
            return Err(t("bu karakter daha yeni bir My Fellows istiyor").into());
        }
    }
    let mut files: Dosyalar = Vec::new();
    let mut skipped = Vec::new();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|_| t("bozuk kayıt").to_string())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        if !safe_path(&name) {
            return Err(tf("izin verilmeyen dosya: {}", &[&name]));
        }
        if !allowed(&name) {
            skipped.push(name);
            continue;
        }
        if entry.size() > MAX_FILE {
            return Err(tf("çok büyük dosya: {}", &[&name]));
        }
        let data = read_limited(entry, MAX_FILE).map_err(|e| format!("{name}: {e}"))?;
        total += data.len() as u64;
        if total > MAX_TOTAL {
            return Err(t("toplam boyut çok büyük").into());
        }
        if name.ends_with(".png") && !data.starts_with(&PNG_MAGIC) {
            return Err(tf("{} gerçek bir PNG değil", &[&name]));
        }
        if name.ends_with(".json") && serde_json::from_slice::<serde_json::Value>(&data).is_err() {
            return Err(tf("{} geçerli JSON değil", &[&name]));
        }
        files.push((name, data));
    }
    let Some((_, rt)) = files.iter().find(|(n, _)| n == "paketler/temel/runtime.json") else {
        return Err(t("runtime.json yok").into());
    };
    let parsed: serde_json::Value = serde_json::from_slice(rt).unwrap_or_default();
    if !parsed.get("clips").is_some_and(|c| c.is_object()) {
        return Err(t("runtime.json içinde clips yok").into());
    }
    // Every character needs its sitting clip: without it the pet is invisible or walks where it should sit.
    if parsed["clips"].get("sit_breath").is_none() {
        return Err(t("oturma klibi (sit_breath) yok").into());
    }
    let sheet = |name: &str| {
        let full = format!("paketler/temel/{name}");
        files.iter().find(|(n, _)| *n == full).map(|(_, d)| d.as_slice())
    };
    let bad = crate::pack::check(rt, sheet)?;
    if let Some((_, why)) = bad.iter().find(|(clip, _)| clip == "sit_breath") {
        return Err(tf("oturma resmi açılamadı: {}", &[why]));
    }
    let lost_clips = bad.into_iter().map(|(clip, why)| format!("{clip}: {why}")).collect();
    Ok(Package { files, skipped, lost_clips })
}

/// Dosyaları geçici klasöre yazar; yerine taşımak çağırana kalır (yarım karakter kalmasın).
fn write_temp(files: &Dosyalar, kediler_root: &Path, key: &str) -> Result<PathBuf, String> {
    let tmp = kediler_root.join(format!(".{key}.yeni"));
    let _ = fs::remove_dir_all(&tmp);
    let write = || -> std::io::Result<()> {
        for (name, data) in files {
            let p = tmp.join(name);
            if let Some(d) = p.parent() {
                fs::create_dir_all(d)?;
            }
            fs::write(p, data)?;
        }
        Ok(())
    };
    write().map(|_| tmp.clone()).map_err(|e| {
        let _ = fs::remove_dir_all(&tmp);
        tf("yazılamadı: {}", &[&e.to_string()])
    })
}

/// Tek bir `.karakter` dosyasını `kediler_root/<anahtar>/` altına açar.
pub fn import_file(file: &Path, kediler_root: &Path) -> ImportReport {
    let key = package_key(file).unwrap_or_default();
    let report = |status| ImportReport { file: file.to_path_buf(), key: key.clone(), status, skipped: Vec::new(), lost_clips: Vec::new() };
    if key.is_empty() {
        return report(ImportStatus::Rejected(t("dosya adı yalnız küçük harf, rakam, _ ve - içermeli").into()));
    }
    let target = kediler_root.join(&key);
    // Eski sürüm karakteri dosya adıyla kurmuş olabilir: aynı dosyayı ikinci kez, başka adla kurma.
    let dosya_adiyla = file.file_stem().and_then(|s| s.to_str()).and_then(key_from_name);
    if target.exists() || dosya_adiyla.is_some_and(|a| kediler_root.join(a).exists()) {
        // A damaged file says what is wrong with it instead of "already installed".
        return report(match read_package(file) {
            Ok(_) => ImportStatus::AlreadyInstalled,
            Err(e) => ImportStatus::Rejected(e),
        });
    }
    let package = match read_package(file) {
        Ok(p) => p,
        Err(e) => return report(ImportStatus::Rejected(e)),
    };
    let kur = || -> Result<(), String> {
        let tmp = write_temp(&package.files, kediler_root, &key)?;
        fs::rename(&tmp, &target).map_err(|e| {
            let _ = fs::remove_dir_all(&tmp);
            tf("yazılamadı: {}", &[&e.to_string()])
        })
    };
    match kur() {
        Ok(()) => ImportReport { skipped: package.skipped, lost_clips: package.lost_clips, ..report(ImportStatus::Imported) },
        Err(e) => report(ImportStatus::Rejected(e)),
    }
}

/// Kurulu bir karakterin elde bekleyen başka sürümü.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub key: String,
    /// Görünen ad.
    pub name: String,
    /// Yapım zamanından daha yeni olduğu kesin. Zaman yazılı değilse `false`.
    pub newer: bool,
}

/// `karakter.json` içindeki yapım zamanı (saniye).
fn built_at(info: &[u8]) -> Option<u64> {
    serde_json::from_slice::<serde_json::Value>(info).ok()?.get("yapim")?.as_u64()
}

/// Dosya, kurulu bir karakterin farklı bir sürümü mü? Aynıysa, bilinen biçimde daha eskiyse ya da
/// karakter kurulu değilse `None`. Hiçbir şey yazmaz.
pub fn update_info(file: &Path, kediler_root: &Path) -> Option<Update> {
    let key = package_key(file)?;
    let dir = kediler_root.join(&key);
    if !dir.join("paketler/temel/runtime.json").exists() {
        return None;
    }
    let files = read_package(file).ok()?.files;
    if files.iter().filter(|(n, _)| n != "karakter.json").all(|(n, d)| fs::read(dir.join(n)).is_ok_and(|e| e == *d)) {
        return None;
    }
    let yeni = files.iter().find(|(n, _)| n == "karakter.json").and_then(|(_, d)| built_at(d));
    let kurulu = fs::read(dir.join("karakter.json")).ok().and_then(|d| built_at(&d));
    let newer = match (yeni, kurulu) {
        (Some(y), Some(k)) if y <= k => return None,
        (Some(_), _) => true,
        _ => false,
    };
    let name = files
        .iter()
        .find(|(n, _)| n == "kedi.json")
        .and_then(|(_, d)| serde_json::from_slice::<serde_json::Value>(d).ok())
        .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string))
        .unwrap_or_else(|| key.clone());
    Some(Update { key, name, newer })
}

/// Kurulu karakteri dosyadaki sürümle değiştirir. Eskisi `backup_root/<anahtar>` altında durur (yalnız son
/// yedek saklanır). Yeni sürüm yazılamazsa eskisi yerinde kalır. Ayarlar anahtara bağlıdır, değişmez.
pub fn update_file(file: &Path, kediler_root: &Path, backup_root: &Path) -> Result<String, String> {
    let key = package_key(file).ok_or_else(|| t("geçersiz karakter anahtarı").to_string())?;
    let target = kediler_root.join(&key);
    if !target.exists() {
        return Err(t("böyle bir karakter yok").into());
    }
    let tmp = write_temp(&read_package(file)?.files, kediler_root, &key)?;
    let backup = backup_root.join(&key);
    let degistir = || -> std::io::Result<()> {
        fs::create_dir_all(backup_root)?;
        if backup.exists() {
            fs::remove_dir_all(&backup)?;
        }
        fs::rename(&target, &backup)?;
        fs::rename(&tmp, &target).inspect_err(|_| {
            let _ = fs::rename(&backup, &target);
        })
    };
    degistir().map_err(|e| {
        let _ = fs::remove_dir_all(&tmp);
        tf("yazılamadı: {}", &[&e.to_string()])
    })?;
    Ok(key)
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
        return Err(t("geçersiz karakter anahtarı").into());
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
    // Yapım zamanı pakette yazılıysa korunur: dışa aktarmak sürümü yenilemez.
    let simdi = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let yapim = fs::read(dir.join("karakter.json")).ok().and_then(|d| built_at(&d)).unwrap_or_else(simdi);
    let info = serde_json::json!({ "ad": name, "anahtar": key, "bicim": FORMAT, "yapim": yapim });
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
    // Files of a later version travel on with the character.
    let mut extra: Vec<_> = fs::read_dir(dir.join("ek")).into_iter().flatten().flatten().map(|e| e.path()).collect();
    extra.sort();
    for p in extra {
        let n = format!("ek/{}", p.file_name().unwrap_or_default().to_string_lossy());
        if allowed(&n) {
            put(&n, &fs::read(&p).map_err(|e| e.to_string())?)?;
        }
    }
    z.finish().map_err(|e| e.to_string())?;
    fs::rename(&tmp, out).map_err(|e| e.to_string())
}

/// Karakteri silmeden kenara taşır: `kediler_root/<anahtar>` -> `removed_root/<anahtar>` (varsa
/// sonuna sayı eklenir). Geri almak için klasörü `kediler` altına geri taşımak yeter.
pub fn remove(kediler_root: &Path, key: &str, removed_root: &Path) -> Result<PathBuf, String> {
    if key_from_name(key).as_deref() != Some(key) {
        return Err(t("geçersiz karakter anahtarı").into());
    }
    let from = kediler_root.join(key);
    if !from.join("paketler/temel/runtime.json").exists() {
        return Err(t("böyle bir karakter yok").into());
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
        return Err(t("geçersiz ad").into());
    }
    let from = removed_root.join(name);
    if !from.join("paketler/temel/runtime.json").exists() {
        return Err(t("böyle bir kaldırılmış karakter yok").into());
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
        return Err(t("geçersiz karakter anahtarı").into());
    }
    let to = kediler_root.join(&key);
    if to.exists() {
        return Err(tf("{} zaten kurulu", &[&key]));
    }
    fs::create_dir_all(kediler_root).map_err(|e| e.to_string())?;
    fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(key)
}
