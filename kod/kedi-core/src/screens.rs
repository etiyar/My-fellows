//! The screens the pets walk on: monitors placed side by side make one long floor.

/// Work area of one monitor (taskbar excluded), in desktop pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Screen {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strip {
    screens: Vec<Screen>,
    home: Screen,
}

impl Strip {
    /// `home` is the primary screen. With `spread` off it is the only one used.
    /// A monitor that shares horizontal range with one already taken (above or below it)
    /// is left out, because a single floor cannot reach it.
    pub fn new(home: Screen, all: &[Screen], spread: bool) -> Strip {
        let mut screens = vec![home];
        if spread {
            let mut others: Vec<Screen> = all.iter().copied().filter(|s| *s != home && s.width() > 0).collect();
            // Nearest to the primary screen first.
            others.sort_by_key(|s| ((s.left - home.left).abs(), s.left));
            for s in others {
                if screens.iter().all(|t| s.right <= t.left || s.left >= t.right) {
                    screens.push(s);
                }
            }
        }
        screens.sort_by_key(|s| s.left);
        Strip { screens, home }
    }

    pub fn screens(&self) -> &[Screen] {
        &self.screens
    }

    pub fn left(&self) -> i32 {
        self.screens[0].left
    }

    pub fn width(&self) -> i32 {
        self.screens[self.screens.len() - 1].right - self.left()
    }

    /// Floor line (bottom of the work area) under desktop column `x`.
    /// Gaps and places outside take the nearest screen.
    pub fn floor_at(&self, x: i32) -> i32 {
        self.screens
            .iter()
            .min_by_key(|s| (s.left - x).max(x - (s.right - 1)).max(0))
            .map_or(self.home.bottom, |s| s.bottom)
    }

    /// Floor line of the primary screen.
    pub fn home_floor(&self) -> i32 {
        self.home.bottom
    }

    /// The primary screen's part of the walk, in game pixels. Objects live here.
    pub fn home_game(&self, scale: u32) -> (f32, f32) {
        let s = scale.max(1) as f32;
        ((self.home.left - self.left()) as f32 / s, (self.home.right - self.left()) as f32 / s)
    }

    /// How far (game pixels) a position must move to stay at the same desktop place.
    pub fn shift_from(&self, old: &Strip, scale: u32) -> f32 {
        (old.left() - self.left()) as f32 / scale.max(1) as f32
    }

    /// Columns of screen `i` cut out of a BGRA picture that covers the whole strip.
    pub fn slice(&self, buf: &[u8], i: usize) -> Vec<u8> {
        let s = self.screens[i];
        let (full, from, len) = (self.width() as usize * 4, (s.left - self.left()) as usize * 4, s.width() as usize * 4);
        buf.chunks_exact(full).flat_map(|row| row[from..from + len].iter().copied()).collect()
    }
}
