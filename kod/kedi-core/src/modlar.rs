//! Modlar ve kurallar: adlandırılmış ayar paketleri ile onları saate ya da öndeki uygulamaya
//! göre seçen kurallar. Platformdan bağımsız; kabuk yalnız saati ve öndeki uygulamayı bildirir.
//!
//! Etkin ayar şöyle bulunur: elle seçilmiş mod varsa o; yoksa kurallar sırayla bakılır ve
//! ilk eşleşenin modu; hiçbiri eşleşmezse "Normal".
use crate::settings::{snap_size, Frequency, Settings};
use serde::{Deserialize, Serialize};

pub const NORMAL: &str = "Normal";
pub const FOCUS: &str = "İş odağı";
pub const SLEEP: &str = "Uyku";
pub const QUIET: &str = "Sessiz";

/// Bir modun değiştirdikleri. Boş bırakılan alan genel ayara dokunmaz.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mode {
    pub name: String,
    /// Karakterler hiç görünmez.
    pub hidden: bool,
    /// Karakterler yatıp uyur (uyku klibi olmayan oturur ve kıpırdamaz).
    pub sleep: bool,
    /// Fare yaklaşınca koşarak (ya da uçarak) uzaklaşırlar.
    pub flee: bool,
    /// Genel opaklığın yerine geçen opaklık (yüzde).
    pub opacity: Option<u8>,
    /// Her karakterin boyutu bu yüzdeyle çarpılır ve en yakın geçerli boyuta yuvarlanır (100: değişmez).
    pub size_pct: u8,
    pub mouse_play: Option<Frequency>,
    pub ball_play: Option<Frequency>,
    /// Masaüstü objeleri görünsün mü. Boşsa görünür; İş odağı ve Sessiz hazır modlarında kapalı.
    pub objects: Option<bool>,
}

impl Default for Mode {
    fn default() -> Self {
        Mode {
            name: NORMAL.to_string(),
            hidden: false,
            sleep: false,
            flee: false,
            opacity: None,
            size_pct: 100,
            mouse_play: None,
            ball_play: None,
            objects: None,
        }
    }
}

impl Mode {
    pub fn named(name: &str) -> Mode {
        Mode { name: name.to_string(), ..Mode::default() }
    }

    /// İş odağı: yalnız fareden kaçar ve oyunları kapatır. Saydamlık ve küçülme ayrı seçenektir.
    fn focus() -> Mode {
        Mode {
            flee: true,
            mouse_play: Some(Frequency::Off),
            ball_play: Some(Frequency::Off),
            objects: Some(false),
            ..Mode::named(FOCUS)
        }
    }

    /// Hazır modlar.
    pub fn defaults() -> Vec<Mode> {
        vec![
            Mode::named(NORMAL),
            Mode::focus(),
            Mode { sleep: true, mouse_play: Some(Frequency::Off), ball_play: Some(Frequency::Off), ..Mode::named(SLEEP) },
            Mode { hidden: true, objects: Some(false), ..Mode::named(QUIET) },
        ]
    }

    /// "Normal" yoksa ya da liste boşsa hazır modları ekler; aynı adı ikinci kez tutmaz.
    pub fn ensure_defaults(modes: &mut Vec<Mode>) {
        if modes.is_empty() {
            *modes = Mode::defaults();
            return;
        }
        // 0.2.0'ın İş odağı varsayılanı kaçışla birlikte saydamlaşıp küçülüyordu. Hiç elle
        // değiştirilmemişse yeni varsayılana (yalnız kaçış) çevrilir.
        let old_focus = Mode {
            flee: true,
            opacity: Some(80),
            size_pct: 67,
            mouse_play: Some(Frequency::Off),
            ball_play: Some(Frequency::Off),
            ..Mode::named(FOCUS)
        };
        for m in modes.iter_mut() {
            if *m == old_focus {
                *m = Mode::focus();
            }
        }
        let mut seen = std::collections::HashSet::new();
        modes.retain(|m| !m.name.trim().is_empty() && seen.insert(m.name.clone()));
        if !modes.iter().any(|m| m.name == NORMAL) {
            modes.insert(0, Mode::named(NORMAL));
        }
        for m in modes.iter_mut() {
            // 0.3.0'dan önceki kayıtlarda obje alanı yoktu: hazır sessiz modlarda objeler gizli başlar.
            if m.objects.is_none() && (m.name == FOCUS || m.name == QUIET) {
                m.objects = Some(false);
            }
            m.size_pct = m.size_pct.clamp(30, 100);
            m.opacity = m.opacity.map(|o| o.clamp(20, 100));
        }
    }
}

