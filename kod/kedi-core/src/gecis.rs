//! Ateş geçişi: uçabilen karakter alçalır, yere konmadan ateş püskürterek uçar, yeniden yükselir.
//! Yalnız `dive`, `strafe`, `stream`, `blaze` ve `smoke` klipleri olan paketlerde vardır.
//! Yerdeki alevler burada tutulur ve çizilir; karakterin durum makinesi `behavior.rs` içindedir.
use crate::pack::{Clip, Pack};
use crate::rng::Rng;

/// Klipler (her yön için ayrı).
pub const KLIPLER: [&str; 5] = ["dive", "strafe", "stream", "blaze", "smoke"];

/// Yatay yollar (sprite pikseli): dalış, yükseliş; alçak uçuş hızı (sprite pikseli/sn).
pub const DALIS_DX: f32 = 170.0;
pub const YUKSELIS_DX: f32 = 200.0;
pub const HIZ: f32 = 115.0;
/// On a narrow screen the pass may shrink to this share of its way (steeper, slower).
pub const EN_DAR: f32 = 0.62;
pub const DALIS_MS: i64 = 1100;
pub const YUKSELIS_MS: i64 = 1600;
/// Alçak uçuşun en kısa ve en uzun süresi.
pub const GECIS_MS: (i64, i64) = (900, 3600);
/// Ateş boyu çarpanı.
pub const BOY: (f32, f32) = (0.75, 1.15);
const EN_KUCUK_BOY: f32 = 0.55;
/// İki alev yaması arası.
pub const YAMA_MS: i64 = 180;
const DUMAN_MS: u64 = 1440;
const IZ_MS: u64 = 3000;
const EN_COK_YAMA: usize = 80;
/// Alevlerin klipteki boya oranı.
const IRILIK: f32 = 1.3;

/// Bu yöne ateş geçişi için klipler tam mı.
pub fn var(pack: &Pack, yon: &str) -> bool {
    KLIPLER.iter().all(|k| pack.has(&format!("{k}_{yon}")))
}

/// Ateş akışının ağızdan yere dikey boyu (boy çarpanı 1 iken) ve ağzın ayaktan yüksekliği.
pub fn olculer(pack: &Pack, yon: &str) -> Option<(f32, f32)> {
    let agiz = pack.get(&format!("strafe_{yon}"))?.mouth.first()?[1];
    let akis = pack.get(&format!("stream_{yon}"))?.mouth.first()?[1];
    Some((akis, agiz))
}

/// Alçak uçuş yüksekliği ve ateş boyu: tavan alçaksa ateş kısalır; çok alçaksa geçiş yapılmaz.
pub fn alcak_yukseklik(pack: &Pack, yon: &str, tavan: f32, rng: &mut Rng) -> Option<(f32, f32)> {
    let (akis, agiz) = olculer(pack, yon)?;
    let istenen = BOY.0 + rng.next_f32() * (BOY.1 - BOY.0);
    let boy = istenen.min((tavan + agiz) / akis);
    (boy >= EN_KUCUK_BOY).then(|| ((akis * boy - agiz).max(0.0), boy))
}

/// Yerdeki bir alev.
#[derive(Debug, Clone)]
pub struct Yama {
    /// Oyun pikseli.
    pub x: f32,
    pub dogum: u64,
    pub omur: u64,
    pub boy: f32,
    pub ayna: bool,
    pub faz: u32,
    /// Sağa mı bakan klipler kullanılacak.
    pub sag: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Yangin {
    pub yamalar: Vec<Yama>,
    sayac: u32,
}

impl Yangin {
    pub fn ekle(&mut self, x: f32, simdi: u64, sag: bool, rng: &mut Rng) {
        // Yan yana aynı boyda alev olmasın: yavaş dalga, rastgele pay, arada büyük bir alev.
        let dalga = 0.5 + 0.5 * (self.sayac as f32 * 0.9 + rng.next_f32()).sin();
        let buyuk = if rng.next_f32() < 0.18 { 0.45 } else { 0.0 };
        self.sayac += 1;
        if self.yamalar.len() >= EN_COK_YAMA {
            self.yamalar.remove(0);
        }
        self.yamalar.push(Yama {
            x,
            dogum: simdi,
            omur: rng.range_u32(3600, 5200) as u64,
            boy: 0.55 + 0.35 * dalga + buyuk,
            ayna: rng.next_f32() < 0.5,
            faz: rng.range_u32(0, 11),
            sag,
        });
    }

    /// One small flame that goes out quickly (a sneeze).
    pub fn kucuk(&mut self, x: f32, simdi: u64, sag: bool) {
        self.yamalar.push(Yama { x, dogum: simdi, omur: 1300, boy: 0.5, ayna: false, faz: (simdi % 11) as u32, sag });
    }

    pub fn temizle(&mut self, simdi: u64) {
        self.yamalar.retain(|y| simdi.saturating_sub(y.dogum) < y.omur + DUMAN_MS + IZ_MS);
    }

    pub fn yaniyor(&self) -> bool {
        !self.yamalar.is_empty()
    }
}

/// Önceden çarpılmış BGRA tampona tek piksel bindirir.
fn koy(out: &mut [u8], w: u32, h: u32, x: i32, y: i32, (r, g, b): (u8, u8, u8), a: u32) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 || a == 0 {
        return;
    }
    let o = ((y as u32 * w + x as u32) * 4) as usize;
    let (a, ters) = (a.min(255), 255 - a.min(255));
    for (i, c) in [b, g, r].into_iter().enumerate() {
        out[o + i] = (c as u32 * a / 255 + out[o + i] as u32 * ters / 255) as u8;
    }
    out[o + 3] = (a + out[o + 3] as u32 * ters / 255) as u8;
}

