//! Tüy: yukarıdan süzülerek düşer, kediler kovalar, pati yiyince bir kez daha havalanır.
//! Koordinatlar oyun pikselidir; `lift` zeminden yükseklik (yukarı artı). Çizim koddaki karelerden gelir.

pub const ID: &str = "tuy";
pub const W: usize = 11;
pub const H: usize = 17;
/// Düşme hızı (oyun pikseli / sn).
const FALL: f32 = 38.0;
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

/// `scale` kat büyütülmüş, önceden çarpılmış RGBA; `flip` yatay aynalar (salınım). (veri, genişlik, yükseklik)
pub fn image(scale: u32, flip: bool) -> (Vec<u8>, i32, i32) {
    let s = scale.max(1) as usize;
    let (w, h) = (W * s, H * s);
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let ax = if flip { W - 1 - x / s } else { x / s };
            let col: [u8; 4] = match ART[y / s].as_bytes()[ax] {
                b'k' => [72, 62, 82, 255],
                b'w' => [250, 246, 236, 255],
                b'g' => [190, 200, 222, 255],
                b's' => [176, 138, 104, 255],
                _ => continue,
            };
            out[(y * w + x) * 4..][..4].copy_from_slice(&col);
        }
    }
    (out, w as i32, h as i32)
}

#[derive(Clone, Debug)]
pub struct Feather {
    base_x: f32,
    pub x: f32,
    pub lift: f32,
    /// Yukarı hız (artı yükselir).
    vy: f32,
    t_ms: i32,
    rest_ms: i32,
    kicks: u8,
}

impl Feather {
    pub fn new(x: f32, lift: f32) -> Feather {
        Feather { base_x: x, x, lift: lift.max(0.0), vy: -FALL, t_ms: 0, rest_ms: REST_MS, kicks: 0 }
    }

    pub fn landed(&self) -> bool {
        self.lift <= 0.0
    }

    /// Salınımın yönü (çizim aynalama).
    pub fn flip(&self) -> bool {
        !self.landed() && (self.t_ms as f32 / 420.0).cos() < 0.0
    }

    /// İlerletir; `false`: ömrü bitti.
    pub fn update(&mut self, dt_ms: u32, min_x: f32, max_x: f32) -> bool {
        let sec = dt_ms as f32 / 1000.0;
        if self.landed() && self.vy <= 0.0 {
            self.rest_ms -= dt_ms as i32;
            return self.rest_ms > 0;
        }
        self.t_ms += dt_ms as i32;
        self.vy = (self.vy - 120.0 * sec).max(-FALL);
        self.lift = (self.lift + self.vy * sec).max(0.0);
        self.x = (self.base_x + (self.t_ms as f32 / 420.0).sin() * 14.0).clamp(min_x, max_x.max(min_x));
        true
    }

    /// Pati yedi: hafifçe yana uçup yeniden yükselir. Hak kalmadıysa `false`.
    pub fn kick(&mut self, from_x: f32) -> bool {
        if self.kicks >= KICKS || self.lift > 12.0 || self.vy > 0.0 {
            return false;
        }
        self.kicks += 1;
        self.vy = 90.0;
        self.lift = self.lift.max(1.0);
        self.base_x = self.x + if self.x >= from_x { 28.0 } else { -28.0 };
        self.rest_ms = REST_MS;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_rests_and_dies() {
        let mut f = Feather::new(100.0, 300.0);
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
        let mut f = Feather::new(100.0, 0.0);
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
    fn art_is_rectangular() {
        assert!(ART.iter().all(|r| r.len() == W));
        assert_eq!(image(2, true).0.len(), W * H * 16);
    }
}