/// Kuralın koşulu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum When {
    /// Günün dakikaları (0 ile 1439). `from > to` ise gece yarısını aşar. `days`: bit 0 Pazartesi ... bit 6 Pazar.
    Time { from: u16, to: u16, days: u8 },
    /// Öndeki programın exe adı (büyük küçük harf fark etmez), ör. "chrome.exe".
    App { exe: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub when: When,
    pub mode: String,
    pub enabled: bool,
}

impl Default for Rule {
    fn default() -> Self {
        Rule { when: When::Time { from: 0, to: 0, days: ALL_DAYS }, mode: NORMAL.to_string(), enabled: true }
    }
}

pub const ALL_DAYS: u8 = 0b0111_1111;

impl When {
    pub fn matches(&self, ctx: &Context) -> bool {
        match self {
            When::Time { from, to, days } => {
                let (from, to) = (*from % 1440, *to % 1440);
                if from == to {
                    return false; // boş aralık
                }
                if from < to {
                    ctx.minute >= from && ctx.minute < to && days & (1 << ctx.weekday.min(6)) != 0
                } else {
                    // Gece yarısını aşan aralık: akşam kısmı o günün, sabah kısmı önceki günün sayılır.
                    let prev = (ctx.weekday + 6) % 7;
                    (ctx.minute >= from && days & (1 << ctx.weekday.min(6)) != 0)
                        || (ctx.minute < to && days & (1 << prev) != 0)
                }
            }
            When::App { exe } => ctx.app.as_deref().is_some_and(|a| a.eq_ignore_ascii_case(exe.trim())),
        }
    }
}

/// Kuralların değerlendirildiği an.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// Günün dakikası (0 ile 1439), yerel saat.
    pub minute: u16,
    /// 0 Pazartesi ... 6 Pazar.
    pub weekday: u8,
    /// Öndeki programın exe adı, bilinmiyorsa None.
    pub app: Option<String>,
}

/// Etkin ayarlar: genel ayarlar ile modun birleşimi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effective {
    pub mode: String,
    pub hidden: bool,
    pub sleep: bool,
    pub flee: bool,
    /// Yüzde.
    pub opacity: u8,
    pub size_pct: u8,
    pub mouse_play: Frequency,
    pub ball_play: Frequency,
    /// Masaüstü objeleri görünür mü.
    pub objects: bool,
}

impl Effective {
    /// Karakterin çizim boyutu (onda bir birim): kendi boyutu ya da genel ölçek, mod yüzdesiyle.
    pub fn size_for(&self, own: Option<u8>, global_scale: u32) -> u8 {
        let base = own.map(|s| s as u32).unwrap_or(global_scale * 10);
        if self.size_pct >= 100 {
            return snap_size(base);
        }
        snap_size(base * self.size_pct as u32 / 100)
    }
}

impl Settings {
    /// Mod adına göre mod; yoksa "Normal".
    pub fn mode_named(&self, name: &str) -> Mode {
        self.modes
            .iter()
            .find(|m| m.name == name)
            .or_else(|| self.modes.iter().find(|m| m.name == NORMAL))
            .cloned()
            .unwrap_or_default()
    }

    /// Şu an hangi mod geçerli: elle seçilen, yoksa ilk eşleşen kural, yoksa Normal.
    pub fn active_mode_name(&self, ctx: &Context) -> String {
        if let Some(m) = &self.mode {
            if self.modes.iter().any(|x| &x.name == m) {
                return m.clone();
            }
        }
        for r in &self.rules {
            if r.enabled && r.when.matches(ctx) && self.modes.iter().any(|m| m.name == r.mode) {
                return r.mode.clone();
            }
        }
        NORMAL.to_string()
    }

    pub fn effective(&self, ctx: &Context) -> Effective {
        let name = self.active_mode_name(ctx);
        let m = self.mode_named(&name);
        Effective {
            mode: m.name.clone(),
            hidden: m.hidden,
            sleep: m.sleep,
            flee: m.flee,
            opacity: m.opacity.unwrap_or(self.opacity).clamp(20, 100),
            size_pct: m.size_pct.clamp(30, 100),
            mouse_play: m.mouse_play.unwrap_or(self.mouse_play),
            ball_play: m.ball_play.unwrap_or(self.ball_play),
            objects: m.objects.unwrap_or(true),
        }
    }
}
