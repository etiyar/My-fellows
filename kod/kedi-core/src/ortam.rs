//! Ortam girdisi: günün saati, pil durumu. Kabuk (telefon ya da masaüstü) bildirir, çekirdek yalnızca eylem
//! ağırlıklarını ona göre kaydırır. Girdi yoksa (`None`) hiçbir etki olmaz.

/// Kabuğun çekirdeğe bildirdiği ortam.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Environment {
    /// Yerel saat, 0..=23. `None`: bilinmiyor, saate bağlı etki yok.
    pub hour: Option<u8>,
    /// Pil yüzdesi. `None`: pili olmayan ya da bildirmeyen cihaz.
    pub battery_pct: Option<u8>,
    pub charging: bool,
}

/// Günün dilimi: davranış ağırlıkları dilime göre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayPart {
    Night,
    Dawn,
    Morning,
    Noon,
    Evening,
    Late,
}

impl Environment {
    pub fn day_part(&self) -> Option<DayPart> {
        Some(match self.hour? {
            23 | 0..=4 => DayPart::Night,
            5..=7 => DayPart::Dawn,
            8..=10 => DayPart::Morning,
            11..=15 => DayPart::Noon,
            16..=19 => DayPart::Evening,
            _ => DayPart::Late,
        })
    }

    /// Pil azalmış ve şarjda değil mi (kediler yorgun davranır)?
    pub fn low_battery(&self) -> bool {
        !self.charging && self.battery_pct.is_some_and(|p| p <= 20)
    }

    /// Eylem ağırlığının çarpanı. 1,0: etkisiz.
    pub fn factor(&self, action: &str) -> f32 {
        let rest = matches!(action, "sleep" | "bed" | "snuggle");
        let play = matches!(action, "run" | "chase" | "hunt" | "butterfly");
        let social = action == "visit" || action.starts_with("pair_");
        let mut f = 1.0f32;
        if let Some(p) = self.day_part() {
            f *= match p {
                DayPart::Night if rest => 2.6,
                DayPart::Night if play || social || action == "walk" => 0.45,
                DayPart::Night if action == "yawn" => 1.5,
                DayPart::Dawn if matches!(action, "yawn" | "stretch") => 2.0,
                DayPart::Dawn if matches!(action, "eat" | "drink") => 1.8,
                DayPart::Dawn if action == "run" => 1.3,
                DayPart::Morning if action == "sun" => 1.6,
                DayPart::Morning if action == "scratch" => 1.4,
                DayPart::Noon if action == "sun" => 2.2,
                DayPart::Noon if matches!(action, "sleep" | "bed") => 1.5,
                DayPart::Noon if action == "run" => 0.7,
                DayPart::Evening if play => 1.6,
                DayPart::Evening if social => 1.4,
                DayPart::Evening if action == "eat" => 1.3,
                DayPart::Late if rest => 1.5,
                DayPart::Late if action == "yawn" => 1.4,
                DayPart::Late if action == "run" => 0.7,
                _ => 1.0,
            };
        }
        if self.low_battery() {
            f *= match action {
                "sleep" | "bed" => 1.8,
                "yawn" => 1.8,
                "run" | "chase" | "hunt" | "fly" => 0.3,
                _ => 1.0,
            };
        }
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_input_no_effect() {
        let e = Environment::default();
        for a in ["sleep", "run", "yawn", "visit", "eat"] {
            assert_eq!(e.factor(a), 1.0);
        }
    }

    #[test]
    fn night_is_sleepy_and_evening_is_playful() {
        let night = Environment { hour: Some(2), ..Default::default() };
        let eve = Environment { hour: Some(18), ..Default::default() };
        assert!(night.factor("sleep") > 2.0 && night.factor("run") < 0.6);
        assert!(eve.factor("run") > 1.4 && eve.factor("sleep") == 1.0);
    }

    #[test]
    fn low_battery_only_when_not_charging() {
        let low = Environment { battery_pct: Some(12), ..Default::default() };
        let chg = Environment { battery_pct: Some(12), charging: true, ..Default::default() };
        assert!(low.factor("run") < 0.5 && low.factor("sleep") > 1.5);
        assert_eq!(chg.factor("run"), 1.0);
    }

    #[test]
    fn day_parts_cover_every_hour() {
        for h in 0..24 {
            let e = Environment { hour: Some(h), ..Default::default() };
            assert!(e.day_part().is_some(), "{h}");
        }
    }
}
