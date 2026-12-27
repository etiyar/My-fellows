//! Standing on windows. A pet that is dropped over the top edge of a window lands there, lives on it as on a small floor
//! of its own, and after a while jumps off the end (a winged one glides). Heights of a pet (`alt`, `lift`, the flames)
//! always count from the floor it is on. The shell says where the edges are and draws every floor for itself.
use super::*;

/// The top edge of a window, in game px. Heights count from the floor of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Ledge {
    /// The window.
    pub id: u64,
    /// The part that can be seen.
    pub l: f32,
    pub r: f32,
    pub h: f32,
    /// Free space above it.
    pub room: f32,
    /// The whole window: its left edge and width. They tell a moved window from a covered one.
    pub win_l: f32,
    pub win_w: f32,
}

impl Ledge {
    fn holds(&self, x: f32) -> bool {
        (self.l..=self.r).contains(&x)
    }
}

/// Narrower edges are no place to live.
pub const MIN_WIDTH: f32 = 90.0;
/// The bounds end this far inside the edge.
const PAD: f32 = 16.0;
/// Lower than this over the floor it makes no difference.
const MIN_UP: f32 = 24.0;
/// How long a pet stays before it jumps off.
const STAY_MS: (u32, u32) = (25_000, 70_000);
/// A window that moves faster than this (game px per ms) is pulled away under the feet. A calm hand moves one at less than 2.
const TOO_FAST: f32 = 2.6;
/// The jump off the end (px/s).
const LEAP: (f32, f32) = (150.0, 190.0);
/// So much of its height has to fit under the top of the screen. The rest of the head is cut off there.
const HEAD_ROOM: f32 = 0.5;
/// A flight from edge to edge of a window needs no more height than this (sprite px).
const FLY_MOST: f32 = 110.0;

impl Cat {
    /// The window edge it is on. None: the floor of the screen.
    pub fn ledge(&self) -> Option<&Ledge> {
        self.floor.as_ref()
    }

    fn height(&self) -> f32 {
        self.sit_h() as f32 * self.size_ratio
    }

    /// Is on its way down (or in the hand), measured from the floor of the screen.
    fn falls(&self) -> bool {
        matches!(self.state, State::Dropped { .. } | State::Chute { .. })
    }

    pub(super) fn limit_alt(&mut self) {
        let most = match &self.floor {
            Some(f) => ((f.room - self.canvas_h() as f32 * self.size_ratio) / self.size_ratio.max(0.1)).min(FLY_MOST),
            None => f32::MAX,
        };
        let a = self.free_alt.min(most);
        self.max_alt = if a >= MIN_FLIGHT_ALT { a } else { 0.0 };
    }

    /// Its heights count from the floor of the screen again.
    pub(super) fn leave_ledge(&mut self) {
        let Some(f) = self.floor.take() else { return };
        self.alt += f.h / self.size_ratio.max(0.1);
        for c in self.chute.iter_mut().chain(&mut self.old_chutes) {
            c.shift_up(f.h);
        }
        self.yangin.yamalar.clear();
        self.skip = Some(f.id);
        self.limit_alt();
    }

    fn stand_on(&mut self, l: Ledge) {
        if let Some(t) = self.tasima.as_mut() {
            t.shift_up(-l.h);
        }
        for c in self.chute.iter_mut().chain(&mut self.old_chutes) {
            c.shift_up(-l.h);
        }
        self.floor = Some(l);
        self.under = 0.0;
        self.stay_ms = self.rng.range_u32(STAY_MS.0, STAY_MS.1) as i64;
        self.limit_alt();
        self.place_carried();
    }

    /// Falls from where it is, with this speed.
    pub(super) fn drop_off(&mut self, vx: f32, vh: f32) {
        let Some(f) = self.floor else { return };
        if self.is_held() {
            return self.leave_ledge();
        }
        if !matches!(self.state, State::Dropped { .. } | State::Chute { .. }) {
            let up = f.h + self.height() * 0.6;
            self.grab(self.x, up); // leaves the ledge
        } else {
            self.leave_ledge();
            if let Some(t) = self.tasima.as_mut() {
                t.shift_up(f.h);
            }
        }
        if let Some(t) = self.tasima.as_mut() {
            (t.vx, t.vh) = (vx, vh);
        }
        self.under = 0.0;
        if self.is_held() {
            self.let_go();
            // The feet leave from the edge, whatever the drawing of the fall has under its chest.
            if let Some(t) = self.tasima.as_mut() {
                t.shift_up(f.h - t.ayak());
            }
            self.place_carried();
        }
    }

    /// `Step::LeapOff`: over the end it looks at.
    pub(super) fn leap_off(&mut self) {
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        self.drop_off(d * LEAP.0, LEAP.1);
    }

