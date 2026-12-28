//! How a winged pet comes down when the hand lets it go. From low up two beats of its wings are enough, from the middle it
//! glides down to one side, from high up (or thrown) it keeps its speed, flies a wide curve and may turn once.
//! Everything here is a force on the falling body (`Tutus::havada`), so place and speed never jump. The last bit is always
//! the same: it brakes, stretches its feet and touches down (`wing_clip`).
use super::*;
use crate::tasima::{KANAT_ACMA_MS, KANAT_DOLMA_MS};

/// Feet lower than this (sprite px) and it only beats its wings, lower than that and it glides.
const LOW: f32 = 150.0;
const MIDDLE: f32 = 300.0;
/// Faster than this out of the hand (px/s, sideways and up) it is a throw.
const THROWN: (f32, f32) = (260.0, 200.0);
/// How fast the wings beat from low up, when they catch it there (ms: from, within), and where the two beats end (sprite px).
const BEAT_PACE: f32 = 1.5;
const CATCH: (i64, f32) = (30, 130.0);
const BEATS_TO: f32 = 30.0;
/// The strongest push sideways (px/s²), and the speed at which it touches down.
const PUSH: f32 = 520.0;
const TOUCH_SPEED: f32 = 50.0;
/// From this height of the feet on it slows down for the landing (sprite px).
const SLOW_FROM: f32 = 95.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Beats,
    Glide,
    Curve,
}

#[derive(Clone, Debug)]
pub(super) struct Soar {
    way: Way,
    dir: f32,
    speed: f32,
    /// How fast it sinks on the whole (px/s).
    sink: f32,
    /// Where in its wave up and down it begins, and how long one takes (s).
    wave: (f32, f32),
    /// Turns when its feet are lower than this.
    turn: Option<f32>,
    /// So long the two beats take (ms since it was let go).
    beats_ms: i64,
    /// No other turn before this moment (ms since it was let go).
    next_turn: i64,
}

impl Cat {
    /// Height of the screen over the floor (game px): nothing with wings flies out at the top.
    pub fn set_ceiling(&mut self, h: f32) {
        self.ceiling = h;
    }

    fn plan_soar(&mut self, feet: f32, x: f32, (vx, vh): (f32, f32), lo: f32, hi: f32) -> Soar {
        let r = self.size_ratio.max(0.1);
        let beats_ms = CATCH.0 + self.pack.get(&self.clip_for("fly", side(self.facing))).map_or(0, |c| (2.0 * c.total_ms() as f32 / BEAT_PACE) as i64);
        let ahead = self.facing;
        let mut dice = |a: f32, b: f32| a + self.fx_rng.next_f32() * (b - a);
        let thrown = vx.abs() > THROWN.0 || vh > THROWN.1;
        let way = if thrown && feet > LOW * r || feet > MIDDLE * r { Way::Curve } else if feet > LOW * r || thrown { Way::Glide } else { Way::Beats };
        // Where it was thrown, else where there is more room, by chance. Two beats are not worth a turn.
        let to_the_right = if vx.abs() > 60.0 { vx > 0.0 } else if way == Way::Beats { ahead == Facing::Right } else { dice(0.0, 1.0) < (hi - x) / (hi - lo).max(1.0) };
        let most = (hi - lo).max(1.0) * 0.45;
        let (speed, sink) = match way {
            Way::Beats => (dice(15.0, 45.0) * r, 150.0),
            Way::Glide => {
                let v = (dice(150.0, 215.0) * r).max(vx.abs().min(300.0)).min(most);
                (v, v * dice(0.42, 0.62))
            }
            Way::Curve => ((dice(190.0, 260.0) * r).max(vx.abs().min(430.0)).min(most), (feet / dice(2.8, 4.0)).clamp(90.0 * r, 270.0)),
        };
        let turn = (way == Way::Curve && dice(0.0, 1.0) < 0.7).then(|| feet * dice(0.4, 0.7));
        Soar { beats_ms, way, dir: if to_the_right { 1.0 } else { -1.0 }, speed, sink, wave: (dice(0.0, 1.0), dice(1.5, 2.3)), turn, next_turn: 0 }
    }

