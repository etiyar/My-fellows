//! Fareyle tutma, sallama, bırakma ve kanatla süzülme fiziği. Koordinatlar oyun pikselidir, `h` zeminden yukarı artı.
//!
//! Tutulan karakter göğsünden asılı sönümlü bir sarkaçtır. Bırakılınca ağırlık merkezi eğik atış yapar, gövde bu
//! sırada doğrulur. Aşamalar arasında konum da hız da sıçramaz: her aşama öncekinin son konum ve hızıyla başlar.

/// Gerçek ölçek: oturan kedi yaklaşık 45 cm ve 77 px, yani 1 m 171 px; 9,81 m/sn² = 1680 px/sn².
pub const YERCEKIMI: f32 = 1680.0;
/// Bırakılınca aktarılan en yüksek hız (yaklaşık 3,8 m/sn).
pub const EN_HIZLI_ATIS: f32 = 650.0;
/// Sallanırken en büyük yatıklık (50 derece).
pub const EN_YATIK: f32 = 0.873;
/// Karakterin bacaklarıyla karşılayamayacağı ivme sarkaca geçmez: el, kediyi en çok bu kadar hızlandırır.
const EN_BUYUK_IVME: f32 = 2.5 * YERCEKIMI;
/// Sönüm oranı: 2-3 salınımda durur.
const SONUM: f32 = 0.22;
/// Tutulan noktanın göğse kayma süresi (sn).
const KAVRAMA_S: f32 = 0.12;
/// Havada gövdenin doğrulma hızı (1/sn): yaklaşık 150 ms.
const DOGRULMA: f32 = 26.0;
const ADIM_S: f32 = 0.002;

/// Karakterin tutuluş ölçüleri.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beden {
    /// Göğüsten ağırlık merkezine (px): salınım süresini belirler.
    pub sarkac: f32,
    /// Göğüsten sarkan ayağa (px).
    pub gogus: f32,
    /// İmleci izleme gecikmesi (sn): ağır karakter daha geç gelir.
    pub gecikme: f32,
}

/// Elde ya da havada olan karakter. `x`, `h` göğsün (tutulan noktanın) yeridir.
#[derive(Clone, Debug)]
pub struct Tutus {
    pub beden: Beden,
    pub x: f32,
    pub h: f32,
    pub vx: f32,
    pub vh: f32,
    /// Gövdenin yatıklığı (radyan): artı ise ayaklar sağa savrulmuş.
    pub aci: f32,
    pub acisal: f32,
    /// Arka ayak ve kuyruğun yatıklığı: gövdeye bağlı ikinci, daha kısa ve gevşek sarkaç.
    pub ayak_aci: f32,
    ayak_hiz: f32,
    hedef: (f32, f32),
    /// Kavrama anında imleç ile göğüs arasındaki fark; kısa sürede sıfıra iner, karakter zıplamaz.
    fark: (f32, f32),
    kavrama_s: f32,
}

impl Tutus {
    /// Moves the whole grip sideways (the roaming area's origin changed).
    /// Its heights count from another floor.
    pub fn shift_up(&mut self, d: f32) {
        self.h += d;
        self.hedef.1 += d;
    }

    pub fn shift_x(&mut self, d: f32) {
        self.x += d;
        self.hedef.0 += d;
    }

    /// Göğsü (x, h) olan karakteri imleç (cx, ch) noktasından tutar.
    pub fn new(beden: Beden, x: f32, h: f32, cx: f32, ch: f32) -> Tutus {
        Tutus {
            beden,
            x,
            h,
            vx: 0.0,
            vh: 0.0,
            aci: 0.0,
            acisal: 0.0,
            ayak_aci: 0.0,
            ayak_hiz: 0.0,
            hedef: (cx, ch),
            fark: (x - cx, h - ch),
            kavrama_s: 0.0,
        }
    }

    pub fn hedefle(&mut self, cx: f32, ch: f32) {
        self.hedef = (cx, ch);
    }

    /// Ayağın yerden yüksekliği (gövde dikken).
    pub fn ayak(&self) -> f32 {
        self.h - self.beden.gogus
    }

    /// Elde: göğüs imleci izler, gövde sallanır.
    pub fn elde(&mut self, dt_ms: u32) {
        let w = 2.0 / self.beden.gecikme;
        adimla(dt_ms, |dt| {
            self.kavrama_s += dt;
            let k = (1.0 - self.kavrama_s / KAVRAMA_S).max(0.0);
            let k = k * k * (3.0 - 2.0 * k);
            let (tx, th) = (self.hedef.0 + self.fark.0 * k, (self.hedef.1 + self.fark.1 * k).max(self.beden.gogus));
            let ax = w * w * (tx - self.x) - 2.0 * w * self.vx;
            let ah = w * w * (th - self.h) - 2.0 * w * self.vh;
            self.vx += ax * dt;
            self.vh += ah * dt;
            self.x += self.vx * dt;
            self.h += self.vh * dt;
            if self.h < self.beden.gogus {
                self.h = self.beden.gogus;
                self.vh = self.vh.max(0.0);
            }
            self.salla(ax, ah, dt);
        });
    }

