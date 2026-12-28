//! Drawn play with things that move by themselves: the ball in the mouth or between the paws, and the jump at a butterfly.
//! The shell owns the ball and asks `ball_hold` where it has to be; the butterfly always gets away.
use super::*;

/// How far it walks to a ball it wants, and how far it carries it.
const FETCH_FAR: f32 = 500.0;
const CARRY_PX: (u32, u32) = (120, 260);
/// Room for head and ball in front of the pet that carries it (px at size 1).
const EDGE_ROOM: f32 = 100.0;
/// The ball may have rolled on while the pet came.
const STILL_THERE: f32 = 26.0;
/// Where the paws meet the butterfly at the top of the jump (px ahead and px up at size 1).
const CATCH_DX: (f32, f32) = (20.0, 130.0);
const CATCH_UP: (f32, f32) = (55.0, 112.0);
/// The paws at the top of the jump, and the time the jump has to get there (frames 1 and 2 of the drawing).
const PAWS_DX: f32 = 40.0;
/// Where a butterfly has to be for a good jump (px ahead, px up).
pub(super) const LURE: (f32, f32) = (70.0, 80.0);
const LEAP_MS: f32 = 200.0;

/// A butterfly moves on, so the creeping pet follows it for this long.
pub(super) const STALK_MS: i64 = 7000;

impl Cat {
    /// Where to stand so that a ball at rest lies `reach` ahead as in the drawing.
    pub(super) fn ball_place(&self, reach: f32, side: &str, lo: f32, hi: f32) -> Option<f32> {
        let b = self.ball.filter(|b| b.resting && !b.held && self.ball_play != Frequency::Off)?;
        let (d, way) = if side == "left" { (-1.0, Facing::Left) } else { (1.0, Facing::Right) };
        let at = b.x - reach * d * self.size_ratio.max(0.1);
        let there = (at - self.x).abs() <= 3.0;
        if at < lo || at > hi || (at - self.x).abs() > FETCH_FAR * self.roam || !there && (at - self.x) * d < 0.0 {
            return None;
        }
        // A pet that has run after a disc and stands at it already takes it, even if somebody sits beside it.
        let at_it = b.disc && self.clip.starts_with("stand") && (at - self.x).abs() < 60.0;
        ((at_it || self.clear_of(at, 60.0)) && (there || self.can_walk_to(at - self.x, way))).then_some(at)
    }

    /// The way with the ball in the mouth, and the drawing that puts it down.
    pub(super) fn carry_steps(&mut self, place: f32, side: &str, lo: f32, hi: f32) -> Vec<Step> {
        let give = format!("giveball_{side}");
        if !self.pack.has(&give) {
            return Vec::new();
        }
        let d = if side == "left" { -1.0 } else { 1.0 };
        // The ball is ahead of the mouth: it stays on the screen, and is not put down on somebody.
        let k = self.size_ratio.max(0.1);
        let far = if d > 0.0 { (hi - EDGE_ROOM * k - place).max(0.0) } else { (place - lo - EDGE_ROOM * k).max(0.0) };
        let mut to = place;
        for _ in 0..4 {
            let at = place + d * (self.rng.range_u32(CARRY_PX.0, CARRY_PX.1) as f32).min(far);
            if self.clear_of(at + d * EDGE_ROOM / 2.0 * k, EDGE_ROOM / 2.0 * k) {
                to = at;
                break;
            }
        }
        let mut steps = Vec::new();
        if (to - place).abs() > 50.0 {
            steps.push(Step::WalkTo { target: to, run: false });
        }
        steps.push(Step::Play { clip: give, reverse: false, hold: false });
        steps
    }

