//! Oyun yumağı: yerçekimi, yumuşak düşüş ve yuvarlanma. Yumak lastik top değildir: düşünce ezilir, bir kez
//! hafifçe seker, dönerek yuvarlanır ve kısa yolda durur. Koordinatlar oyun pikselidir;
//! `h` zeminden yüksekliktir (yukarı artı). Çizim ve fare tutma kabukta, fizik burada.

/// Topun yarıçapı (oyun pikseli).
pub const RADIUS: f32 = 6.0;
const GRAVITY: f32 = crate::tasima::YERCEKIMI;
/// Yere çarpınca dikey hızın korunan oranı: sekme yüksekliği düşüş yüksekliğine göre değişir.
const RESTITUTION: f32 = 0.22;
/// Bu dikey hızın altındaki sekme olmaz, top yerde yuvarlanır.
const MIN_BOUNCE_SPEED: f32 = 45.0;
/// Yuvarlanırken saniyedeki yavaşlama (hızın oranı).
const ROLL_DRAG: f32 = 1.2;
/// Yün zemine tutunur: hızdan bağımsız sabit yavaşlama (px/sn²).
const ROLL_FRICTION: f32 = 110.0;
/// Yere değince yatay hızın korunan oranı.
const LANDING_GRIP: f32 = 0.6;
/// Kenara çarpınca korunan hız oranı.
const WALL_KEEP: f32 = 0.25;
/// Ezilme süresi ve ezilme yapan en düşük çarpma hızı.
const SQUASH_MS: f32 = 130.0;
const SQUASH_MIN_HIT: f32 = 180.0;
const REST_SPEED: f32 = 18.0;
const MAX_THROW: f32 = 650.0;
const STEP_MS: f32 = 8.0;

/// Kedilerin gördüğü top durumu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallInfo {
    pub x: f32,
    pub h: f32,
    /// İmleçle tutuluyor.
    pub held: bool,
    /// Held by the hand of the user, not by a pet.
    pub hand: bool,
    /// Yerde durgun.
    pub resting: bool,
    /// Yatay hız (işaretli, px/sn).
    pub vx: f32,
    /// Bırakıldığından beri geçen süre (ms); hiç tutulmadıysa çok büyük.
    pub since_release_ms: i64,
}

#[derive(Clone, Debug)]
pub struct Ball {
    x: f32,
    h: f32,
    vx: f32,
    vh: f32,
    held: bool,
    by_pet: bool,
    since_release_ms: i64,
    bounces: u32,
    /// Dönme açısı (radyan, saat yönü artı): yuvarlandığı yolla orantılı.
    angle: f32,
    radius: f32,
    squash_ms: f32,
    /// İpin geldiği yan: -1 solda, 1 sağda (gidişin tersi).
    tail: f32,
}

impl Ball {
    /// Yerde, durgun bir top.
    pub fn new(x: f32) -> Ball {
        Ball {
            x,
            h: 0.0,
            vx: 0.0,
            vh: 0.0,
            held: false,
            by_pet: false,
            since_release_ms: i64::MAX / 4,
            bounces: 0,
            angle: 0.0,
            radius: RADIUS,
            squash_ms: 0.0,
            tail: 1.0,
        }
    }

    /// Çizilen yarıçap (oyun pikseli): dönme, alınan yolla uyuşsun diye.
    pub fn set_radius(&mut self, r: f32) {
        self.radius = r.max(1.0);
    }

    pub fn angle(&self) -> f32 {
        self.angle
    }

    /// 1.0 yuvarlak; düşünce kısa süre 0.84'e kadar basılır.
    pub fn squash(&self) -> f32 {
        1.0 - 0.16 * (self.squash_ms / SQUASH_MS).clamp(0.0, 1.0)
    }

