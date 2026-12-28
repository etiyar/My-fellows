//! A leap from one height to another: onto a back, into a basket, and down again. A cat crouches and springs with the
//! drawing of its pounce, a pet with wings beats them on the way.
use super::*;

/// So far over the higher end the leap goes.
const OVER: f32 = 16.0;
/// It is off the ground in the first picture.
const SPRING_MS: f32 = 40.0;
/// So far over the rim of a box.
const CLEAR: f32 = 26.0;
/// A pet with wings takes its time.
const WINGS: f32 = 1.7;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Leap {
    t: f32,
    total: f32,
    from: (f32, f32),
    to: (f32, f32),
    top: f32,
    /// Over the rim of this thing (`Step::Over`), into it or out of it.
    rim: Option<(String, bool)>,
}

impl Leap {
    pub(super) fn shift_x(&mut self, d: f32) {
        (self.from.0, self.to.0) = (self.from.0 + d, self.to.0 + d);
    }

    /// Over the highest point.
    fn falls(&self) -> bool {
        let (a, b) = ((self.top - self.from.1).max(0.1).sqrt(), (self.top - self.to.1).max(0.1).sqrt());
        self.t / self.total * (a + b) >= a
    }

    /// How far it is, 0 to 1, and the place.
    fn at(&self) -> (f32, f32, f32) {
        let p = (self.t / self.total).clamp(0.0, 1.0);
        // Up and down like a thrown ball: the time of the top follows from both heights.
        let (a, b) = ((self.top - self.from.1).max(0.1).sqrt(), (self.top - self.to.1).max(0.1).sqrt());
        let q = p * (a + b) - a;
        (p, self.from.0 + (self.to.0 - self.from.0) * p, self.top - q * q)
    }
}

/// What somebody sits on may be gone: the balloon left, the box was put away, the one that carried it was switched off.
pub(super) fn nobody_hangs(cats: &mut [Cat]) {
    for i in 0..cats.len() {
        let c = &cats[i];
        let Some(on) = c.perch.as_deref().filter(|_| matches!(c.state, State::Sit { .. } | State::Walk { .. } | State::SideIdle { .. } | State::Sleeping { .. } | State::Aboard)) else { continue };
        let holds = match on {
            "balloon" => cats.iter().any(|o| o.voyage.as_ref().is_some_and(|v| v.carries(&c.name))),
            "carton" => cats.iter().any(|o| o.parcels.is_some()),
            other => cats.iter().any(|o| o.active && o.name == other && (o.x - c.x).abs() < 90.0 * o.size_ratio.max(0.3)),
        };
        if !holds {
            cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
            cats[i].leave_perch();
        }
    }
}

impl Cat {
    /// The drawing for the time in the air: (clip, first and last picture in the air).
    fn leap_clip(&self, s: &str) -> Option<(String, u32, u32)> {
        let own = |n: &str| Some(format!("{n}_{s}")).filter(|c| self.pack.has(c));
        own("pounce").map(|c| (c, 3, 5)).or(own("fly").map(|c| (c, 0, 0))).or(own("snatch").map(|c| (c, 1, 1))).or(own("run").map(|c| (c, 2, 2)))
    }

    /// The steps of a leap: it gathers itself, springs, and lands. It stands on its feet before and after it.
    pub(super) fn leap_steps(&self, way: Facing, x: f32, lift: f32, perch: Option<String>) -> Vec<Step> {
        let s = side(way);
        let mut out = Vec::new();
        let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
        let all = |n: &[&str]| n.iter().all(|c| self.pack.has(&format!("{c}_{s}")));
        if !all(&["pounce"]) && all(&["fly", "takeoff", "land", "stand"]) {
            // It takes off sitting, and it lands so.
            return vec![play("stand", true), play("takeoff", false), Step::Leap { x, lift, perch }, play("land", false), play("stand", false)];
        }
        let crouch = format!("pounce_{s}");
        if self.pack.has(&crouch) {
            out.push(Step::Part { clip: crouch, frames: 3, reverse: false });
        }
        out.push(Step::Leap { x, lift, perch });
        out
    }