/// Yumuşak elips: ortada `a`, kenarda 0.
#[allow(clippy::too_many_arguments)]
fn elips(out: &mut [u8], w: u32, h: u32, (cx, cy): (f32, f32), (rx, ry): (f32, f32), renk: (u8, u8, u8), a: f32) {
    for y in (cy - ry) as i32..=(cy + ry) as i32 {
        for x in (cx - rx) as i32..=(cx + rx) as i32 {
            let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
            if d < 1.0 {
                koy(out, w, h, x, y, renk, (a * (1.0 - d)) as u32);
            }
        }
    }
}

/// Kareyi verilen dikdörtgene (en yakın komşu) çizer.
#[allow(clippy::too_many_arguments)]
pub fn kare(out: &mut [u8], w: u32, h: u32, clip: &Clip, frame: u32, (x0, y0): (i32, i32), (dw, dh): (i32, i32), ayna: bool) {
    for dy in 0..dh.max(0) {
        let sy = ((dy as u32 * clip.frame_h) / dh as u32).min(clip.frame_h - 1);
        for dx in 0..dw.max(0) {
            let mut sx = ((dx as u32 * clip.frame_w) / dw as u32).min(clip.frame_w - 1);
            if ayna {
                sx = clip.frame_w - 1 - sx;
            }
            let [r, g, b, a] = clip.pixel(frame, sx, sy);
            koy(out, w, h, x0 + dx, y0 + dy, (r, g, b), a as u32);
        }
    }
}

/// Yerdeki alevler. `dunya`: oyun pikseli başına ekran pikseli, `s`: karakterin çizim ölçeği,
/// `zemin`: zeminin ekran satırı.
#[allow(clippy::too_many_arguments)]
pub fn ciz(out: &mut [u8], w: u32, h: u32, pack: &Pack, yangin: &Yangin, simdi: u64, dunya: f32, s: f32, zemin: i32) {
    let z = zemin as f32;
    let yas = |y: &Yama| simdi.saturating_sub(y.dogum);
    // Önce is izi ve parıltı, sonra alevler (büyükler arkada).
    for y in &yangin.yamalar {
        let (t, x) = (yas(y), y.x * dunya);
        let kalan = (y.omur + DUMAN_MS + IZ_MS).saturating_sub(t) as f32 / IZ_MS as f32;
        let iz = (t as f32 / 600.0).min(1.0) * kalan.min(1.0);
        elips(out, w, h, (x, z - 1.0 * s), (20.0 * s * y.boy.max(0.7), 3.5 * s), (20, 16, 18), 190.0 * iz);
        if t < y.omur {
            elips(out, w, h, (x, z - 8.0 * s), (30.0 * s * y.boy, 24.0 * s * y.boy), (255, 140, 40), 34.0 * (t as f32 / 450.0).min(1.0));
        }
    }
    let mut sira: Vec<&Yama> = yangin.yamalar.iter().collect();
    sira.sort_by(|a, b| b.boy.total_cmp(&a.boy));
    for y in sira {
        let t = yas(y);
        let yon = if y.sag { "right" } else { "left" };
        let yanan = t < y.omur;
        if !yanan && t >= y.omur + DUMAN_MS {
            // Köz: arada yanıp sönen noktalar.
            for j in 0..3u32 {
                if (t / 90 + (j * 3 + y.faz) as u64) % 9 < 4 {
                    let dx = ((y.faz * 7 + j * 11) % 23) as f32 - 11.0;
                    elips(out, w, h, ((y.x * dunya) + dx * s, z - 1.5 * s), (1.6 * s, 1.6 * s), (255, 120, 40), 255.0);
                }
            }
            continue;
        }
        let Some(clip) = pack.get(&format!("{}_{yon}", if yanan { "blaze" } else { "smoke" })) else { continue };
        let (frame, en, boy) = if yanan {
            // Büyüyerek tutuşur, sonuna doğru küçülür.
            let buyume = (0.35 + t as f32 / 630.0).min(1.0) * (1.0 - 0.35 * (1.0 - (y.omur - t) as f32 / 1100.0).max(0.0));
            let frame = ((t / clip.frame_ms as u64) as u32 + y.faz) % clip.frame_count;
            (frame, y.boy, y.boy * buyume)
        } else {
            (((t - y.omur) / clip.frame_ms as u64).min(clip.frame_count as u64 - 1) as u32, y.boy, y.boy)
        };
        let (dw, dh) = ((clip.frame_w as f32 * en * IRILIK * s).round() as i32, (clip.frame_h as f32 * boy * IRILIK * s).round() as i32);
        let x0 = (y.x * dunya).round() as i32 - dw / 2;
        kare(out, w, h, clip, frame, (x0, zemin - dh + (2.0 * s) as i32), (dw, dh), y.ayna);
        // Kıvılcım.
        if yanan && y.faz < 4 {
            let k = (t / 90 + y.faz as u64) % 14;
            let dx = 5.0 * (k as f32 * 0.7 + y.faz as f32).sin();
            let kx = y.x * dunya + dx * s;
            let ky = z - (26.0 * y.boy + 3.0 * k as f32) * s;
            elips(out, w, h, (kx, ky), (1.8 * s, 1.8 * s), (255, 190, 60), 255.0);
        }
    }
}
