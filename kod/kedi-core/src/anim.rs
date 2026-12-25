/// Tek bir klibin kare sayacı.
#[derive(Clone, Debug)]
pub struct Player {
    frame_count: u32,
    frame_ms: u32,
    looped: bool,
    elapsed_ms: u64,
    reversed: bool,
    /// Kare başına süreler (ms). Boşsa hepsi `frame_ms`.
    durations: Vec<u32>,
}

impl Player {
    pub fn new(frame_count: u32, frame_ms: u32, looped: bool) -> Player {
        Player {
            frame_count: frame_count.max(1),
            frame_ms: frame_ms.max(1),
            looped,
            elapsed_ms: 0,
            reversed: false,
            durations: Vec::new(),
        }
    }

    /// Kare başına süre verir. Uzunluğu kare sayısına uymuyorsa yok sayılır.
    pub fn with_durations(mut self, d: &[u32]) -> Player {
        if d.len() == self.frame_count as usize && d.iter().all(|x| *x > 0) {
            self.durations = d.to_vec();
        }
        self
    }

    /// Klibi sondan başa doğru oynatır (köprü klipleri geri dönüşte kullanılır).
    pub fn reversed(mut self, reversed: bool) -> Player {
        self.reversed = reversed;
        self
    }

    pub fn is_reversed(&self) -> bool {
        self.reversed
    }

    /// Döngülü klipte bir sonraki döngü başına kalan süre (ms). Tam başta 0.
    /// Bir döngünün süresi (ms).
    pub fn cycle_ms(&self) -> u64 {
        if self.durations.is_empty() {
            self.frame_count as u64 * self.frame_ms as u64
        } else {
            self.durations.iter().map(|d| *d as u64).sum()
        }
    }

    pub fn cycle_remaining_ms(&self) -> u64 {
        let cycle = self.cycle_ms();
        let pos = self.elapsed_ms % cycle;
        if pos == 0 { 0 } else { cycle - pos }
    }

    pub fn tick(&mut self, dt_ms: u32) {
        self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms as u64);
        if self.looped {
            let cycle = self.cycle_ms();
            self.elapsed_ms %= cycle;
        } else {
            let end = self.cycle_ms();
            if self.elapsed_ms > end {
                self.elapsed_ms = end;
            }
        }
    }

    pub fn frame(&self) -> u32 {
        if !self.durations.is_empty() {
            // Ters oynarken süreler de tersine döner: her kare kendi süresini korur.
            let n = self.durations.len();
            let mut kalan = self.elapsed_ms;
            for i in 0..n {
                let k = if self.reversed { n - 1 - i } else { i };
                let d = self.durations[k] as u64;
                if kalan < d {
                    return k as u32;
                }
                kalan -= d;
            }
            return if self.reversed { 0 } else { self.frame_count - 1 };
        }
        let f = (self.elapsed_ms / self.frame_ms as u64) as u32;
        let f = f.min(self.frame_count - 1);
        if self.reversed {
            self.frame_count - 1 - f
        } else {
            f
        }
    }

    /// The frame and how long it has been on the screen (ms).
    pub fn frame_since(&self) -> (u32, u64) {
        let f = self.frame();
        let mut start = self.clone();
        start.seek(f);
        (f, self.elapsed_ms.saturating_sub(start.elapsed_ms))
    }

    pub fn finished(&self) -> bool {
        !self.looped && self.elapsed_ms >= self.cycle_ms()
    }

    /// Verilen karenin başına gider (klibi donmuş tutmak için).
    pub fn seek(&mut self, frame: u32) {
        let f = frame.min(self.frame_count - 1) as usize;
        let k = if self.reversed { self.frame_count as usize - 1 - f } else { f };
        self.elapsed_ms = if self.durations.is_empty() {
            k as u64 * self.frame_ms as u64
        } else if self.reversed {
            self.durations.iter().rev().take(k).map(|d| *d as u64).sum()
        } else {
            self.durations.iter().take(k).map(|d| *d as u64).sum()
        };
    }

    pub fn reset(&mut self) {
        self.elapsed_ms = 0;
    }
}
