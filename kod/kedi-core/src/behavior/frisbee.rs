//! The flying disc. A pet with a `snatch` clip gets up when the user takes the disc, runs to where it will come down to
//! the height of its mouth, jumps and carries it on. What it does not reach in the air it picks up from the floor.
use super::*;
use crate::ball::{flight, FLIGHT_MS};

/// The mouth at the top of the jump (px ahead, px up at size 1): where the drawing has the disc.
const MOUTH: (f32, f32) = (124.0, 158.0);
/// How far beside that the disc may be, and how much lower or higher it can jump than in the drawing.
const REACH: f32 = 30.0;
const HIGHER: (f32, f32) = (-32.0, 44.0);
/// From the start of the jump to the bite: the first picture of the clip.
const LEAP_MS: i64 = 170;
/// The hand has to keep the disc this long before a pet gets up for it.
const NOTICE_MS: i64 = 250;
/// It gets up and turns this many times faster than usual: it is excited.
pub(super) const QUICK: i64 = 3;
/// It runs faster than in play with the ball; the legs keep up.
pub(super) const RUSH: f32 = 1.9;
/// Slower throws are no throws.
const THROW: f32 = 110.0;
/// A pet that was busy still goes after a throw that is not older than this.
const LATE_MS: i64 = 8000;
/// The walls of the toy are a little outside the range of the pets.
const WALL: f32 = 36.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Off,
    /// Stands and looks at the disc in the hand.
    Ready,
    /// Runs, or waits under it.
    After,
    Jump,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Game {
    stage: Stage,
    held_ms: i64,
    /// This throw has been looked at.
    seen: bool,
    /// It left the hand fast enough to be a throw.
    thrown: bool,
    /// Px per ms while it is on the way up.
    drift: f32,
    /// How much higher than in the drawing it jumps (game px).
    higher: f32,
    jump_ms: i64,
}

impl Cat {
    /// The disc flies at the same speed and height for every size, so a small pet runs faster for its legs, jumps higher
    /// for its body and reaches a little farther.
    fn small(&self) -> f32 {
        (1.0 / self.size_ratio.clamp(0.3, 1.0)).sqrt()
    }

    fn top_speed(&self) -> f32 {
        RUSH * self.small()
    }

    /// How much lower and higher than in the drawing it can jump (px at size 1).
    fn jump_range(&self) -> (f32, f32) {
        (HIGHER.0, HIGHER.1 + 90.0 * (self.small() * self.small() - 1.0))
    }

    fn catches(&self) -> bool {
        ["left", "right"].iter().all(|s| ["snatch", "run", "stand", "turn", "giveball"].iter().all(|c| self.pack.has(&format!("{c}_{s}"))))
    }