    /// The forces of the wings now: (sideways, up). `push`: of the beat (`wing_push`).
    pub(super) fn soar(&mut self, ms: i64, dt_ms: u32, push: f32, lo: f32, hi: f32) -> (f32, f32) {
        let Some((x, h, vx, vh, feet)) = self.tasima.as_ref().map(|t| (t.x, t.h, t.vx, t.vh, (t.ayak() - self.under).max(0.0))) else { return (0.0, 0.0) };
        let r = self.size_ratio.max(0.1);
        let mut s = match self.soar.take() {
            Some(s) => s,
            None => self.plan_soar(feet, x, (vx, vh), lo, hi),
        };
        let open = ((ms - KANAT_ACMA_MS) as f32 / KANAT_DOLMA_MS).clamp(0.0, 1.0);
        let dt = dt_ms.max(1) as f32 / 1000.0;
        // Time to turn, or the edge of the screen comes near.
        let ahead = if s.dir > 0.0 { hi - x } else { x - lo };
        let edge = ahead < s.speed * s.speed / PUSH + 40.0 * r && feet > BRAKE_FROM * r;
        if s.way != Way::Beats && ms >= s.next_turn && (edge || s.turn.is_some_and(|at| feet < at && feet > SLOW_FROM * r)) {
            s.dir = -s.dir;
            (s.turn, s.next_turn) = (None, ms + 1200);
        }
        let near = ((feet / r - BRAKE_FROM) / (SLOW_FROM - BRAKE_FROM)).clamp(0.0, 1.0);
        let last = (TOUCH_SPEED * r).min(s.speed);
        let want = s.dir * (last + (s.speed - last) * near);
        let mut ax = open * (3.0 * (want - vx)).clamp(-PUSH, PUSH);
        // It never flies against the edge: the force that stops it in time.
        let room = if vx > 0.0 { hi - x } else { x - lo };
        let stop = vx * vx / (2.0 * (room - 3.0).max(1.0));
        if stop > PUSH * 0.7 {
            ax = -vx.signum() * (stop * 1.1).min(vx.abs() / dt);
        }
        // Down in long waves; where it turns it hangs on its wings for a moment.
        let wave = match s.way {
            Way::Beats => 1.0,
            Way::Glide => 1.0 + 0.2 * ((ms as f32 / 1000.0 / s.wave.1 + s.wave.0) * std::f32::consts::TAU).cos(),
            Way::Curve => 1.0 + 0.6 * ((ms as f32 / 1000.0 / s.wave.1 + s.wave.0) * std::f32::consts::TAU).cos(),
        };
        let slow = if s.way == Way::Curve { 0.5 + 0.5 * (vx.abs() / s.speed.max(1.0)).min(1.0) } else { 1.0 };
        let mut down = (s.sink * wave * slow).min(1.6 * feet + 14.0 * r.max(1.0));
        let mut since = ms;
        if s.way == Way::Beats {
            // Caught early, and down just when the second beat is over.
            since = KANAT_ACMA_MS + ((ms - CATCH.0) as f32 * KANAT_DOLMA_MS / CATCH.1).max(0.0) as i64;
            if ms < s.beats_ms {
                down = (feet - BEATS_TO * r) / ((s.beats_ms - ms) as f32 / 1000.0).max(0.12);
            }
        }
        let mut ah = tasima::hover(since, -down, vh, push);
        let top = self.ceiling - h - self.carry_top * r - 8.0;
        if vh > 0.0 && vh * vh / (2.0 * top.max(1.0)) > YERCEKIMI * 0.9 {
            // The weight pulls too.
            ah = YERCEKIMI - (vh * vh / (2.0 * top.max(1.0)) * 1.1).min(vh / dt);
        }
        self.soar = Some(s);
        (ax, ah)
    }

    /// The two beats are not over.
    pub(super) fn beats_on(&self, ms: i64) -> bool {
        self.soar.as_ref().is_some_and(|s| s.way == Way::Beats && ms < s.beats_ms)
    }

    /// From when on it uses its wings (ms since it was let go).
    pub(super) fn opens_at(&self) -> i64 {
        if self.soar.as_ref().is_some_and(|s| s.way == Way::Beats) { CATCH.0 } else { KANAT_ACMA_MS }
    }

    /// How fast the wings beat on the way down.
    pub(super) fn beat_pace(&self, vh: f32) -> f32 {
        match &self.soar {
            Some(s) if s.way == Way::Beats => BEAT_PACE,
            // Seldom while it glides, more often while it falls or brakes.
            _ => (0.75 + vh.abs() / 220.0).min(1.7),
        }
    }
}
