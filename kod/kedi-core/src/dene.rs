//! "Dene" sekmesinin sırayla deneme döngüsü: her adımda istenen eylemleri verir.

use crate::behavior::Cat;
use crate::pack::Pack;

/// The scene in which this pet takes a passenger (role `ride`), as a clip name without its side.
pub fn ride_scene(pack: &Pack) -> Option<String> {
    let name = pack.clips.iter().find(|(_, c)| c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("ride")))?.0;
    Some(name.trim_end_matches("_right").trim_end_matches("_left").to_string())
}

impl Cat {
    /// An entry of the test menu: most are actions, the ride is a scene asked for by name, the weather is the shell's.
    pub fn try_action(&mut self, action: &str) {
        // The weather is not an action of a pet: the shell starts it in the world and leaves the pet alone.
        if action == "weather" {
            return;
        }
        if action != "ride" {
            return self.dene(action);
        }
        if let Some(root) = ride_scene(&self.pack) {
            self.dene("scene");
            self.request_scene(&root);
        }
    }
}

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