    /// Keeps the ball with the drawing. Called once per tick.
    pub(super) fn update_ball(&mut self) {
        let frame = self.player.frame() as usize;
        if self.has_ball && self.ball.is_some_and(|b| b.hand) {
            // Taken out of its mouth. A walk goes on empty; a drawing without the ball would look wrong.
            (self.has_ball, self.carry) = (false, None);
            if self.scene_of(&self.clip).is_some_and(|s| !s.ball.is_empty()) {
                self.leave_scene();
                return;
            }
        }
        let list = self.scene_of(&self.clip).map(|s| (s.ball.clone(), s.object.as_ref().map(|o| o.dx)));
        match list {
            Some((ball, from)) if !ball.is_empty() && !self.is_carried() => {
                let k = self.size_ratio.max(0.1);
                let d = if self.facing == Facing::Left { -k } else { k };
                let now = ball.get(frame).copied().flatten();
                if now.is_some() && !self.has_ball {
                    // The first touch: is it still where the drawing has it?
                    let near = from.is_some_and(|dx| self.ball.is_some_and(|b| !b.held && b.h < 6.0 && (b.x - self.x - dx * d).abs() < STILL_THERE));
                    let flies = self.scene_of(&self.clip).is_some_and(|s| s.role.as_deref() == Some("snatch"));
                    let caught = flies && self.ball.is_some_and(|b| !b.held && (b.x - self.x - now.map_or(0.0, |n| n[0]) * d).abs() < 48.0 * k && (b.h - now.map_or(0.0, |n| n[1]) * k).abs() < 48.0 * k);
                    if flies && !caught {
                        return; // missed it: it lands with an empty mouth
                    }
                    if near || caught {
                        self.has_ball = true;
                    } else {
                        self.leave_scene();
                        return;
                    }
                } else if now.is_none() {
                    self.has_ball = false;
                }
                self.carry = now;
            }
            _ if self.has_ball && self.clip.starts_with("walk") && !self.is_carried() => {
                let give = self.clip_for("giveball", side(self.facing));
                match self.scene_of(&give).and_then(|s| s.walk.get(frame)).copied() {
                    Some(at) => self.carry = Some(at),
                    // No drawing for a walk with the ball (it was chased away from it): the ball stays behind.
                    None => (self.has_ball, self.carry) = (false, None),
                }
            }
            _ => (self.has_ball, self.carry) = (false, None),
        }
        if self.ball.is_none() {
            (self.has_ball, self.carry) = (false, None);
        }
    }

    /// The place of the ball while this pet has it: (x, height of its lower edge), game px.
    pub fn ball_hold(&self) -> Option<(f32, f32)> {
        let [dx, up] = self.carry.filter(|_| self.has_ball && self.active && !self.is_carried())?;
        let k = self.size_ratio.max(0.1);
        let dx = dx + self.sticks_out();
        Some((self.x + dx * if self.facing == Facing::Left { -k } else { k }, up.max(0.0) * k + self.lift))
    }

    /// Where a creeping pet goes: after a butterfly that flies on, or `target` as planned.
    pub(super) fn stalk_aim(&mut self, target: f32, dt: i64) -> f32 {
        if !self.clip.starts_with("stalk") || !self.pack.has(&self.clip_for("catch", side(self.facing))) {
            return target;
        }
        self.stalk_ms -= dt;
        // It never creeps backwards: a target that it has passed on the way after the butterfly is reached.
        let target = if (target - self.x) * if self.facing == Facing::Left { -1.0 } else { 1.0 } < 0.0 { self.x } else { target };
        if self.stalk_ms <= 0 {
            return target;
        }
        let Some(bx) = self.bfly.as_ref().and_then(|id| self.objects.iter().find(|o| o.id == *id)).map(|o| o.x) else { return target };
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let left = (bx - self.x) * d - CATCH_DX.1 * 0.7 * self.size_ratio.max(0.1);
        let aim = self.x + left * d;
        if left <= 0.0 {
            self.x // near enough, or it turned back
        } else if self.clear_of(aim, MIN_GAP) {
            aim
        } else {
            target
        }
    }

    /// Jumps when the butterfly is where the paws will be.
    pub(super) fn jump_at(&mut self, id: &str, dx: f32, lift: f32) -> bool {
        let k = self.size_ratio.max(0.1);
        let clip = self.clip_for("catch", side(self.facing));
        let within = |v: f32, (a, b): (f32, f32)| (a..=b).contains(&(v / k));
        if !self.feat_scenes || !self.pack.has(&clip) || !within(dx.abs(), CATCH_DX) || !within(lift, CATCH_UP) {
            return false;
        }
        let leap = dx - PAWS_DX * k * dx.signum();
        // No room to land: somebody stands there or is on the way.
        if !self.clear_of(self.x + leap, MIN_GAP) {
            return false;
        }
        self.catching = Some((id.to_string(), leap));
        self.obj_events.push(ObjEvent::Rise(id.to_string(), (self.x + dx) as i32));
        self.queue.push_front(Step::Watch { ms: 3000 });
        self.queue.push_front(Step::Play { clip, reverse: false, hold: false });
        true
    }

    /// At the top of the jump the butterfly slips away.
    pub(super) fn update_catch(&mut self, dt_ms: u32, lo: f32, hi: f32) {
        let Some((_, leap)) = self.catching else { return };
        if !self.clip.starts_with("catch") {
            if self.is_carried() || !self.active {
                self.catching = None;
            }
            return;
        }
        if (1..=2).contains(&self.player.frame()) {
            self.x = (self.x + leap * dt_ms as f32 / LEAP_MS).clamp(lo, hi);
        }
        if self.player.frame() >= 4 {
            if let Some((id, _)) = self.catching.take() {
                self.obj_events.push(ObjEvent::Startle(id, self.x as i32));
            }
        }
    }
}