    pub fn tail(&self) -> f32 {
        self.tail
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn h(&self) -> f32 {
        self.h
    }

    pub fn vx(&self) -> f32 {
        self.vx
    }

    pub fn is_held(&self) -> bool {
        self.held && !self.by_pet
    }

    /// Moves by its own physics or with the hand of the user, so the shell should draw it smoothly.
    /// With a pet it moves at the pace of the drawing.
    pub fn needs_smooth(&self) -> bool {
        self.is_held() || !self.held && !self.is_resting()
    }

    pub fn is_resting(&self) -> bool {
        !self.held && self.h <= 0.0 && self.vh == 0.0 && self.vx == 0.0
    }

    /// Yere kaç kez sekti (son bırakıştan beri).
    pub fn bounces(&self) -> u32 {
        self.bounces
    }

    /// İmleç topu tutarken her karede çağrılır: top imleci izler, hız kestirilir.
    pub fn hold(&mut self, x: f32, h: f32, dt_ms: u32) {
        self.by_pet = false; // the hand takes it out of the mouth
        let dt = (dt_ms as f32 / 1000.0).max(0.001);
        if self.held {
            let vx = (x - self.x) / dt;
            let vh = (h - self.h) / dt;
            self.vx = self.vx * 0.5 + vx * 0.5;
            self.vh = self.vh * 0.5 + vh * 0.5;
        } else {
            self.held = true;
            self.vx = 0.0;
            self.vh = 0.0;
        }
        self.squash_ms = 0.0;
        self.x = x;
        self.h = h.max(0.0);
    }

    /// Bırakır; son hareketin hızıyla fırlar.
    pub fn release(&mut self) {
        if !self.held {
            return;
        }
        self.held = false;
        self.vx = self.vx.clamp(-MAX_THROW, MAX_THROW);
        self.vh = self.vh.clamp(-MAX_THROW, MAX_THROW);
        self.since_release_ms = 0;
        self.bounces = 0;
    }

    /// Kedi vurur: `dir` -1 ya da 1.
    pub fn kick(&mut self, dir: f32, speed: f32) {
        if self.held {
            return;
        }
        self.vx = dir.signum() * speed;
        self.vh = 70.0;
        self.h = self.h.max(0.5);
        self.since_release_ms = 0;
        self.bounces = 0;
    }

    /// A pet has it in its mouth or paws (`at`), or has just let go. The hand of the user comes first.
    pub fn follow(&mut self, at: Option<(f32, f32)>, dt_ms: u32) {
        match at {
            Some((x, h)) if !self.held || self.by_pet => {
                self.hold(x, h, dt_ms);
                self.by_pet = true;
            }
            None if self.by_pet => {
                self.by_pet = false;
                (self.vx, self.vh) = (0.0, 0.0);
                self.release();
            }
            _ => {}
        }
    }

    pub fn info(&self) -> BallInfo {
        BallInfo {
            x: self.x,
            h: self.h,
            held: self.held,
            hand: self.is_held(),
            resting: self.is_resting(),
            vx: self.vx,
            since_release_ms: self.since_release_ms,
        }
    }

    pub fn update(&mut self, dt_ms: u32, min_x: f32, max_x: f32) {
        self.since_release_ms = self.since_release_ms.saturating_add(dt_ms as i64);
        if self.held {
            return;
        }
        let mut left = dt_ms as f32;
        while left > 0.0 {
            let ms = left.min(STEP_MS);
            left -= ms;
            self.step(ms / 1000.0, min_x, max_x);
        }
        self.x = self.x.clamp(min_x, max_x);
    }

    fn step(&mut self, dt: f32, min_x: f32, max_x: f32) {
        if self.h > 0.0 || self.vh != 0.0 {
            self.vh -= GRAVITY * dt;
            self.h += self.vh * dt;
            if self.h <= 0.0 {
                self.h = 0.0;
                let hit = -self.vh;
                if hit >= SQUASH_MIN_HIT {
                    self.squash_ms = SQUASH_MS;
                }
                if hit * RESTITUTION >= MIN_BOUNCE_SPEED {
                    self.vh = hit * RESTITUTION;
                    self.vx *= LANDING_GRIP;
                    self.bounces += 1;
                } else {
                    if hit >= SQUASH_MIN_HIT {
                        self.vx *= LANDING_GRIP;
                    }
                    self.vh = 0.0;
                }
            }
        }
        self.squash_ms = (self.squash_ms - dt * 1000.0).max(0.0);
        self.x += self.vx * dt;
        self.angle = (self.angle + self.vx * dt / self.radius).rem_euclid(std::f32::consts::TAU);
        if self.vx.abs() >= REST_SPEED {
            self.tail = -self.vx.signum();
        }
        if self.x < min_x {
            self.x = min_x;
            self.vx = self.vx.abs() * WALL_KEEP;
        } else if self.x > max_x {
            self.x = max_x;
            self.vx = -self.vx.abs() * WALL_KEEP;
        }
        if self.h <= 0.0 && self.vh == 0.0 {
            let v = (self.vx.abs() * (1.0 - ROLL_DRAG * dt) - ROLL_FRICTION * dt).max(0.0);
            self.vx = v * self.vx.signum();
            if self.vx.abs() < REST_SPEED {
                self.vx = 0.0;
            }
        }
    }
}

/// Topun 12x12 pikselli resmi (BGRA, önceden çarpılmış alfa), kabuk `scale` ile büyütür.
/// Renkler: terrakota gövde, koyu kahve kontur, krem parlama.
pub fn sprite() -> (Vec<u8>, usize) {
    const N: usize = 12;
    let c = (N as f32 - 1.0) / 2.0;
    let mut px = vec![0u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt();
            let rgb = if d > 5.9 {
                continue;
            } else if d > 4.7 {
                (62, 44, 40)
            } else if x + y < 9 && x >= 3 && y >= 3 && (x as i32 - 4).abs() + (y as i32 - 4).abs() <= 1 {
                (252, 246, 232)
            } else if (x + 2 * y) % 5 == 0 && d < 4.2 && d > 1.0 && (y == 5 || y == 6) {
                (150, 66, 40)
            } else {
                (214, 112, 74)
            };
            let i = (y * N + x) * 4;
            px[i] = rgb.2;
            px[i + 1] = rgb.1;
            px[i + 2] = rgb.0;
            px[i + 3] = 255;
        }
    }
    (px, N)
}
