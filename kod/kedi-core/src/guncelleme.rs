//! Sürüm denetimi: GitHub'da yeni sürüm var mı diye arka planda bakar.
//! Kabuk (Windows vb.) yalnızca `Denetleyici` ile konuşur; kimlik bilgisi
//! ya da kişisel veri gönderilmez.

use serde::Deserialize;
use crate::dil::{t, tf};
#[cfg(not(any(target_os = "android", target_os = "macos")))]
use std::io::Read;
use std::sync::{Arc, Mutex};
#[cfg(not(any(target_os = "android", target_os = "macos")))]
use std::time::Duration;

/// Son sürüm bilgisinin alındığı adres.
#[cfg(not(target_os = "macos"))]
const SON_SURUM_ADRESI: &str = "https://api.github.com/repos/etiyar/My-fellows/releases/latest";
/// Kabul edilen yayın adresi öneki (kabuk bunu tarayıcıda açacak).
const GUVENLI_ONEK: &str = "https://github.com/etiyar/My-fellows/";
/// Yanıt gövdesinden en çok bu kadar bayt okunur.
#[cfg(not(target_os = "macos"))]
const EN_COK_GOVDE: u64 = 256 * 1024;

/// Bulunan yayın sürümü.
#[derive(Debug, Clone, PartialEq)]
pub struct Surum {
    pub etiket: String,
    pub adres: String,
}

#[derive(Deserialize)]
struct HamYayin {
    tag_name: Option<String>,
    html_url: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// GitHub "latest release" JSON'unu ayrıştırır.
pub fn ayristir(json: &str) -> Result<Surum, String> {
    let ham: HamYayin =
        serde_json::from_str(json).map_err(|e| tf("Yanıt çözümlenemedi: {}", &[&e.to_string()]))?;
    if ham.draft || ham.prerelease {
        return Err("yayın sürümü yok".to_string());
    }
    let etiket = ham
        .tag_name
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| t("Yanıtta sürüm etiketi (tag_name) eksik").to_string())?;
    let adres = ham
        .html_url
        .filter(|a| !a.trim().is_empty())
        .ok_or_else(|| t("Yanıtta sürüm adresi (html_url) eksik").to_string())?;
    if !adres.starts_with(GUVENLI_ONEK) {
        return Err(t("Sürüm adresi beklenen depoya ait değil").to_string());
    }
    Ok(Surum { etiket, adres })
}

/// "v1.2.3" -> [1,2,3]; ön ek/son ek ya da bozuk metinde None.
fn surum_parcala(metin: &str) -> Option<Vec<u64>> {
    let m = metin.trim();
    let m = m.strip_prefix(['v', 'V']).unwrap_or(m);
    if m.is_empty() {
        return None;
    }
    m.split('.')
        .map(|p| {
            if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) {
                p.parse::<u64>().ok()
            } else {
                None
            }
        })
        .collect()
}

/// `etiket`, `mevcut` sürümden kesinlikle yeni mi?
pub fn daha_yeni(mevcut: &str, etiket: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (surum_parcala(mevcut), surum_parcala(etiket)) else {
        return false;
    };
    // Eksik parçalar 0 sayılır.
    let uzun = a.len().max(b.len());
    a.resize(uzun, 0);
    b.resize(uzun, 0);
    b > a
}

/// A newer package for Android or macOS on the release page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub version: String,
    pub url: String,
    pub sha256: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

/// Reads GitHub's release list and returns the newest Android package above `current`.
/// Android releases are tagged `android-vX.Y.Z` and marked as pre-releases, so "latest" does not show them.
pub fn android_update(json: &str, current: &str) -> Result<Option<Package>, String> {
    newest(json, current, "android-v", |tag| format!("MyFellows-{tag}.apk"))
}

/// The same for macOS: `mac-vX.Y.Z`.
pub fn mac_update(json: &str, current: &str) -> Result<Option<Package>, String> {
    newest(json, current, "mac-v", |_| "MyFellows-mac.zip".to_string())
}

