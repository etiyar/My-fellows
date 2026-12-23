//! Arayüz dili. Kaynak yazı Türkçedir ve sözlüğün anahtarıdır: `t("Kaldır")` İngilizcede "Remove" verir.
//! Bütün platformlar aynı sözlüğü kullanır (`data/dil/en.json`); Android `Native.t` ile buraya sorar.
//! Sözlükte olmayan yazı (karakter adı, program adı) olduğu gibi kalır.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// Ayardaki seçim. `Auto`: sistemin dili Türkçeyse Türkçe, değilse İngilizce.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Auto,
    Tr,
    En,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::Auto, Language::Tr, Language::En];

    /// Dil adları kendi dillerinde yazılır: yanlış dile geçen geri dönebilsin.
    pub fn label(self) -> &'static str {
        match self {
            Language::Auto => "Otomatik",
            Language::Tr => "Türkçe",
            Language::En => "English",
        }
    }

    pub fn is_english(self, system_is_turkish: bool) -> bool {
        match self {
            Language::Auto => !system_is_turkish,
            Language::Tr => false,
            Language::En => true,
        }
    }
}

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// Kabuk açılışta ve dil değişince çağırır.
pub fn set_english(on: bool) {
    ENGLISH.store(on, Ordering::Relaxed);
}

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Türkçe -> İngilizce sözlük.
pub fn dictionary() -> &'static HashMap<String, String> {
    static D: OnceLock<HashMap<String, String>> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("../data/dil/en.json")).expect("en.json geçerli olmalı"))
}

/// Yazının seçili dildeki hali.
pub fn t(s: &str) -> &str {
    if is_english() {
        dictionary().get(s).map_or(s, |e| e.as_str())
    } else {
        s
    }
}

/// Boşluklu yazı: her `{}` sırayla bir değer alır.
pub fn tf(s: &str, values: &[&str]) -> String {
    let mut parts = t(s).split("{}");
    let mut out = parts.next().unwrap_or("").to_string();
    for (i, p) in parts.enumerate() {
        out.push_str(values.get(i).copied().unwrap_or(""));
        out.push_str(p);
    }
    out
}