    pub(super) fn start_leap(&mut self, x: f32, lift: f32, perch: Option<String>) {
        let k = self.size_ratio.max(0.1);
        let mut top = self.lift.max(lift) + OVER * k.max(0.4);
        let balloon = [&perch, &self.perch].into_iter().flatten().any(|p| p == "balloon");
        if balloon {
            top = top.max((crate::balloon::RIM + 8.0) * k); // over the rim, not through it
        }
        let up = |h: f32| (2.0 * (top - h) / YERCEKIMI).sqrt();
        let mut total = (up(self.lift) + up(lift)) * 1000.0;
        // Nobody shoots sideways like an arrow.
        total = total.max((x - self.x).abs() / (0.42 * k.min(1.0)));
        if let Some((clip, first, _)) = self.leap_clip(side(self.facing)) {
            if clip.starts_with("fly") {
                total *= WINGS;
            }
            self.set_clip(&clip);
            self.player.seek(first);
        }
        // Before the highest point it is in front of the basket, after it behind the rim (and the other way round).
        let rim = balloon.then(|| ("balloon".to_string(), lift > 0.0));
        self.perch = perch.or(self.perch.take());
        let l = Leap { t: SPRING_MS, total, from: (self.x, self.lift), to: (x, lift), top, rim };
        self.spring(l);
    }

    fn spring(&mut self, l: Leap) {
        (_, self.x, self.lift) = l.at();
        self.state = State::Leap(l);
    }

    /// Has drawings for a leap to this side.
    pub(super) fn can_leap(&self, f: Facing) -> bool {
        let s = side(f);
        self.leap_clip(s).is_some() && ["stand", "turn"].iter().all(|c| self.pack.has(&format!("{c}_{s}")))
    }

    /// In the air over the rim of a box.
    pub(super) fn leaps_over(&self) -> bool {
        self.perch.is_none() && matches!(&self.state, State::Leap(l) if l.rim.is_some())
    }

    /// `Step::Over`. False: the thing is gone.
    pub(super) fn start_over(&mut self, x: f32, into: bool) -> bool {
        let used = self.inside.clone().or(self.obj_use.as_ref().map(|u| u.1.clone()));
        let Some((id, (rim, seat))) = used.and_then(|id| self.objects.iter().find(|o| o.id == id && o.on_ground())).and_then(|o| o.giris.map(|g| (o.id.clone(), g))) else {
            return false;
        };
        self.start_leap(x, if into { seat } else { 0.0 }, None);
        if let State::Leap(l) = &mut self.state {
            // High enough that it is still over the rim when it has come nearly to the middle.
            l.top = l.top.max(rim + CLEAR);
            let up = |h: f32| (2.0 * (l.top - h) / YERCEKIMI).sqrt();
            l.total = l.total.max((up(l.from.1) + up(l.to.1)) * 1000.0);
            l.rim = Some((id, into));
            (self.x, self.lift) = l.from;
            let l = l.clone();
            self.spring(l);
        }
        true
    }

    pub(super) fn update_leap(&mut self, mut l: Leap, dt: i64, lo: f32, hi: f32) {
        l.t += dt as f32;
        let (p, x, h) = l.at();
        (self.x, self.lift) = (x, h.max(0.0));
        if let Some((id, into)) = l.rim.as_ref().filter(|_| l.falls()) {
            // Over the highest point: from here on the front of the box hides it, or no longer does.
            self.inside = into.then(|| id.clone());
        }
        self.last_moved_ms = self.now_ms;
        if let Some((clip, first, last)) = self.leap_clip(side(self.facing)).filter(|c| c.0 == self.clip && c.1 != c.2) {
            let _ = clip;
            self.player.seek(first + ((last - first + 1) as f32 * p).min((last - first) as f32) as u32);
        }
        if p < 1.0 {
            self.state = State::Leap(l);
            return;
        }
        (self.x, self.lift) = l.to;
        if self.lift <= 0.0 {
            (self.perch, self.inside, self.lift_v) = (None, None, 0.0);
        }
        self.next_step(lo, hi);
    }

    /// Somebody calls it down from where it sits: it leaps, or it falls with its parachute when that is too high.
    pub(super) fn leave_perch(&mut self) -> bool {
        if self.perch.take().is_none() || self.lift < 1.0 {
            return false;
        }
        self.queue.clear();
        self.inside = None;
        if self.lift > 90.0 {
            let up = std::mem::take(&mut self.lift);
            self.fall_from(self.x, up, 0.0, self.facing);
        } else {
            self.queue.extend(self.leap_steps(self.facing, self.x, 0.0, None));
            self.queue.push_back(Step::Play { clip: format!("stand_{}", side(self.facing)), reverse: true, hold: false });
            self.pose = Pose::Side;
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        }
        true
    }
}