fn newest(json: &str, current: &str, prefix: &str, file: impl Fn(&str) -> String) -> Result<Option<Package>, String> {
    let list: Vec<Release> =
        serde_json::from_str(json).map_err(|e| tf("Yanıt çözümlenemedi: {}", &[&e.to_string()]))?;
    let mut best: Option<(&Release, &str)> = None;
    for release in list.iter().filter(|r| !r.draft && r.prerelease) {
        let Some(version) = release.tag_name.strip_prefix(prefix) else { continue };
        if daha_yeni(best.map_or(current, |b| b.1), version) {
            best = Some((release, version));
        }
    }
    let Some((release, version)) = best else { return Ok(None) };
    let tag = &release.tag_name;
    let name = file(tag);
    let url = format!("{GUVENLI_ONEK}releases/download/{tag}/{name}");
    let sha256 = digest_of(release, &name, &url, t("Sürümde beklenen paket yok"))?;
    Ok(Some(Package { version: version.to_string(), url, sha256 }))
}

/// The checksum that GitHub gives for this file of the release.
fn digest_of(release: &Release, name: &str, url: &str, missing: &str) -> Result<String, String> {
    let asset = release.assets.iter().find(|a| a.name == name && a.browser_download_url == url).ok_or_else(|| missing.to_string())?;
    asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| t("Paketin doğrulama özeti yok").to_string())
}

/// (address, SHA-256) of the `.karakter` file of `key`. It belongs to the Android release of this version of the app; if
/// that one is gone, the newest one that is not newer than the app is taken.
pub fn character_source(json: &str, version: &str, key: &str) -> Result<(String, String), String> {
    let missing = t("Karakter dosyası bu sürümde yok");
    if crate::karakter::key_from_name(key).as_deref() != Some(key) {
        return Err(missing.into());
    }
    let list: Vec<Release> = serde_json::from_str(json).map_err(|e| tf("Yanıt çözümlenemedi: {}", &[&e.to_string()]))?;
    let name = format!("{key}.karakter");
    let mut best: Option<(&Release, &str)> = None;
    for release in list.iter().filter(|r| !r.draft && r.prerelease && r.assets.iter().any(|a| a.name == name)) {
        let Some(v) = release.tag_name.strip_prefix("android-v") else { continue };
        if !daha_yeni(version, v) && best.is_none_or(|b| daha_yeni(b.1, v)) {
            best = Some((release, v));
        }
    }
    let (release, _) = best.ok_or_else(|| missing.to_string())?;
    let url = format!("{GUVENLI_ONEK}releases/download/{}/{name}", release.tag_name);
    let sha256 = digest_of(release, &name, &url, missing)?;
    Ok((url, sha256))
}

/// Android'de sürüm denetimi yoktur.
#[cfg(any(target_os = "android", target_os = "macos"))]
pub fn indir_json(_kullanici_ajani: &str, _zaman_asimi_sn: u64) -> Result<String, String> {
    Err("Bu platformda sürüm denetimi yok".to_string())
}

/// Son sürüm JSON'unu indirir (en çok 256 KiB okur).
#[cfg(not(any(target_os = "android", target_os = "macos")))]
pub fn indir_json(kullanici_ajani: &str, zaman_asimi_sn: u64) -> Result<String, String> {
    let ajan = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(zaman_asimi_sn.max(1)))
        .user_agent(kullanici_ajani)
        .build();
    let yanit = ajan
        .get(SON_SURUM_ADRESI)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => t("Henüz yayınlanmış bir sürüm bulunamadı (404)").to_string(),
            ureq::Error::Status(403, _) | ureq::Error::Status(429, _) => {
                t("GitHub istek sınırına ulaşıldı, daha sonra tekrar denenecek").to_string()
            }
            ureq::Error::Status(kod, _) => tf("GitHub beklenmeyen yanıt verdi (HTTP {})", &[&kod.to_string()]),
            ureq::Error::Transport(t) => tf("Ağa ulaşılamadı: {}", &[&t.to_string()]),
        })?;
    let mut govde = String::new();
    yanit
        .into_reader()
        .take(EN_COK_GOVDE)
        .read_to_string(&mut govde)
        .map_err(|e| tf("Yanıt okunamadı: {}", &[&e.to_string()]))?;
    Ok(govde)
}