    /// Walks to the nearer end and jumps.
    fn go_to_the_end(&mut self, lo: f32, hi: f32) {
        let to = if self.x - lo < hi - self.x { lo } else { hi };
        let way = if to < self.x || to == lo { Facing::Left } else { Facing::Right };
        let s = side(way);
        let play = |clip: &str| Step::Play { clip: format!("{clip}_{s}"), reverse: false, hold: false };
        self.settle(None, Vec::new());
        self.facing = way;
        self.pose = Pose::Side;
        self.queue.extend([play("turn"), play("stand")]);
        if (to - self.x).abs() > 3.0 && self.pack.has(&format!("walk_{s}")) {
            self.queue.push_back(Step::WalkTo { target: to, run: false });
        }
        self.queue.push_back(Step::LeapOff);
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }

    /// The window has moved, shrunk, gone, or something covers it.
    fn follow_ledge(&mut self, ledges: &[Ledge], dt: u32) {
        let Some(old) = self.floor else { return };
        let same = |l: &&Ledge| l.id == old.id;
        let Some(any) = ledges.iter().find(same) else { return self.drop_off(0.0, 0.0) };
        let moved = if (any.win_w - old.win_w).abs() < 1.0 { any.win_l - old.win_l } else { 0.0 };
        if moved.abs().max((any.h - old.h).abs()) > TOO_FAST * dt.max(16) as f32 {
            return self.drop_off(0.0, 0.0);
        }
        if moved != 0.0 {
            self.shift_x(moved);
        }
        match ledges.iter().filter(same).find(|l| l.holds(self.x)) {
            Some(l) if l.room >= self.height() * HEAD_ROOM && l.h >= MIN_UP => {
                self.floor = Some(*l);
                self.limit_alt();
            }
            _ => self.drop_off(0.0, 0.0),
        }
    }
}

/// Like `update_all`, with the window edges as further floors. Pets on different floors do not know of each other.
pub fn update_floors(cats: &mut [Cat], ledges: &[Ledge], dt: u32, lo: f32, hi: f32) {
    for c in cats.iter_mut().filter(|c| c.active) {
        c.follow_ledge(ledges, dt);
        if c.is_held() {
            c.skip = None; // the hand decides where it comes down
        }
        // What it would fall on.
        c.under = 0.0;
        if let (None, Some(t)) = (&c.floor, &c.tasima) {
            let (x, feet) = (c.x, t.ayak());
            let fits = |l: &&Ledge| l.holds(x) && l.h <= feet + 1.0 && l.h >= MIN_UP && l.room >= c.height() * HEAD_ROOM && Some(l.id) != c.skip;
            c.under = ledges.iter().filter(fits).map(|l| l.h).fold(0.0, f32::max);
        }
    }
    let here: Vec<bool> = cats.iter().map(|c| c.active).collect();
    let mut floors: Vec<Option<Ledge>> = vec![None];
    for c in cats.iter().filter(|c| c.active) {
        if c.floor.is_some_and(|f| !floors.iter().flatten().any(|g| (g.id, g.l) == (f.id, f.l))) {
            floors.push(c.floor);
        }
    }
    for f in floors {
        let on = |c: &Cat| c.floor.map(|g| (g.id, g.l)) == f.map(|g| (g.id, g.l));
        let (a, b) = f.map_or((lo, hi), |f| (f.l + PAD, f.r - PAD));
        let mine: Vec<bool> = cats.iter().zip(&here).map(|(c, h)| *h && on(c)).collect();
        for (c, m) in cats.iter_mut().zip(&mine) {
            c.active = *m;
        }
        update_all(cats, dt, a, b);
        for c in cats.iter_mut().filter(|c| c.active && c.floor.is_some()) {
            c.stay_ms -= dt as i64;
            if c.stay_ms <= 0 && !c.force_sleep && !c.asleep && matches!(c.state, State::Sit { .. }) {
                c.go_to_the_end(a, b);
            }
        }
        for (c, h) in cats.iter_mut().zip(&here) {
            c.active = *h;
        }
    }
    for c in cats.iter_mut().filter(|c| c.active && c.floor.is_none()) {
        let feet = c.tasima.as_ref().map(|t| t.ayak());
        if let (true, Some(feet)) = (c.falls() && c.under > 0.0, feet) {
            let (x, under) = (c.x, c.under);
            if feet <= under && c.tasima.as_ref().is_some_and(|t| t.vh <= 0.0) {
                if let Some(l) = ledges.iter().find(|l| l.h == under && l.holds(x)) {
                    c.stand_on(*l);
                }
            }
        } else if feet.is_none() {
            c.skip = None; // down on the floor: the same window counts again
        }
    }
}
