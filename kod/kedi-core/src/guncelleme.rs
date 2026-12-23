//! Sürüm denetimi: GitHub'da yeni sürüm var mı diye arka planda bakar.
//! Kabuk (Windows vb.) yalnızca `Denetleyici` ile konuşur; kimlik bilgisi
//! ya da kişisel veri gönderilmez.

use serde::Deserialize;
use crate::dil::{t, tf};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Son sürüm bilgisinin alındığı adres.
const SON_SURUM_ADRESI: &str = "https://api.github.com/repos/etiyar/My-fellows/releases/latest";
/// Kabul edilen yayın adresi öneki (kabuk bunu tarayıcıda açacak).
const GUVENLI_ONEK: &str = "https://github.com/etiyar/My-fellows/";
/// Yanıt gövdesinden en çok bu kadar bayt okunur.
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

/// Android'de sürüm denetimi yoktur.
#[cfg(target_os = "android")]
pub fn indir_json(_kullanici_ajani: &str, _zaman_asimi_sn: u64) -> Result<String, String> {
    Err("Bu platformda sürüm denetimi yok".to_string())
}

/// Son sürüm JSON'unu indirir (en çok 256 KiB okur).
#[cfg(not(target_os = "android"))]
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