/// Denetimin durumu.
#[derive(Debug, Clone, PartialEq)]
pub enum Durum {
    Bekliyor,
    Denetleniyor,
    Guncel,
    YeniSurum(Surum),
    Hata(String),
}

/// Arka plan iş parçacığında sürüm denetimi yapar.
pub struct Denetleyici {
    durum: Arc<Mutex<Durum>>,
}

impl Default for Denetleyici {
    fn default() -> Self {
        Self::new()
    }
}

impl Denetleyici {
    pub fn new() -> Self {
        Self { durum: Arc::new(Mutex::new(Durum::Bekliyor)) }
    }

    /// Geçerli durumun kopyası.
    pub fn durum(&self) -> Durum {
        self.durum.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// GitHub'a bakan denetimi başlatır (zaten çalışıyorsa yok sayar).
    pub fn baslat(&self, mevcut_surum: String, kullanici_ajani: String) {
        self.baslat_ile(mevcut_surum, move || indir_json(&kullanici_ajani, 10));
    }

    /// Test edilebilir iç yol: JSON'u `getir` sağlar.
    pub fn baslat_ile(
        &self,
        mevcut: String,
        getir: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        {
            let mut d = self.durum.lock().unwrap_or_else(|e| e.into_inner());
            if *d == Durum::Denetleniyor {
                return;
            }
            *d = Durum::Denetleniyor;
        }
        let durum = Arc::clone(&self.durum);
        let sonuc = std::thread::Builder::new()
            .name("surum-denetimi".into())
            .spawn(move || {
                // Beklenmedik panik de Hata'ya dönüşsün.
                let bitis = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    match getir().and_then(|j| ayristir(&j)) {
                        Ok(s) if daha_yeni(&mevcut, &s.etiket) => Durum::YeniSurum(s),
                        Ok(_) => Durum::Guncel,
                        // Yayın yok: hata değil, güncel sayılır.
                        Err(e) if e == "yayın sürümü yok" => Durum::Guncel,
                        Err(e) => Durum::Hata(e),
                    }
                }))
                .unwrap_or_else(|_| Durum::Hata("Sürüm denetimi beklenmedik biçimde durdu".into()));
                *durum.lock().unwrap_or_else(|e| e.into_inner()) = bitis;
            });
        if let Err(e) = sonuc {
            *self.durum.lock().unwrap_or_else(|e| e.into_inner()) =
                Durum::Hata(format!("Denetim başlatılamadı: {e}"));
        }
    }
}

/// Step of an in-app update, shown to the user in a bubble.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stage {
    Downloading(u8),
    Installing,
    Updated(String),
}

/// The two lines of the update bubble.
pub fn notice_lines(stage: &Stage) -> [String; 2] {
    match stage {
        Stage::Downloading(p) => {
            [tf("İndiriliyor %{}", &[&p.to_string()]), t("Bitince kendiliğinden kurulacak").to_string()]
        }
        Stage::Installing => [t("Kuruluyor...").to_string(), t("Uygulama kapanıp yeniden açılacak").to_string()],
        Stage::Updated(v) => [tf("v{} sürümüne güncellendi", &[v]), t("Neler değişti? Tıkla").to_string()],
    }
}

/// Uygulama içinden güncelleme: indir, SHA256 doğrula, exe'yi değiştir. Yalnız bu deponun yayınları.
#[cfg(not(any(target_os = "android", target_os = "macos")))]
pub mod kurulum {
    use super::GUVENLI_ONEK;
    use sha2::{Digest, Sha256};
    use std::io::{Cursor, Read};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    const ZIP_ADI: &str = "MyFellows-windows-x64.zip";
    const ZIP_ICI: &str = "MyFellows/MyFellows.exe";
    const EN_COK_PAKET: u64 = 80 * 1024 * 1024;

