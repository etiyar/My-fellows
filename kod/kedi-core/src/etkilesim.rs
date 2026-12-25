//! Kabukların ortak etkileşimleri: dokunma/tıklama ritmi ve geri dönünce karşılama.
use crate::behavior::{Cat, PAIR_GAP};
use crate::pack::Facing;

/// Ardışık iki dokunuş arası en çok bu kadarsa "hızlı dizi" sayılır.
const RAPID_MS: i64 = 450;
/// Huzursuzluk sayımının penceresi.
const WINDOW_MS: i64 = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Pet,
    /// İki hızlı dokunuş: sıçrayıp koşar.
    Play,
    /// Üç hızlı dokunuş: koşuşturma.
    Zoomies,
    /// İki saniyede beş dokunuş: bıkar.
    Annoy,
}

#[derive(Clone, Debug, Default)]
pub struct Taps(Vec<i64>);

impl Taps {
    /// `now_ms` anında bir kediye dokunuldu.
    pub fn tap(&mut self, now_ms: i64) -> Gesture {
        self.0.retain(|t| now_ms - *t < WINDOW_MS);
        self.0.push(now_ms);
        if self.0.len() >= 5 {
            self.0.clear();
            return Gesture::Annoy;
        }
        let rapid = 1 + self.0.windows(2).rev().take_while(|w| w[1] - w[0] <= RAPID_MS).count();
        match rapid {
            1 => Gesture::Pet,
            2 => Gesture::Play,
            _ => Gesture::Zoomies,
        }
    }
}

pub fn apply(cat: &mut Cat, g: Gesture) {
    match g {
        Gesture::Pet => cat.pet(),
        Gesture::Play => {
            cat.pet();
            cat.request_action("run");
        }
        Gesture::Zoomies => cat.start_zoomies(5000),
        Gesture::Annoy => cat.annoy(8000),
    }
}

/// Kullanıcı uzun aradan sonra döndü: yakın iki kedi selamlaşır, ötekiler gerinir.
pub fn welcome(cats: &mut [Cat]) {
    let mut greeted = vec![false; cats.len()];
    'outer: for i in 0..cats.len() {
        for j in i + 1..cats.len() {
            let d = cats[j].x - cats[i].x;
            let near = (20.0..=PAIR_GAP + 40.0).contains(&d.abs());
            let both = 1u8; // PAIR_ACTIONS[0]: pair_greet
            let apart = cats[i].ledge().map(|l| l.id) != cats[j].ledge().map(|l| l.id);
            if !near || apart || !cats[i].is_active() || !cats[j].is_active() || cats[i].pair_mask() & cats[j].pair_mask() & both == 0 {
                continue;
            }
            if cats[i].is_asleep() || cats[j].is_asleep() {
                continue;
            }
            let (fi, fj) = if d > 0.0 { (Facing::Right, Facing::Left) } else { (Facing::Left, Facing::Right) };
            let a = cats[i].start_pair("pair_greet", fi);
            let b = cats[j].start_pair("pair_greet", fj);
            greeted[i] = a;
            greeted[j] = b;
            break 'outer;
        }
    }
    for (i, c) in cats.iter_mut().enumerate() {
        if !greeted[i] && c.is_active() {
            c.request_action("stretch");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_rhythm() {
        let mut t = Taps::default();
        assert_eq!(t.tap(0), Gesture::Pet);
        assert_eq!(t.tap(200), Gesture::Play);
        assert_eq!(t.tap(400), Gesture::Zoomies);
        assert_eq!(t.tap(600), Gesture::Zoomies);
        assert_eq!(t.tap(800), Gesture::Annoy);
        assert_eq!(t.tap(5000), Gesture::Pet);
    }
}