    /// The name of the clip that picks a toy up from the floor, without its side.
    pub(super) fn fetch_root(&self) -> Option<String> {
        let (name, _) = self.pack.clips.iter().find(|(_, c)| c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("fetch")))?;
        Some(name.trim_end_matches("_right").trim_end_matches("_left").to_string())
    }

    /// Px that the middle of the disc is farther ahead than the ball of the drawing: half of it sticks out of the mouth.
    pub(super) fn sticks_out(&self) -> f32 {
        let drawn = self.scene_of(&self.clip).is_some_and(|s| s.role.as_deref() == Some("snatch"));
        if self.ball.is_some_and(|b| b.disc) && !drawn { 14.0 } else { 0.0 }
    }

    /// Once per tick, after the movement.
    pub(super) fn update_frisbee(&mut self, dt_ms: u32, lo: f32, hi: f32) {
        let dt = dt_ms as i64;
        let disc = self.ball.filter(|b| b.disc && self.ball_play != Frequency::Off);
        let able = self.active && self.feat_scenes && !self.force_sleep && !self.flee && !self.is_carried() && !self.is_airborne() && !self.is_hidden();
        let Some(b) = disc.filter(|_| able && self.catches()) else {
            if self.disc.stage == Stage::Jump {
                (self.lift, self.lift_v) = (0.0, 0.0);
            }
            self.disc = Game::default();
            return;
        };
        self.disc.held_ms = if b.hand { self.disc.held_ms + dt } else { 0 };
        if b.hand {
            self.disc.seen = false;
            self.disc.thrown = false;
        } else if !b.held && b.since_release_ms <= 200 && b.vx.abs() > THROW && b.h > 12.0 {
            self.disc.thrown = true;
        }
        if self.disc.stage == Stage::Jump {
            if self.clip.starts_with("snatch") {
                self.disc.jump_ms += dt;
                let t = self.disc.jump_ms as f32;
                self.lift_v = 0.0;
                self.lift = match self.player.frame() {
                    0 => {
                        self.x = (self.x + self.disc.drift * dt_ms as f32).clamp(lo, hi);
                        self.disc.higher.max(0.0) * smooth(t / LEAP_MS as f32)
                    }
                    1 => self.disc.higher * (1.0 - smooth((t - LEAP_MS as f32 - 90.0) / 200.0)),
                    _ => 0.0,
                };
                return;
            }
            self.disc.stage = Stage::Off;
            self.lift = 0.0;
        }
        // Something else has begun in the meantime.
        let ours = matches!(self.state, State::Sleeping { .. } | State::OneShot { .. } | State::Walk { .. });
        if self.disc.stage != Stage::Off && !ours {
            self.disc.stage = Stage::Off;
        }
        let idle = match self.state {
            State::Sit { blinking, .. } => !blinking,
            State::SideIdle { .. } => self.clip.starts_with("turn"),
            _ => false,
        };
        let standing = self.disc.stage == Stage::Ready && matches!(self.state, State::Sleeping { .. });
        // Whatever it does, the disc is better: a sleeper wakes, a walker stops.
        let wanted = b.hand && self.disc.held_ms > NOTICE_MS || self.disc.thrown && !self.disc.seen && !b.held;
        if wanted && self.disc.stage == Stage::Off && !idle && !self.on_stage() && !self.has_ball {
            self.leave_it();
        }
        if b.hand {
            if idle && self.disc.held_ms > NOTICE_MS && (b.x - self.x).abs() > 30.0 {
                let to = if b.x > self.x { Facing::Right } else { Facing::Left };
                self.get_up(to, vec![Step::Ready { ms: 8000 }], lo, hi);
                self.disc.stage = Stage::Ready;
            } else if standing && (b.x - self.x) * self.ahead() < -60.0 {
                let to = if self.facing == Facing::Left { Facing::Right } else { Facing::Left };
                self.get_up(to, vec![Step::Ready { ms: 8000 }], lo, hi);
            }
            return;
        }
        if !self.disc.seen && !b.held {
            // Still getting up: it looks again when it stands.
            self.disc.seen = idle || standing || b.since_release_ms > LATE_MS;
            if self.disc.thrown && (idle || standing) && b.since_release_ms <= LATE_MS {
                self.go_after(lo, hi);
                return;
            }
        }
        let running = self.disc.stage == Stage::After && matches!(self.state, State::Sleeping { .. } | State::Walk { .. });
        if running && b.resting {
            // Nothing left to jump at.
            if let State::Sleeping { left_ms } = &mut self.state {
                *left_ms = 0;
            }
        } else if running && !b.held {
            self.try_jump(lo, hi);
        }
    }

    /// Ends what it does right now, the way it would end anyway.
    fn leave_it(&mut self) {
        if self.scene_of(&self.clip).is_some() {
            self.leave_scene();
        } else if let State::Walk { target, .. } = &mut self.state {
            if (*target - self.x).abs() > 12.0 {
                *target = self.x;
                (self.obj_use, self.forced) = (None, None);
                self.queue.clear();
                self.queue.push_back(Step::Ready { ms: 8000 });
                self.disc.stage = Stage::Ready;
            }
        } else if let State::Sleeping { left_ms } | State::SideIdle { left_ms } = &mut self.state {
            *left_ms = 0;
        } else if let State::Sit { .. } = self.state {
            self.forced = None;
        }
    }

    /// How much faster than the clip it runs right now.
    pub(super) fn rush(&self) -> f32 {
        if self.disc.stage == Stage::After && self.clip.starts_with("run") {
            return self.top_speed();
        }
        match self.state {
            // Called to a place (test menu): the longer the way, the more it hurries. The legs keep up.
            State::Walk { target, .. } if self.summoned => (0.7 + (target - self.x).abs() / self.size_ratio.max(0.3) / 220.0).clamp(1.0, 2.4),
            _ => 1.0,
        }
    }

    fn ahead(&self) -> f32 {
        if self.facing == Facing::Left { -1.0 } else { 1.0 }
    }

    /// Steps from the present pose to standing towards `to`, and then `next`.
    fn get_up(&mut self, to: Facing, next: Vec<Step>, lo: f32, hi: f32) {
        let mut steps = self.up_steps(to);
        steps.extend(next);
        self.forced = None;
        self.obj_use = None;
        self.facing = if matches!(steps.first(), Some(Step::Quick { reverse: true, .. })) { self.facing } else { to };
        self.pose = Pose::Side;
        self.queue = steps.into();
        self.next_step(lo, hi);
    }

    fn up_steps(&self, to: Facing) -> Vec<Step> {
        let play = |clip: &str, f: Facing, reverse: bool| Step::Quick { clip: format!("{clip}_{}", side(f)), reverse };
        let standing = matches!(self.state, State::Sleeping { .. });
        let mut steps = Vec::new();
        if standing && to == self.facing {
            return steps;
        }
        if standing {
            steps.push(play("stand", self.facing, true));
        }
        if (self.pose == Pose::Side || standing) && to != self.facing {
            steps.push(play("turn", self.facing, true));
            steps.push(Step::Face(to));
            steps.push(play("turn", to, false));
        } else if self.pose == Pose::Front {
            steps.push(play("turn", to, false));
        }
        steps.push(play("stand", to, false));
        steps
    }

    /// The first place where it can be under the disc in time: (place, the way it looks). None: only the floor is left.
    fn meeting(&self, b: &crate::ball::BallInfo, lo: f32, hi: f32) -> Option<(f32, Facing)> {
        let k = self.size_ratio.max(0.1);
        for (ms, x, h) in flight(b, lo - WALL, hi + WALL) {
            let higher = (h - MOUTH.1 * k) / k;
            if higher < self.jump_range().0 + 6.0 || higher > self.jump_range().1 - 6.0 {
                continue;
            }
            for f in [self.facing, if self.facing == Facing::Left { Facing::Right } else { Facing::Left }] {
                let f = if f == Facing::Left { Facing::Left } else { Facing::Right };
                let d = if f == Facing::Left { -1.0 } else { 1.0 };
                let at = x - d * MOUTH.0 * k;
                let way = (at - self.x) * d;
                if at < lo || at > hi || way < 0.0 || !self.clear_of(at, 40.0) {
                    continue;
                }
                let up: i64 = self.up_steps(f).iter().map(|s| if let Step::Quick { clip, .. } = s { self.pack.get(clip).map_or(0, |c| c.total_ms() as i64 / QUICK) } else { 0 }).sum();
                let speed = self.pack.get(&format!("run_{}", side(f))).and_then(|c| c.ground_speed).unwrap_or(120.0) * k * self.top_speed();
                if up + (way / speed * 1000.0) as i64 + LEAP_MS <= ms {
                    return Some((at, f));
                }
            }
        }
        None
    }

    /// A throw from the hand beside it that it can catch after a short run: (x, height, speed ahead, speed up).
    pub(super) fn best_throw(&self, lo: f32, hi: f32) -> Option<(f32, f32, f32, f32)> {
        let k = self.size_ratio.max(0.1);
        let mut best: Option<(f32, (f32, f32, f32, f32))> = None;
        for dir in [1.0f32, -1.0] {
            let x = (self.x - dir * 60.0).clamp(lo, hi);
            for vx in (4..=16).map(|i| i as f32 * 40.0 * dir) {
                for (h, vh) in [(170.0, 0.0), (170.0, 90.0), (170.0, 200.0), (120.0, 0.0), (120.0, 120.0), (80.0, 60.0)] {
                    let mut b = crate::ball::Ball::disc(x);
                    b.throw(x, h, vx, vh);
                    let Some((at, f)) = self.meeting(&b.info(), lo, hi) else { continue };
                    // A run of about two bodies, in the way of the throw.
                    let off = ((at - self.x) * dir - 150.0 * k).abs() + if (f == Facing::Left) == (dir < 0.0) { 0.0 } else { 300.0 };
                    if best.as_ref().is_none_or(|b| off < b.0) {
                        best = Some((off, (x, h, vx, vh)));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    fn go_after(&mut self, lo: f32, hi: f32) {
        let Some(b) = self.ball else { return };
        let (at, to) = self.meeting(&b, lo, hi).unwrap_or_else(|| {
            // Too far or too low: to where it will lie, with the toy in front of the nose.
            let end = flight(&b, lo - WALL, hi + WALL).last().map_or(b.x, |p| p.1);
            let to = if end >= self.x { Facing::Right } else { Facing::Left };
            let back = 75.0 * self.size_ratio.max(0.1) * if to == Facing::Left { -1.0 } else { 1.0 };
            let at = (end - back).clamp(lo, hi);
            (if (at - self.x) * back < 0.0 { self.x } else { at }, to)
        });
        let s = side(to);
        let next = vec![
            Step::WalkTo { target: at, run: true },
            Step::Ready { ms: 1500 },
            Step::Fetch,
            Step::Play { clip: format!("stand_{s}"), reverse: true, hold: false },
        ];
        self.get_up(to, next, lo, hi);
        self.disc.stage = Stage::After;
    }

    /// Jumps when the disc will be where the mouth is at the top of the jump.
    fn try_jump(&mut self, lo: f32, hi: f32) {
        let Some(b) = self.ball else { return };
        let k = self.size_ratio.max(0.1);
        let d = self.ahead();
        let path = flight(&b, lo - WALL, hi + WALL);
        let Some(&(_, x, h)) = path.get((LEAP_MS / FLIGHT_MS) as usize) else { return };
        let off = x - (self.x + d * MOUTH.0 * k);
        // While it runs, the run carries it on, so it jumps a little earlier.
        let early = if matches!(self.state, State::Walk { .. }) { 16.0 * k } else { 0.0 };
        let higher = h - MOUTH.1 * k;
        if (off * d - early).abs() > REACH * k * self.small() || higher < self.jump_range().0 * k || higher > self.jump_range().1 * k {
            return;
        }
        let to = (self.x + off).clamp(lo, hi);
        (self.disc.drift, self.disc.higher, self.disc.jump_ms) = ((to - self.x) / LEAP_MS as f32, higher, 0);
        let s = side(self.facing);
        let mut steps = vec![Step::Play { clip: format!("snatch_{s}"), reverse: false, hold: false }];
        steps.extend(self.carry_steps(to, s, lo, hi));
        steps.push(Step::Play { clip: format!("stand_{s}"), reverse: true, hold: false });
        self.queue = steps.into();
        self.next_step(lo, hi);
        self.disc.stage = Stage::Jump;
    }

    /// `Step::Fetch`: the toy lies on the floor by now, so it is picked up like any other.
    pub(super) fn fetch_next(&mut self, lo: f32, hi: f32) {
        // It stands already: straight to the toy, if it lies ahead.
        let s = side(self.facing);
        let clip = self.fetch_root().map(|r| format!("{r}_{s}"));
        let reach = clip.as_deref().and_then(|c| self.scene_of(c)).and_then(|c| c.object.as_ref()).map(|o| o.dx);
        if let (Some(clip), Some(place)) = (clip, reach.and_then(|dx| self.ball_place(dx, s, lo, hi))) {
            let mut steps = vec![Step::WalkTo { target: place, run: false }, Step::Play { clip, reverse: false, hold: false }];
            steps.extend(self.carry_steps(place, s, lo, hi));
            steps.extend(std::mem::take(&mut self.queue));
            self.queue = steps.into();
            return;
        }
        if let Some(root) = self.fetch_root().filter(|_| self.ball.is_some_and(|b| !b.held)) {
            self.scene_wish = Some(root);
            self.forced = Some("scene");
        }
    }
}
