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
    burst: bool,
    /// The tail smokes until then.
    pub smoke_until: u64,
}

fn root_is(clip: &str, root: &str) -> bool {
    clip.split('_').next() == Some(root)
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
    pub(super) fn emit(&mut self, kind: Kind, ahead: f32, up: f32, drift: (f32, f32)) {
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
            Kind::Note => (6.0, 13.0),
            _ => (0.0, 0.0),
        };
        let up = top + if kind == Kind::Dizzy { 3.0 } else { 9.0 };
        self.emit(kind, ahead, up, drift);
    }

    /// What it dreams of: what its pack can do says what it likes.
    fn dream(&self) -> Kind {
        let likes = |role: &str| self.pack.clips.values().any(|c| c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some(role)));
        let list: &[u8] = if self.can_fire() {
            &[3, 3, 0]
        } else if likes("fetch") {
            &[2, 2, 1]
        } else {
            &[0, 1, 4]
        };
        Kind::Dream(list[(self.dice() * 4096.0) as usize % list.len()])
    }

    /// 0..1, for signs only. Its own dice: the ones of the effects also decide about parachutes.
    fn dice(&self) -> f32 {
        let n = (self.now_ms ^ (self.x.to_bits() as u64) << 20).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        ((n ^ n >> 31).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 40) as f32 / (1u64 << 24) as f32
    }

    pub(super) fn lucky(&self, chance: f32) -> bool {
        self.dice() < chance
    }

    /// Angry: who can breathe fire lets off steam.
    fn steam(&mut self) {
        let Some((_, front, top)) = self.outline() else { return };
        for v in [10.0, 22.0, 34.0] {
            self.emit(Kind::Smoke, front - 2.0, top * 0.72, (v, 8.0));
        }
    }

    /// Dust at the feet: `n` puffs that fly apart.
    pub(super) fn dust(&mut self, n: u32, ahead: f32) {
        if self.inside.is_some() && self.perch.is_none() {
            return; // there is no floor under its feet
        }
        for i in 0..n {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let v = side * (14.0 + self.fx_rng.next_f32() * 22.0);
            let rise = 6.0 + self.fx_rng.next_f32() * 8.0;
            self.emit(Kind::Dust, ahead + side * (4.0 + 5.0 * (i / 2) as f32), 2.5, (v, rise));
        }
    }

    /// A small flame out of the mouth. What it reaches on the ground burns for a moment.
    fn sneeze_flame(&mut self) {
        let Some((_, front, top)) = self.outline() else { return };
        for i in 0..7 {
            let v = 70.0 + 22.0 * i as f32;
            let fall = -18.0 - 10.0 * self.fx_rng.next_f32();
            self.emit(Kind::Flame, front - 3.0, top * 0.42, (v, fall));
        }
        for _ in 0..2 {
            let rise = 14.0 + 8.0 * self.fx_rng.next_f32();
            self.emit(Kind::Smoke, front + 4.0, top * 0.5, (12.0, rise));
        }
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let x = self.x + d * (front + 34.0) * self.size_ratio.max(0.1);
        self.yangin.kucuk(x, self.now_ms, d > 0.0);
    }

    /// Embers and ash rise from what burns.
    fn embers(&mut self) {
        let hot: Vec<f32> = self.yangin.yamalar.iter().filter(|y| self.now_ms < y.dogum + y.omur + 1500).map(|y| y.x).collect();
        if hot.is_empty() || !self.fx_move {
            return;
        }
        let x = hot[(self.fx_rng.next_f32() * hot.len() as f32) as usize % hot.len()] + 20.0 * (self.fx_rng.next_f32() - 0.5);
        let kind = if self.fx_rng.next_f32() < 0.6 { Kind::Ember } else { Kind::Ash };
        let (v, rise) = (10.0 * (self.fx_rng.next_f32() - 0.5), 22.0 + 16.0 * self.fx_rng.next_f32());
        self.fx.add(kind, x, 14.0, (v, rise), self.now_ms, &mut self.fx_rng);
    }

    /// The tail got singed.
    pub(super) fn singe(&mut self) {
        self.seen.smoke_until = self.now_ms + 7000;
        self.sign(Kind::Exclaim);
    }

    /// Once per tick, after the movement.
    pub(super) fn update_effects(&mut self) {
        self.fx.tidy(self.now_ms);
        // The flame on the floor is no decoration: others run from it. It does not depend on the switches.
        let burst = self.active && self.scene_of(&self.clip).and_then(|s| s.burst) == Some(self.frame_index());
        if burst && !self.seen.burst {
            self.sneeze_flame();
        }
        self.seen.burst = burst;
        self.update_breath();
        if !self.fx_move && !self.fx_mood || self.is_hidden() || self.not_here_yet() || !self.active {
            return;
        }
        let root = self.clip.split('_').next().unwrap_or("").to_string();
        let (began, frame) = (self.seen.clip != self.clip, self.frame_index());
        let stepped = began || self.seen.frame != frame;
        let due = self.now_ms >= self.seen.next_ms;
        let mut wait = 0;
        let dice = self.dice();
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
            // Stroked in its sleep or on its feet.
            _ if due && self.stroked_ms > 0 => {
                self.sign(Kind::Heart);
                wait = 900;
            }
            (State::Pet { .. }, _) if due => {
                self.sign(Kind::Heart);
                wait = 900;
            }
            (State::Dash { .. }, _) if stepped => {
                if began {
                    self.sign(Kind::Alarm);
                } else if due {
                    self.sign(Kind::Sweat);
                    wait = 450;
                }
                if frame % 2 == 0 {
                    self.dust(2, -34.0);
                }
                if let Some((back, _, top)) = self.outline() {
                    for _ in 0..2 {
                        let up = top * (0.15 + 0.7 * self.fx_rng.next_f32());
                        self.emit(Kind::Speed, back - 14.0, up, (-60.0, 0.0));
                    }
                }
            }
            (State::Slide { .. }, _) if due => {
                self.dust(1, 26.0);
                for _ in 0..2 {
                    let (v, rise) = (20.0 + 60.0 * self.fx_rng.next_f32(), 20.0 + 50.0 * self.fx_rng.next_f32());
                    self.emit(Kind::Spark, 34.0, 2.0, (v, rise));
                }
                wait = 60;
            }
            _ if stepped && self.scene_of(&self.clip).is_some_and(|s| s.clash.get(frame as usize).is_some_and(|c| c.is_some())) => {
                let [x, up] = self.scene_of(&self.clip).and_then(|s| s.clash[frame as usize]).unwrap_or_default();
                for _ in 0..9 {
                    let (v, rise) = (150.0 * (self.fx_rng.next_f32() - 0.5), 20.0 + 90.0 * self.fx_rng.next_f32());
                    self.emit(Kind::Spark, x, up, (v, rise));
                }
            }
            _ if began && self.scene_of(&self.clip).is_some_and(|s| s.role.as_deref() == Some("tease")) => {
                self.sign(Kind::Exclaim);
                for i in 0..5 {
                    let v = -30.0 + 15.0 * i as f32;
                    let rise = 18.0 + 14.0 * self.fx_rng.next_f32();
                    self.emit(Kind::Tuft, v * 0.6, 62.0, (v, rise));
                }
            }
            // The old movements get something too.
            (_, "eat" | "drink") if stepped && frame % 2 == 1 => {
                if let Some((_, front, _)) = self.outline() {
                    let kind = if root == "eat" { Kind::Crumb } else { Kind::Drop };
                    for _ in 0..2 {
                        let (v, rise) = (34.0 * (self.fx_rng.next_f32() - 0.5), 24.0 + 26.0 * self.fx_rng.next_f32());
                        self.emit(kind, front - 5.0, 12.0, (v, rise));
                    }
                }
            }
            (_, "scratch") if stepped => {
                if let Some((_, front, top)) = self.outline() {
                    let (v, rise) = (-30.0 * self.fx_rng.next_f32(), 20.0 * self.fx_rng.next_f32());
                    self.emit(Kind::Chip, front - 1.0, top * 0.82, (v, rise));
                }
            }
            (_, "lick") if stepped && frame + 1 == self.current_clip().map_or(1, |c| c.frame_count) => {
                if let Some((back, front, top)) = self.outline() {
                    self.emit(Kind::Shine, back + (front - back) * 0.62, top * 0.5, (0.0, 0.0));
                }
            }
            (_, "takeoff") if began => self.dust(4, 0.0),
            (_, "land" | "pounce") if stepped && frame + 2 == self.current_clip().map_or(2, |c| c.frame_count) => self.dust(3, 6.0),
            (_, "flap") if stepped && frame % 3 == 1 => self.dust(2, 0.0),
            (_, "roll" | "bellyroll" | "rough") if stepped && self.fx_rng.next_f32() < 0.4 => self.dust(1, 0.0),
            (_, "pair") if stepped && !began && self.clip.starts_with("pair_play") && self.fx_rng.next_f32() < 0.2 => {
                let v = 40.0 * (self.fx_rng.next_f32() - 0.5);
                self.emit(Kind::Tuft, 20.0, 40.0, (v, 20.0));
            }
            (_, "breath") if stepped && frame >= 2 => self.emit(Kind::Ember, 60.0, 30.0, (20.0, 16.0)),
            // A yawning fire breather blows smoke rings.
            (_, "yawn") if due && self.can_fire() && frame * 2 >= self.current_clip().map_or(1, |c| c.frame_count) => {
                if let Some((_, front, top)) = self.outline() {
                    self.emit(Kind::Ring, front + 3.0, top * 0.8, (14.0, 13.0));
                }
                wait = 330;
            }
            (_, "stalk") if began => {
                let kind = if self.lucky(0.5) { Kind::Idea } else { Kind::Exclaim };
                self.sign(kind);
            }
            (_, "shock") if began => self.sign(Kind::Alarm),
            (_, "cheer" | "flag") if began => self.sign(Kind::Proud),
            // Busy and content: it hums.
            (_, "knead" | "loaf" | "warmbed" | "beddown" | "stretch" | "tail" | "box") if due => {
                if dice < 0.35 {
                    self.sign(Kind::Note);
                }
                wait = 2600;
            }
            (_, "yawn") if began && !self.can_fire() && dice < 0.5 => self.sign(Kind::Dots),
            (State::Held, _) if due => {
                if self.fx_rng.next_f32() < 0.5 {
                    self.sign(Kind::Sweat);
                }
                wait = 1600;
            }
            (_, "gaze") if began && self.fx_rng.next_f32() < 0.6 => self.sign(Kind::Question),
            _ if (matches!(self.state, State::Sleeping { .. }) && self.asleep && root == "sleep" || self.sleeps_in_scene()) && due => {
                let kind = if dice < 0.4 { self.dream() } else { Kind::Sleep };
                self.sign(kind);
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
        if self.yangin.yaniyor() && self.fx_rng.next_f32() < 0.12 {
            self.embers();
        }
        let annoyed = self.annoyed_ms > 0;
        if annoyed && !self.seen.annoyed {
            let kind = if self.lucky(0.4) { Kind::Grumble } else { Kind::Anger };
            self.sign(kind);
            if self.can_fire() {
                self.steam();
            }
        }
        if wait > 0 {
            self.seen.next_ms = self.now_ms + wait;
        }
        self.seen.annoyed = annoyed;
        self.seen.frame = frame;
        // It has just done something well: it ate up, or it caught the butterfly or the disc.
        let was = self.seen.clip.split('_').next().unwrap_or("");
        if began && (matches!(was, "catch" | "snatch") || was == "eat" && root != "eat") && self.lucky(0.6) {
            self.sign(Kind::Proud);
        }
        if began {
            self.seen.clip = self.clip.clone();
        }
    }

    pub(super) fn sleeps_in_scene(&self) -> bool {
        self.scene_of(&self.clip).is_some_and(|s| s.from.0 == "sleep") || self.is_guest() && root_is(&self.clip, "sleep")
    }
}
