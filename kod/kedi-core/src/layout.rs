/// Çalışma alanı sıfır ya da ters boyutluysa 1920x1080 varsayılanına düşer.
/// Girdi: (sol, üst, sağ, alt). Çıktı aynı sırada.
pub fn normalize_work_area(l: i32, t: i32, r: i32, b: i32) -> (i32, i32, i32, i32) {
    if r - l < 64 || b - t < 64 {
        (0, 0, 1920, 1080)
    } else {
        (l, t, r, b)
    }
}

/// Üst pencerenin yüksekliği: en büyük tuval yüksekliği x ölçek + 8 piksel pay.
pub fn overlay_height(max_canvas_h: u32, scale: u32) -> i32 {
    (max_canvas_h * scale.max(1) + 8) as i32
}

/// İmleç kedinin üstünde `hold_ms` boyunca kalırsa bir kez okşama verir.
/// Kedinin üstünden ayrılınca sıfırlanır; aynı hover'da ikinci kez tetiklenmez.
#[derive(Debug, Default, Clone)]
pub struct HoverTimer {
    hover_ms: u32,
    fired: bool,
}

impl HoverTimer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, dt_ms: u32, over_cat: bool, hold_ms: u32) -> bool {
        if !over_cat {
            self.hover_ms = 0;
            self.fired = false;
            return false;
        }
        self.hover_ms = self.hover_ms.saturating_add(dt_ms);
        if !self.fired && self.hover_ms >= hold_ms {
            self.fired = true;
            return true;
        }
        false
    }
}
