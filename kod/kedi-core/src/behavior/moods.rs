//! When an effect appears. Works from what the pet does (state, clip), never from who it is.
use super::*;
use crate::fx::Kind;

/// What the last tick looked like, to notice that something begins.
#[derive(Clone, Debug, Default)]
pub(super) struct Seen {
    clip: String,
    frame: u32,
    annoyed: bool,
    next_ms: u64,
    /// The tail smokes until then.
    pub smoke_until: u64,
}

impl Cat {
    /// Movement effects and mood signs on or off (settings).
    pub fn set_effects(&mut self, movement: bool, moods: bool) {
        (self.fx_move, self.fx_mood) = (movement, moods);
        self.fx.list.retain(|p| if p.kind.is_mood() { moods } else { movement });
    }

    pub fn fx(&self) -> &crate::fx::Fx {
        &self.fx
    }

    /// (first, last) column from the middle of the frame, in the direction the pet looks, and the top row over the feet.
    pub(super) fn outline(&self) -> Option<(f32, f32, f32)> {
        let c = self.current_clip()?;
        let f = self.frame_index().min(c.frame_count - 1);
        let mid = c.frame_w as f32 / 2.0;
        let cols = |x: &u32| (0..c.frame_h).any(|y| c.pixel(f, *x, y)[3] > 30);
        let (a, b) = ((0..c.frame_w).find(cols)? as f32 - mid, (0..c.frame_w).rev().find(cols)? as f32 - mid);
        let top = c.ground_y as f32 - c.top_row(f) as f32;
        Some(if self.facing == Facing::Left { (-b, -a, top) } else { (a, b, top) })
    }

    /// `ahead`: px of the pet in front of its middle.
    fn emit(&mut self, kind: Kind, ahead: f32, up: f32, drift: (f32, f32)) {
        if !(if kind.is_mood() { self.fx_mood } else { self.fx_move }) {
            return;
        }
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let k = self.size_ratio.max(0.1);
        let (x, up) = (self.x + d * ahead * k, up + self.alt + self.lift / k);
        self.fx.add(kind, x, up, (drift.0 * d, drift.1), self.now_ms, &mut self.fx_rng);
    }

    /// A sign over the head. One of a kind at a time.
    pub(super) fn sign(&mut self, kind: Kind) {
        if self.fx.has(kind) || !self.fx_mood {
            return;
        }
        let Some((_, front, top)) = self.outline() else { return };
        let ahead = if self.pose == Pose::Front && self.clip.starts_with("sit") { 8.0 } else { front * 0.55 };
        let drift = match kind {
            Kind::Heart => (3.0, 16.0),
            Kind::Sweat => (-10.0, 4.0),
            Kind::Sleep => (7.0, 11.0),
            _ => (0.0, 0.0),
        };
        let up = top + if kind == Kind::Dizzy { 3.0 } else { 9.0 };
        self.emit(kind, ahead, up, drift);
    }

    /// Dust at the feet: `n` puffs that fly apart.
    pub(super) fn dust(&mut self, n: u32, ahead: f32) {
        for i in 0..n {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let v = side * (14.0 + self.fx_rng.next_f32() * 22.0);
            let rise = 6.0 + self.fx_rng.next_f32() * 8.0;
            self.emit(Kind::Dust, ahead + side * (4.0 + 5.0 * (i / 2) as f32), 2.5, (v, rise));
        }
    }

    /// The tail got singed.
    pub(super) fn singe(&mut self) {
        self.seen.smoke_until = self.now_ms + 7000;
        self.sign(Kind::Exclaim);
    }

    /// Once per tick, after the movement.
    pub(super) fn update_effects(&mut self) {
        self.fx.tidy(self.now_ms);
        if !self.fx_move && !self.fx_mood || self.is_hidden() || self.not_here_yet() || !self.active {
            return;
        }
        let root = self.clip.split('_').next().unwrap_or("").to_string();
        let (began, frame) = (self.seen.clip != self.clip, self.frame_index());
        let stepped = began || self.seen.frame != frame;
        let due = self.now_ms >= self.seen.next_ms;
        let mut wait = 0;
        match (&self.state, root.as_str()) {
            (State::Landing { left_ms, total_ms, derin }, _) if left_ms == total_ms || began => {
                let deep = *derin;
                self.dust(if deep { 6 } else { 2 }, 0.0);
                if deep {
                    self.sign(Kind::Dizzy);
                }
            }
            (State::Skid { .. }, _) if due => {
                self.dust(1, 12.0);
                wait = 90;
            }
            (_, "run") if stepped => {
                // Two pushes per cycle, and thin lines behind the body.
                if frame % 3 == 0 {
                    self.dust(1, -26.0);
                }
                if let Some((back, _, top)) = self.outline() {
                    let up = top * (0.25 + 0.5 * self.fx_rng.next_f32());
                    self.emit(Kind::Speed, back - 12.0, up, (-30.0, 0.0));
                }
            }
            (State::Pet { .. }, _) if due => {
                self.sign(Kind::Heart);
                wait = 900;
            }
            (_, "stalk") if began => self.sign(Kind::Exclaim),
            (State::Held, _) if due => {
                if self.fx_rng.next_f32() < 0.5 {
                    self.sign(Kind::Sweat);
                }
                wait = 1600;
            }
            (_, "gaze") if began && self.fx_rng.next_f32() < 0.6 => self.sign(Kind::Question),
            _ if (matches!(self.state, State::Sleeping { .. }) && self.asleep && root == "sleep" || self.sleeps_in_scene()) && due => {
                self.sign(Kind::Sleep);
                wait = 16_000; // every sign wakes the renderer: a sleeping pet must stay cheap
            }
            (_, "pair") if began => self.sign(Kind::Heart),
            _ => {}
        }
        if self.now_ms < self.seen.smoke_until && due && wait == 0 {
            if let Some((back, _, top)) = self.outline() {
                self.emit(Kind::Smoke, back + 5.0, top * 0.6, (-4.0, 18.0));
            }
            wait = 260;
        }
        let annoyed = self.annoyed_ms > 0;
        if annoyed && !self.seen.annoyed {
            self.sign(Kind::Anger);
        }
        if wait > 0 {
            self.seen.next_ms = self.now_ms + wait;
        }
        self.seen.annoyed = annoyed;
        self.seen.frame = frame;
        if began {
            self.seen.clip = self.clip.clone();
        }
    }

    fn sleeps_in_scene(&self) -> bool {
        self.scene_of(&self.clip).is_some_and(|s| s.from.0 == "sleep")
    }
}
