/// Tek bir klibin kare sayacı.
#[derive(Clone, Debug)]
pub struct Player {
    frame_count: u32,
    frame_ms: u32,
    looped: bool,
    elapsed_ms: u64,
    reversed: bool,
}

impl Player {
    pub fn new(frame_count: u32, frame_ms: u32, looped: bool) -> Player {
        Player {
            frame_count: frame_count.max(1),
            frame_ms: frame_ms.max(1),
            looped,
            elapsed_ms: 0,
            reversed: false,
        }
    }

    /// Klibi sondan başa doğru oynatır (köprü klipleri geri dönüşte kullanılır).
    pub fn reversed(mut self, reversed: bool) -> Player {
        self.reversed = reversed;
        self
    }

    /// Döngülü klipte bir sonraki döngü başına kalan süre (ms). Tam başta 0.
    /// Bir döngünün süresi (ms).
    pub fn cycle_ms(&self) -> u64 {
        self.frame_count as u64 * self.frame_ms as u64
    }

    pub fn cycle_remaining_ms(&self) -> u64 {
        let cycle = self.frame_count as u64 * self.frame_ms as u64;
        let pos = self.elapsed_ms % cycle;
        if pos == 0 { 0 } else { cycle - pos }
    }

    pub fn tick(&mut self, dt_ms: u32) {
        self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms as u64);
        if self.looped {
            let cycle = self.frame_count as u64 * self.frame_ms as u64;
            self.elapsed_ms %= cycle;
        } else {
            let end = self.frame_count as u64 * self.frame_ms as u64;
            if self.elapsed_ms > end {
                self.elapsed_ms = end;
            }
        }
    }

    pub fn frame(&self) -> u32 {
        let f = (self.elapsed_ms / self.frame_ms as u64) as u32;
        let f = f.min(self.frame_count - 1);
        if self.reversed {
            self.frame_count - 1 - f
        } else {
            f
        }
    }

    pub fn finished(&self) -> bool {
        !self.looped && self.elapsed_ms >= self.frame_count as u64 * self.frame_ms as u64
    }

    pub fn reset(&mut self) {
        self.elapsed_ms = 0;
    }
}
