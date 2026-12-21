//! Tüy: yukarıdan süzülerek düşer, kediler kovalar, pati yiyince bir kez daha havalanır.
//! Koordinatlar oyun pikselidir; `lift` zeminden yükseklik (yukarı artı). Çizim koddaki karelerden gelir.

use crate::rng::Rng;

pub const ID: &str = "tuy";
pub const W: usize = 11;
pub const H: usize = 17;
/// Patinin yetiştiği en büyük yükseklik (oyun pikseli).
pub const REACH: f32 = 85.0;
/// Yerde kalma süresi.
const REST_MS: i32 = 5000;
/// En çok bu kadar kez yeniden havalanır.
const KICKS: u8 = 2;

// k: kontur, w: açık tüy, g: gölge, s: sap.
const ART: [&str; H] = [
    "......kk...",
    "....kkwwk..",
    "...kwwwswk.",
    "..kwwwswwk.",
    "..kwwwsggk.",
    ".kwwwswggk.",
    ".kwwwswgk..",
    ".kwwswwggk.",
    ".kgwswgggk.",
    "..kkswggk..",
    ".kwwswgk...",
    ".kwsggk....",
    "..kskk.....",
    "..ks.......",
    ".ks........",
    ".ks........",
    "ks.........",
];

/// Dönmüş karelerin kenarı (oyun pikseli): tüy her açıda sığar.
pub const SIZE: usize = 21;
/// Eğim kareleri: -2..=2 havada (25 derecelik adımlar), `FLAT` yerde yatık.
pub const FLAT: i8 = 3;

/// `tilt` karesi, `scale` kat büyütülmüş önceden çarpılmış RGBA, `SIZE*scale` kare.
/// Döndürme oyun pikselinde yapılır, böylece piksel dili bozulmaz.
pub fn image(scale: u32, tilt: i8) -> (Vec<u8>, i32, i32) {
    let s = scale.max(1) as usize;
    let n = SIZE * s;
    // Sapın çizimdeki eğimi düzeltilir (~25 derece), sonra istenen eğim eklenir.
    let deg: f32 = if tilt == FLAT { 62.0 } else { tilt.clamp(-2, 2) as f32 * 25.0 - 25.0 };
    let (sin, cos) = deg.to_radians().sin_cos();
    let mut out = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let dx = (x / s) as f32 - (SIZE / 2) as f32;
            let dy = (y / s) as f32 - (SIZE / 2) as f32;
            let ax = (dx * cos + dy * sin + (W / 2) as f32).round();
            let ay = (-dx * sin + dy * cos + (H / 2) as f32).round();
            if ax < 0.0 || ay < 0.0 || ax >= W as f32 || ay >= H as f32 {
                continue;
            }
            let col: [u8; 4] = match ART[ay as usize].as_bytes()[ax as usize] {
                b'k' => [72, 62, 82, 255],
                b'w' => [250, 246, 236, 255],
                b'g' => [190, 200, 222, 255],
                b's' => [176, 138, 104, 255],
                _ => continue,
            };
            out[(y * n + x) * 4..][..4].copy_from_slice(&col);
        }
    }
    (out, n as i32, n as i32)
}

#[derive(Clone, Debug)]
pub struct Feather {
    base_x: f32,
    pub x: f32,
    pub lift: f32,
    /// Yukarı hız (artı yükselir).
    vy: f32,
    /// Yatay savrulma (pati ya da hava akımı), giderek söner.
    vx: f32,
    /// Bu düşüşe özgü değerler: düşme hızı, rüzgâr, salınım hızı ve genişliği.
    fall: f32,
    wind: f32,
    swing: f32,
    amp: f32,
    /// Salınım evresi (radyan).
    phase: f32,
    /// Kaçıncı yarım salınım: her birinde genişlik ve hız yeniden atılır.
    half: i32,
    rest_ms: i32,
    kicks: u8,
    rng: Rng,
}

impl Feather {
    /// `seed` her düşüşü farklı yapar.
    pub fn new(x: f32, lift: f32, seed: u64) -> Feather {
        let mut rng = Rng::new(seed);
        let mut range = |a: f32, b: f32| a + rng.next_f32() * (b - a);
        let (fall, wind, swing, amp) = (range(28.0, 48.0), range(-9.0, 9.0), range(1.8, 3.2), range(10.0, 32.0));
        let phase = if range(0.0, 1.0) < 0.5 { 0.0 } else { std::f32::consts::PI };
        let mut f = Feather { base_x: x, x, lift: lift.max(0.0), vy: -fall, vx: 0.0, fall, wind, swing, amp, phase, half: 0, rest_ms: REST_MS, kicks: 0, rng };
        f.half = f.half_index();
        f
    }

    fn half_index(&self) -> i32 {
        ((self.phase + std::f32::consts::FRAC_PI_2) / std::f32::consts::PI).floor() as i32
    }

