/// Çalışma alanı sıfır ya da ters boyutluysa 1920x1080 varsayılanına düşer.
/// Girdi: (sol, üst, sağ, alt). Çıktı aynı sırada.
pub fn normalize_work_area(l: i32, t: i32, r: i32, b: i32) -> (i32, i32, i32, i32) {
    if r - l < 64 || b - t < 64 {
        (0, 0, 1920, 1080)
    } else {
        (l, t, r, b)
    }
}

/// A rectangle on the virtual desktop, in screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct Monitor {
    pub bounds: Rect,
    /// `bounds` without the taskbar.
    pub work: Rect,
    pub primary: bool,
}

/// The screens characters can roam: the primary one and those standing side by side with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strip {
    /// Work areas, left to right. Never empty.
    pub screens: Vec<Rect>,
    pub primary: usize,
}

impl Strip {
    pub fn left(&self) -> i32 {
        self.screens[0].l
    }

    pub fn right(&self) -> i32 {
        self.screens[self.screens.len() - 1].r
    }

    pub fn main(&self) -> Rect {
        self.screens[self.primary]
    }

    /// Height of the lowest screen: nothing may fly higher than that.
    pub fn shortest(&self) -> i32 {
        self.screens.iter().map(|s| s.b - s.t).min().unwrap_or(0)
    }

    /// The screen that holds the screen column `x`, or the nearest one.
    pub fn at(&self, x: i32) -> usize {
        self.screens.iter().position(|s| x < s.r).unwrap_or(self.screens.len() - 1)
    }
}

/// Builds the strip. Screens stacked above or below the primary are left out, because nothing walks there.
/// With `all` off, only the primary screen is used.
pub fn strip(monitors: &[Monitor], all: bool) -> Strip {
    let Some(main) = monitors.iter().find(|m| m.primary).or_else(|| monitors.first()) else {
        let (l, t, r, b) = normalize_work_area(0, 0, 0, 0);
        return Strip { screens: vec![Rect { l, t, r, b }], primary: 0 };
    };
    let overlap = |a: &Rect, b: &Rect| a.b.min(b.b) - a.t.max(b.t);
    // The neighbour of `of` on one side: the one that shares the longest edge with it.
    let next = |of: &Monitor, to_right: bool| {
        monitors
            .iter()
            // A monitor without a width would be its own neighbour, without end.
            .filter(|m| m.bounds.r > m.bounds.l)
            .filter(|m| if to_right { m.bounds.l == of.bounds.r } else { m.bounds.r == of.bounds.l })
            .filter(|m| overlap(&m.bounds, &of.bounds) > 0)
            .max_by_key(|m| overlap(&m.bounds, &of.bounds))
    };
    let mut left = Vec::new();
    let mut right = Vec::new();
    if all {
        let mut cur = main;
        while let Some(m) = next(cur, false) {
            left.push(m.work);
            cur = m;
        }
        cur = main;
        while let Some(m) = next(cur, true) {
            right.push(m.work);
            cur = m;
        }
    }
    left.reverse();
    let primary = left.len();
    let mut screens = left;
    let w = main.work;
    let (l, t, r, b) = normalize_work_area(w.l, w.t, w.r, w.b);
    screens.push(Rect { l, t, r, b });
    screens.extend(right);
    Strip { screens, primary }
}

/// Cuts the columns `x .. x + w` out of a BGRA picture that is `full_w` wide: one screen's part of the strip.
/// Columns outside the picture stay transparent.
pub fn columns(buf: &[u8], full_w: i32, x: i32, w: i32) -> Vec<u8> {
    let (full, w) = (full_w.max(1) as usize, w.max(0) as usize);
    let rows = buf.len() / (full * 4);
    let mut out = vec![0u8; w * rows * 4];
    let from = x.clamp(0, full_w.max(1)) as usize;
    let n = w.min(full - from);
    for y in 0..rows {
        out[y * w * 4..][..n * 4].copy_from_slice(&buf[(y * full + from) * 4..][..n * 4]);
    }
    out
}

/// A window on the desktop, front to back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Win {
    pub id: u64,
    pub rect: Rect,
}

/// The parts of the top edges that nothing in front covers: (index of the window, left, right, index of the screen).
/// `wins` is ordered front to back. Edges narrower than `min_w` are left out.
pub fn visible_tops(wins: &[Win], screens: &[Rect], min_w: i32) -> Vec<(usize, i32, i32, usize)> {
    let mut out = Vec::new();
    for (i, w) in wins.iter().enumerate() {
        let r = w.rect;
        let wide = |s: &Rect| r.r.min(s.r) - r.l.max(s.l);
        let Some((k, s)) = screens.iter().enumerate().filter(|(_, s)| r.t >= s.t && r.t < s.b).max_by_key(|(_, s)| wide(s)) else { continue };
        let mut parts = vec![(r.l.max(s.l), r.r.min(s.r))];
        for front in wins[..i].iter().map(|w| w.rect).filter(|f| f.t <= r.t && f.b > r.t) {
            parts = parts.into_iter().flat_map(|(a, b)| [(a, b.min(front.l)), (a.max(front.r), b)]).filter(|(a, b)| b > a).collect();
        }
        out.extend(parts.into_iter().filter(|(a, b)| b - a >= min_w).map(|(a, b)| (i, a, b, k)));
    }
    out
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
