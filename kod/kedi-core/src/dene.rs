//! "Dene" sekmesinin sırayla deneme döngüsü: her adımda istenen eylemleri verir.

/// Bir adımda başlatılacaklar: (karakter sırası, eylem).
pub type Adim = Vec<(usize, &'static str)>;

/// Adımlar arası süre.
pub const ADIM_MS: i64 = 9_000;

pub struct Dongu {
    adimlar: std::collections::VecDeque<Adim>,
    kalan: i64,
}

impl Dongu {
    pub fn new(adimlar: Vec<Adim>) -> Dongu {
        Dongu { adimlar: adimlar.into(), kalan: 0 }
    }

    /// Süresi gelen adımı döndürür.
    pub fn ilerle(&mut self, dt_ms: u32) -> Option<Adim> {
        self.kalan -= dt_ms as i64;
        // Son adım verildikten sonra süre yeniden kurulmaz; yoksa döngü hiç bitmez.
        if self.kalan > 0 || self.adimlar.is_empty() {
            return None;
        }
        self.kalan = ADIM_MS;
        self.adimlar.pop_front()
    }

    /// Son adımın süresi de doldu.
    pub fn bitti(&self) -> bool {
        self.adimlar.is_empty() && self.kalan <= 0
    }
}
