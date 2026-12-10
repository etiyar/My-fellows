use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Temperament {
    pub energy: u8,
    pub sleepiness: u8,
    pub playfulness: u8,
    pub neediness: u8,
    pub sociability: u8,
    pub zoomies: u8,
}

impl Temperament {
    /// Sürgü sırası: enerji, uykululuk, oyunculuk, yapışkanlık, sosyallik, çılgınlık.
    pub const TRAIT_COUNT: usize = 6;
    pub const TRAIT_LABELS: [&'static str; 6] = [
        "Enerji",
        "Uykululuk",
        "Oyunculuk",
        "Yapışkanlık",
        "Sosyallik",
        "Çılgınlık",
    ];

    /// `idx`. özelliğin değeri (0 ile 100). Geçersiz sıra için 0.
    pub fn get(&self, idx: usize) -> u8 {
        match idx {
            0 => self.energy,
            1 => self.sleepiness,
            2 => self.playfulness,
            3 => self.neediness,
            4 => self.sociability,
            5 => self.zoomies,
            _ => 0,
        }
    }

    /// `idx`. özelliği 0 ile 100 arasına kırparak ayarlar. Geçersiz sıra yok sayılır.
    pub fn set(&mut self, idx: usize, v: u8) {
        let v = v.min(100);
        match idx {
            0 => self.energy = v,
            1 => self.sleepiness = v,
            2 => self.playfulness = v,
            3 => self.neediness = v,
            4 => self.sociability = v,
            5 => self.zoomies = v,
            _ => {}
        }
    }

    pub fn sakin_nazli() -> Temperament {
        Temperament {
            energy: 25,
            sleepiness: 80,
            playfulness: 30,
            neediness: 90,
            sociability: 50,
            zoomies: 10,
        }
    }
    pub fn dengeli() -> Temperament {
        Temperament {
            energy: 55,
            sleepiness: 50,
            playfulness: 50,
            neediness: 50,
            sociability: 50,
            zoomies: 40,
        }
    }
    pub fn tembel() -> Temperament {
        Temperament {
            energy: 15,
            sleepiness: 95,
            playfulness: 20,
            neediness: 60,
            sociability: 40,
            zoomies: 5,
        }
    }
    pub fn hareketli() -> Temperament {
        Temperament {
            energy: 75,
            sleepiness: 30,
            playfulness: 70,
            neediness: 40,
            sociability: 60,
            zoomies: 60,
        }
    }
    pub fn enerjik_deli() -> Temperament {
        Temperament {
            energy: 90,
            sleepiness: 30,
            playfulness: 85,
            neediness: 60,
            sociability: 70,
            zoomies: 85,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub walk_px_s: f32,
    pub idle_ms: (u32, u32),
    pub w_walk: f32,
    pub w_run: f32,
    pub w_stretch: f32,
    pub w_yawn: f32,
    pub w_roll: f32,
    pub w_sleep: f32,
    /// Uyku süresi aralığı (ms).
    pub sleep_ms: (u32, u32),
}

#[derive(Deserialize)]
struct Table {
    walk_px_s_base: f32,
    walk_px_s_per_energy: f32,
    idle_ms_max_base: f32,
    idle_ms_max_per_energy: f32,
    idle_ms_min_base: f32,
    idle_ms_min_per_energy: f32,
    w_walk_base: f32,
    w_walk_per_energy: f32,
    w_run_base: f32,
    w_run_per_zoomies: f32,
    w_stretch_base: f32,
    w_stretch_per_sleepiness: f32,
    w_yawn_base: f32,
    w_yawn_per_sleepiness: f32,
    w_roll_base: f32,
    w_roll_per_neediness: f32,
    w_sleep_base: f32,
    w_sleep_per_sleepiness: f32,
    sleep_ms_min: u32,
    sleep_ms_max: u32,
}

impl Params {
    pub fn from_temperament(t: &Temperament) -> Params {
        let tb: Table = serde_json::from_str(include_str!("../data/mizac_eslesme.json"))
            .expect("mizac_eslesme.json gömülü ve geçerli olmalı");
        let e = t.energy as f32;
        let s = t.sleepiness as f32;
        let n = t.neediness as f32;
        let z = t.zoomies as f32;
        let idle_min = (tb.idle_ms_min_base + tb.idle_ms_min_per_energy * e).max(500.0);
        let idle_max = (tb.idle_ms_max_base + tb.idle_ms_max_per_energy * e).max(idle_min + 500.0);
        Params {
            walk_px_s: tb.walk_px_s_base + tb.walk_px_s_per_energy * e,
            idle_ms: (idle_min as u32, idle_max as u32),
            w_walk: tb.w_walk_base + tb.w_walk_per_energy * e,
            w_run: tb.w_run_base + tb.w_run_per_zoomies * z,
            w_stretch: tb.w_stretch_base + tb.w_stretch_per_sleepiness * s,
            w_yawn: tb.w_yawn_base + tb.w_yawn_per_sleepiness * s,
            w_roll: tb.w_roll_base + tb.w_roll_per_neediness * n,
            w_sleep: tb.w_sleep_base + tb.w_sleep_per_sleepiness * s,
            sleep_ms: (tb.sleep_ms_min, tb.sleep_ms_max),
        }
    }
}