    fn salla(&mut self, ax: f32, ah: f32, dt: f32) {
        let l = self.beden.sarkac;
        let (ax, ah) = (ax.clamp(-EN_BUYUK_IVME, EN_BUYUK_IVME), ah.clamp(-YERCEKIMI, EN_BUYUK_IVME));
        let w0 = (YERCEKIMI / l).sqrt();
        let a = -(YERCEKIMI + ah) / l * self.aci.sin() - ax / l * self.aci.cos() - 2.0 * SONUM * w0 * self.acisal;
        self.acisal += a * dt;
        self.aci += self.acisal * dt;
        // Ayaklar gövdeyi biraz geç izler ve daha geç durulur.
        let wa = w0 * 1.15;
        self.ayak_hiz += (-wa * wa * (self.ayak_aci - self.aci) - 2.0 * 0.3 * wa * self.ayak_hiz) * dt;
        self.ayak_aci = (self.ayak_aci + self.ayak_hiz * dt).clamp(-1.3, 1.3);
        if self.aci.abs() > EN_YATIK {
            self.aci = self.aci.clamp(-EN_YATIK, EN_YATIK);
            if self.acisal * self.aci > 0.0 {
                self.acisal = 0.0;
            }
        }
    }

    fn merkez(&self) -> [f32; 4] {
        let (l, s, c) = (self.beden.sarkac, self.aci.sin(), self.aci.cos());
        [self.x + l * s, self.h - l * c, self.vx + l * self.acisal * c, self.vh + l * self.acisal * s]
    }

    /// Elden bırakma: çok hızlı savrulan karakterin hızı sınıra çekilir.
    pub fn birak(&mut self) {
        let [_, _, mx, mh] = self.merkez();
        let v = (mx * mx + mh * mh).sqrt();
        if v > EN_HIZLI_ATIS {
            let k = EN_HIZLI_ATIS / v;
            self.vx *= k;
            self.vh *= k;
            self.acisal *= k;
        }
    }

    /// Havada: ağırlık merkezi `(ax, ah)` ek ivmesiyle (kanat, hava) eğik atış yapar, gövde doğrulur.
    /// Ayak yere değerse çarpma hızını (artı) döndürür.
    pub fn havada(&mut self, dt_ms: u32, ax: f32, ah: f32, min_x: f32, max_x: f32) -> Option<f32> {
        let mut carpma = None;
        adimla(dt_ms, |dt| {
            if carpma.is_some() {
                return;
            }
            let [mut mx, mut mh, mut vx, mut vh] = self.merkez();
            let (bx, bh) = (ax, ah - YERCEKIMI);
            mx += vx * dt + 0.5 * bx * dt * dt;
            mh += vh * dt + 0.5 * bh * dt * dt;
            vx += bx * dt;
            vh += bh * dt;
            // Kritik sönümlü doğrulma: açı sıçramadan sıfıra iner.
            let a = -DOGRULMA * DOGRULMA * self.aci - 2.0 * DOGRULMA * self.acisal;
            self.acisal += a * dt;
            self.aci += self.acisal * dt;
            let (l, s, c) = (self.beden.sarkac, self.aci.sin(), self.aci.cos());
            self.x = mx - l * s;
            self.h = mh + l * c;
            self.vx = vx - l * self.acisal * c;
            self.vh = vh - l * self.acisal * s;
            if self.x < min_x || self.x > max_x {
                self.x = self.x.clamp(min_x, max_x); // kenarda durur, sekmez
                self.vx = 0.0;
            }
            if self.ayak() <= 0.0 && vh <= 0.0 {
                self.h = self.beden.gogus;
                carpma = Some(-vh);
            }
        });
        carpma
    }
}

impl Tutus {
    /// Puts the body somewhere in the air (thrown off by another pet).
    pub fn place(&mut self, x: f32, h: f32, vx: f32, vh: f32) {
        (self.x, self.h, self.vx, self.vh) = (x, h, vx, vh);
        (self.hedef, self.fark) = ((x, h), (0.0, 0.0));
    }