    pub fn landed(&self) -> bool {
        self.lift <= 0.0
    }

    /// Çizilecek eğim karesi: yayın uçlarına doğru gidiş yönüne yatar.
    pub fn tilt(&self) -> i8 {
        if self.landed() {
            return FLAT;
        }
        (self.phase.sin() * (self.amp / 14.0).min(2.0)).round().clamp(-2.0, 2.0) as i8
    }

    /// İlerletir; `false`: ömrü bitti.
    pub fn update(&mut self, dt_ms: u32, min_x: f32, max_x: f32) -> bool {
        let sec = dt_ms as f32 / 1000.0;
        if self.landed() && self.vy <= 0.0 {
            self.rest_ms -= dt_ms as i32;
            return self.rest_ms > 0;
        }
        self.phase += self.swing * sec;
        let half = self.half_index();
        if half != self.half {
            // Yayın ucu: sıradaki salınım başka genişlikte; ara sıra kısa bir pike ya da asılı kalma.
            self.half = half;
            let old = self.amp;
            self.amp = (self.amp * (0.65 + self.rng.next_f32() * 0.8)).clamp(8.0, 36.0);
            // Genişlik değişirken tüy yerinden sıçramasın.
            self.base_x += (old - self.amp) * self.phase.sin();
            let roll = self.rng.next_f32();
            if self.vy <= 0.0 && roll < 0.16 {
                self.vy = -self.fall * 1.9;
            } else if self.vy <= 0.0 && roll > 0.86 {
                self.vy = 8.0;
            }
        }
        self.vy = if self.vy > -self.fall { (self.vy - 110.0 * sec).max(-self.fall) } else { (self.vy + 60.0 * sec).min(-self.fall) };
        // Yayın ortasında hızlanıp düşer, uçlarda neredeyse asılı kalır.
        let glide = if self.vy < 0.0 { 0.25 + 1.4 * self.phase.cos().powi(2) } else { 1.0 };
        self.lift = (self.lift + self.vy * glide * sec).max(0.0);
        self.base_x += (self.wind + self.vx) * sec;
        self.vx *= (1.0 - 2.0 * sec).max(0.0);
        self.base_x = self.base_x.clamp(min_x, max_x.max(min_x));
        self.x = (self.base_x + self.phase.sin() * self.amp).clamp(min_x, max_x.max(min_x));
        true
    }

    /// Pati yedi: yana savrulup yeniden yükselir. Yüksekteyse, yükseliyorsa ya da hak kalmadıysa `false`.
    pub fn kick(&mut self, from_x: f32) -> bool {
        if self.kicks >= KICKS || self.lift > REACH || self.vy > 0.0 {
            return false;
        }
        self.kicks += 1;
        let away = if self.x >= from_x { 1.0 } else { -1.0 };
        self.vy = 55.0 + self.rng.next_f32() * 60.0;
        self.vx = away * (20.0 + self.rng.next_f32() * 60.0);
        self.lift = self.lift.max(1.0);
        self.base_x = self.x - self.phase.sin() * self.amp;
        self.rest_ms = REST_MS;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_rests_and_dies() {
        let mut f = Feather::new(100.0, 300.0, 7);
        let mut ms = 0;
        while !f.landed() {
            assert!(f.update(50, 0.0, 400.0));
            ms += 50;
            assert!(ms < 20_000);
        }
        for _ in 0..200 {
            f.update(50, 0.0, 400.0);
        }
        assert!(!f.update(50, 0.0, 400.0));
    }

    #[test]
    fn kick_is_limited() {
        let mut f = Feather::new(100.0, 0.0, 7);
        for _ in 0..KICKS {
            assert!(f.kick(90.0));
            while !f.landed() {
                f.update(50, 0.0, 400.0);
            }
            f.update(50, 0.0, 400.0);
        }
        assert!(!f.kick(90.0));
    }

    #[test]
    fn every_fall_differs() {
        let yol = |seed| {
            let mut f = Feather::new(200.0, 300.0, seed);
            (0..60).map(|_| { f.update(50, 0.0, 400.0); (f.x as i32, f.lift as i32) }).collect::<Vec<_>>()
        };
        assert_ne!(yol(1), yol(2));
        // Sıçrama yok: bir karede en çok birkaç piksel.
        for seed in 1..40 {
            assert!(yol(seed).windows(2).all(|w| (w[1].0 - w[0].0).abs() <= 8 && (w[1].1 - w[0].1).abs() <= 8), "{seed}");
        }
    }

    #[test]
    fn art_is_rectangular() {
        assert!(ART.iter().all(|r| r.len() == W));
        for t in [-2, 0, 2, FLAT] {
            let (px, w, h) = image(2, t);
            assert_eq!(px.len(), (w * h * 4) as usize);
            assert!(px.iter().skip(3).step_by(4).filter(|a| **a != 0).count() > 200, "{t}");
        }
    }
}