    /// Reads up to `limit` bytes and reports each new whole percent when the length is known.
    pub fn read_with_progress(
        mut from: impl Read,
        total: Option<u64>,
        limit: u64,
        progress: &mut dyn FnMut(u8),
    ) -> Result<Vec<u8>, String> {
        let (mut v, mut buf, mut last) = (Vec::new(), [0u8; 16 * 1024], 0u64);
        loop {
            let n = match from.read(&mut buf) {
                Ok(0) => return Ok(v),
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.to_string()),
            };
            v.extend_from_slice(&buf[..n]);
            if v.len() as u64 > limit {
                return Err("paket çok büyük".into());
            }
            if let Some(total) = total.filter(|t| *t > 0) {
                let percent = (v.len() as u64 * 100 / total).min(100);
                if percent > last {
                    last = percent;
                    progress(percent as u8);
                }
            }
        }
    }

    fn indir(adres: &str, ajan: &str, progress: &mut dyn FnMut(u8)) -> Result<Vec<u8>, String> {
        let a = ureq::AgentBuilder::new().timeout(Duration::from_secs(300)).user_agent(ajan).build();
        let response = a.get(adres).call().map_err(|e| e.to_string())?;
        let total = response.header("Content-Length").and_then(|h| h.parse().ok());
        read_with_progress(response.into_reader(), total, EN_COK_PAKET, progress)
    }

    /// Yeni sürümü indirip `exe`nin yerine koyar. Başarısızlıkta eski exe yerinde kalır.
    pub fn indir_ve_kur(
        etiket: &str,
        ajan: &str,
        exe: &Path,
        progress: &mut dyn FnMut(u8),
    ) -> Result<(), String> {
        if etiket.is_empty() || !etiket.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.') {
            return Err("geçersiz sürüm etiketi".into());
        }
        let kok = format!("{GUVENLI_ONEK}releases/download/{etiket}/");
        let ozet = indir(&format!("{kok}SHA256SUMS.txt"), ajan, &mut |_| {})?;
        let zip = indir(&format!("{kok}{ZIP_ADI}"), ajan, progress)?;
        kur(&zip, &String::from_utf8_lossy(&ozet), exe)
    }

    /// Eski exe'nin güncellemeden sonra durduğu ad.
    pub fn eski_adi(exe: &Path) -> PathBuf {
        exe.with_extension("exe.old")
    }

    /// Doğrular ve değiştirir: çalışan exe silinemez ama adı değiştirilebilir.
    pub fn kur(zip: &[u8], ozetler: &str, exe: &Path) -> Result<(), String> {
        let beklenen = ozetler
            .lines()
            .find_map(|s| {
                let mut p = s.split_whitespace();
                let (o, ad) = (p.next()?, p.next()?);
                (ad == ZIP_ADI).then(|| o.to_ascii_lowercase())
            })
            .ok_or("SHA256SUMS içinde paket yok")?;
        let gercek: String = Sha256::digest(zip).iter().map(|b| format!("{b:02x}")).collect();
        if gercek != beklenen {
            return Err("SHA256 uyuşmuyor".into());
        }
        let mut z = zip::ZipArchive::new(Cursor::new(zip)).map_err(|e| e.to_string())?;
        // Windows PowerShell zip'leri ters eğik çizgi kullanabilir.
        let ad = z.file_names().find(|n| n.replace('\\', "/") == ZIP_ICI).map(str::to_string).ok_or("pakette exe yok")?;
        let mut veri = Vec::new();
        z.by_name(&ad)
            .map_err(|e| e.to_string())?
            .take(EN_COK_PAKET)
            .read_to_end(&mut veri)
            .map_err(|e| e.to_string())?;
        let yeni = exe.with_extension("exe.yeni");
        let eski = eski_adi(exe);
        std::fs::write(&yeni, &veri).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&eski);
        std::fs::rename(exe, &eski).map_err(|e| e.to_string())?;
        if let Err(e) = std::fs::rename(&yeni, exe) {
            let _ = std::fs::rename(&eski, exe);
            return Err(e.to_string());
        }
        Ok(())
    }
}