    /// On a parachute: free fall until `open_ms` gets positive, then the canopy takes over within a fifth of a second. The body
    /// swings under it like a pendulum. Returns the speed of the feet when they touch the floor.
    pub fn parasut(&mut self, dt_ms: u32, open_ms: i64, wind: f32, min_x: f32, max_x: f32) -> Option<f32> {
        let mut hit = None;
        let mut t = open_ms as f32 / 1000.0 - dt_ms as f32 / 1000.0;
        adimla(dt_ms, |dt| {
            if hit.is_some() {
                return;
            }
            t += dt;
            let open = (t / 0.2).clamp(0.0, 1.0);
            // A toy that opens at once. Faster high up, so the way down from the top of a big screen stays short.
            let want = -(0.22 * self.ayak() + 36.0);
            let brake = (15.0 * (want - self.vh)).clamp(-0.5 * YERCEKIMI, 2.5 * YERCEKIMI);
            self.vh += (-YERCEKIMI + open * (YERCEKIMI + brake)) * dt;
            let swing = (t * SWING).cos() * open;
            self.vx += open * 3.0 * (wind + 24.0 * swing - self.vx) * dt;
            // Critically damped towards the swing, so the lean from the hand does not jump.
            let lean = 0.17 * (t * SWING).sin() * open;
            self.acisal += (DOGRULMA * 6.0 * (lean - self.aci) - 2.0 * (DOGRULMA * 6.0f32).sqrt() * self.acisal) * dt;
            self.aci += self.acisal * dt;
            self.ayak_aci += (self.aci * 1.5 - self.ayak_aci) * (6.0 * dt).min(1.0);
            self.x = (self.x + self.vx * dt).clamp(min_x, max_x);
            self.h += self.vh * dt;
            if self.ayak() <= 0.0 && self.vh <= 0.0 {
                self.h = self.beden.gogus;
                hit = Some(-self.vh);
            }
        });
        hit
    }
}

/// How fast a body swings under a parachute (rad/s).
const SWING: f32 = 3.1;

fn adimla(dt_ms: u32, mut f: impl FnMut(f32)) {
    let n = ((dt_ms as f32 / 1000.0 / ADIM_S).ceil() as u32).max(1);
    if dt_ms > 0 {
        (0..n).for_each(|_| f(dt_ms as f32 / 1000.0 / n as f32));
    }
}

/// Kanadın bu karedeki itişi: aşağı vuruşta artı, kanat kalkarken eksi; bir döngüde ortalaması sıfır.
/// `ust`: her karede çizimin en üst satırı (kanat ucu). Uç alçalıyorsa kanat aşağı iniyordur.
pub fn kanat_itisi(ust: &[u32], kare: usize) -> f32 {
    let n = ust.len();
    if n < 2 {
        return 0.0;
    }
    let iner = |i: usize| ust[(i + 1) % n] > ust[i % n];
    let asagi = (0..n).filter(|i| iner(*i)).count();
    if asagi == 0 || asagi == n {
        return 0.0;
    }
    if iner(kare) { 1.0 } else { -(asagi as f32) / (n - asagi) as f32 }
}

/// Kanat çırpışının gövdeyi dalgalandıran ivmesi (yerçekiminin oranı).
pub const CIRPMA_G: f32 = 0.2;
/// Bırakılan ejderha önce serbest düşer, sonra kanat açar; taşıma gücü yumuşakça gelir.
pub const KANAT_ACMA_MS: i64 = 120;
pub const KANAT_DOLMA_MS: f32 = 300.0;
/// Bundan alçakta kanat açacak zaman yoktur.
pub const KANAT_ICIN_YUKSEKLIK: f32 = 60.0;

/// Kanatla süzülüşün düşey ivmesi: ağırlığı taşır, düşüşü söndürür, yere yaklaştıkça yavaşlatır.
/// `t_ms` bırakılalı geçen süre, `ayak` ayağın yüksekliği, `vh` düşey hız, `itis` `kanat_itisi`.
pub fn kanat_ivmesi(t_ms: i64, ayak: f32, vh: f32, itis: f32) -> f32 {
    hover(t_ms, -(1.6 * ayak + 14.0).min(150.0), vh, itis)
}

/// The lift of the wings that brings the body to the speed `want` (upwards positive), `t_ms` after it was let go.
pub fn hover(t_ms: i64, want: f32, vh: f32, push: f32) -> f32 {
    let open = ((t_ms - KANAT_ACMA_MS) as f32 / KANAT_DOLMA_MS).clamp(0.0, 1.0);
    let more = (6.0 * (want - vh)).clamp(-0.6 * YERCEKIMI, 1.6 * YERCEKIMI);
    open * (YERCEKIMI + more + CIRPMA_G * YERCEKIMI * push)
}
