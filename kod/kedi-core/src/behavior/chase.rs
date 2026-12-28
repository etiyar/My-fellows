//! The panic run and the chase: one pet annoys another one that breathes fire, and runs.
//! Who annoys is in the pack (a scene clip with the role `tease`), who chases is any pet that can fly a fire pass.
use super::*;

/// Panic is much faster than the normal run (px/s).
const DASH: f32 = 270.0;
/// The slide starts a little slower and is over when the pet nearly stands.
const SLIDE_FROM: f32 = 210.0;
const SLIDE_MS: i64 = 620;
/// How far from the other pet the teasing happens, and how long the pet waits for an answer.
const NOSE_GAP: f32 = 104.0;
/// So long it takes to turn round and stand up on the other side (s).
const TURN_S: f32 = 1.1;
/// The longest run without a rest.
const MOST_DASH: f32 = 1100.0;
const DARE_MS: i64 = 14_000;
const TEASE_CD_MS: i64 = 8 * 60_000;
/// Less width than this and there is nowhere to run.
const TEASE_ROOM: f32 = 280.0;
/// How it comes: walking, running, else in its fastest gallop. A short way is always walked.
const GAIT: (f32, f32) = (0.45, 0.8);
const GALLOP_FROM: f32 = 150.0;

impl Cat {
    /// Own drawings for running in panic this way: the gallop, the slide and the look back.
    pub(super) fn can_dash(&self, side: &str) -> bool {
        self.feat_scenes && ["panic", "brake", "look"].iter().all(|c| self.pack.has(&format!("{c}_{side}")))
    }

    /// Runs in panic to `target` and slides to a stop. With `around` it leaves the screen on the way and comes in on the other side.
    pub(super) fn dash_steps(&self, target: f32, around: Option<f32>) -> Vec<Step> {
        let mut out = Vec::new();
        if let Some(edge) = around {
            out.push(Step::Dash { target: edge, leave: true });
            out.push(Step::Around);
        }
        let s = side(self.facing);
        out.push(Step::Dash { target, leave: false });
        out.push(Step::Slide);
        out.push(self.sit_back());
        out.push(Step::Play { clip: format!("look_{s}"), reverse: false, hold: false });
        out
    }

    pub(super) fn start_dash(&mut self, target: f32, leave: bool) {
        let s = side(self.facing);
        self.leaving = leave;
        self.klip_degistir(&format!("panic_{s}"));
        self.state = State::Dash { target };
    }

    /// Off the screen on one side: comes in on the other one, still running.
    pub(super) fn go_around(&mut self, lo: f32, hi: f32) {
        // The bounds are still the wide ones.
        self.x = if self.facing == Facing::Right { lo } else { hi };
        self.leaving = false;
        self.arriving = Some(0);
    }

    pub(super) fn start_slide(&mut self) {
        let s = side(self.facing);
        self.set_clip(&format!("brake_{s}"));
        self.state = State::Slide { left_ms: SLIDE_MS };
    }

    /// One tick of `Dash` or `Slide`.
    pub(super) fn update_dash(&mut self, dt: i64, lo: f32, hi: f32) {
        let k = self.size_ratio.max(0.1);
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        self.last_moved_ms = self.now_ms;
        match self.state {
            State::Dash { target } => {
                let step = DASH * k * dt as f32 / 1000.0;
                let left = (target.clamp(lo, hi) - self.x) * d;
                self.x += d * step.min(left.max(0.0));
                if left <= step {
                    self.next_step(lo, hi);
                }
            }
            State::Slide { left_ms } => {
                let p = left_ms as f32 / SLIDE_MS as f32;
                self.x = (self.x + d * SLIDE_FROM * k * p * dt as f32 / 1000.0).clamp(lo, hi);
                self.state = State::Slide { left_ms: left_ms - dt };
                if left_ms <= dt {
                    self.next_step(lo, hi);
                }
            }
            _ => {}
        }
    }

    // ---- Teasing -------------------------------------------------------------------------------------------------

    fn tease_clip(&self, side: &str) -> Option<String> {
        let name = |n: &String| n.ends_with(side);
        self.pack.clips.iter().find(|(n, c)| name(n) && c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("tease"))).map(|(n, _)| n.clone())
    }

    /// Whom it could annoy now: (name, where to stand, facing that pet).
    fn victim(&self, lo: f32, hi: f32) -> Option<(String, f32, Facing)> {
        let o = self.others.iter().filter(|o| o.burns && o.free).min_by(|a, b| (a.x - self.x).abs().total_cmp(&(b.x - self.x).abs()))?;
        // On the side it is already on, if there is room to stand.
        let d = if self.x >= o.x { 1.0 } else { -1.0 };
        let at = o.x + d * NOSE_GAP * self.size_ratio.max(1.0);
        let f = if d > 0.0 { Facing::Left } else { Facing::Right };
        (at >= lo && at <= hi && (self.insist || (o.x - self.x).abs() < 700.0 * self.roam) && self.clear_except(at, &o.name)).then(|| (o.name.clone(), at, f))
    }

    /// Where it stands in front of a nose at `x`.
    pub(super) fn tease_place(&self, x: f32, right: bool) -> f32 {
        x + if right { 1.0 } else { -1.0 } * NOSE_GAP * self.size_ratio.max(1.0)
    }

    /// The other one may sit from here (when this pet is on its left) up to there (on its right). None: too narrow.
    pub(super) fn tease_room(&self, lo: f32, hi: f32) -> Option<(f32, f32)> {
        let gap = NOSE_GAP * self.size_ratio.max(1.0);
        (hi - lo >= TEASE_ROOM.max(gap)).then_some((lo + gap, hi - gap))
    }

    fn clear_except(&self, x: f32, name: &str) -> bool {
        self.insist || self.others.iter().filter(|o| o.name != name).all(|o| (o.x - x).abs() > STACK_GAP)
    }

    pub(super) fn tease_weight(&self, lo: f32, hi: f32) -> f32 {
        let ok = self.feat_scenes
            && self.feat_pair
            && !self.stage_taken()
            && (self.tease_cd_ms <= 0 || self.forced == Some("tease"))
            && hi - lo >= TEASE_ROOM
            && ["left", "right"].iter().all(|s| self.can_dash(s) && self.tease_clip(s).is_some())
            && self.victim(lo, hi).is_some();
        if ok { self.params.w_yawn.max(self.params.w_stretch) * 0.8 } else { 0.0 }
    }

    /// Walks up, puffs up in front of the other pet and waits for what happens.
    pub(super) fn tease_steps(&mut self, lo: f32, hi: f32, steps: &mut Vec<Step>) -> Option<()> {
        let (name, at, face) = self.victim(lo, hi)?;
        self.tease_cd_ms = TEASE_CD_MS;
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        let far = (at - self.x).abs() > 6.0;
        let way = if at > self.x { Facing::Right } else { Facing::Left };
        if far {
            self.turn_to(way, steps);
            let w = side(way);
            if self.pose == Pose::Front {
                steps.push(play(format!("turn_{w}"), false));
            }
            steps.push(play(format!("stand_{w}"), false));
            let dice = self.rng.next_f32();
            let long = (at - self.x).abs() >= GALLOP_FROM;
            if long && dice >= GAIT.1 && self.can_dash(w) {
                // The slide takes the rest of the way.
                let slide = SLIDE_FROM * self.size_ratio.max(0.1) * SLIDE_MS as f32 / 2000.0;
                let before = at - slide * (at - self.x).signum();
                steps.push(Step::Dash { target: before, leave: false });
                steps.push(Step::Slide);
                steps.push(self.sit_back());
                steps.push(play(format!("look_{w}"), false));
            } else {
                steps.push(Step::WalkTo { target: at, run: long && dice >= GAIT.0 && self.pack.has(&format!("run_{w}")) });
                steps.push(play(format!("stand_{w}"), true));
            }
            self.pose = Pose::Side;
        }
        // `turn_to` changes the facing at once; the step brings it back in time.
        let s = side(face);
        if far && way != face {
            steps.push(play(format!("turn_{}", side(way)), true));
            steps.push(Step::Face(face));
            steps.push(play(format!("turn_{s}"), false));
        } else if !far {
            self.turn_to(face, steps);
            if self.pose == Pose::Front {
                steps.push(play(format!("turn_{s}"), false));
            }
        }
        let clip = self.tease_clip(s)?;
        steps.push(play(format!("stand_{s}"), false));
        steps.push(play(clip.clone(), false));
        steps.push(play(clip, false));
        steps.push(Step::Dare(name));
        steps.push(play(format!("stand_{s}"), true));
        self.pose = Pose::Side;
        Some(())
    }

    pub(super) fn start_daring(&mut self, name: String) {
        self.state = State::Daring { name, left_ms: DARE_MS };
    }

    /// The fire comes: turns on the spot and runs, over the edge of the screen and in again on the other side.
    pub(super) fn run_for_it(&mut self, dir: f32, lo: f32, hi: f32) {
        self.sign(crate::fx::Kind::Exclaim);
        let away = if dir > 0.0 { Facing::Right } else { Facing::Left };
        let was = std::mem::replace(&mut self.facing, away);
        let edge = if dir > 0.0 { hi + self.outside() } else { lo - self.outside() };
        let stop = if dir > 0.0 { lo + (hi - lo) * 0.3 } else { hi - (hi - lo) * 0.3 };
        // On a wide screen the edge may be too far away: there it only runs a good way.
        let near = (edge - self.x).abs() < MOST_DASH;
        let mut steps = vec![Step::Play { clip: format!("stand_{}", side(away)), reverse: false, hold: false }];
        steps.extend(if near { self.dash_steps(stop, Some(edge)) } else { self.dash_steps(self.x + dir * MOST_DASH * 0.7, None) });
        self.facing = was;
        self.settle(Some(away), steps);
        self.get_going();
    }

    /// Could fly a fire pass at once.
    fn passes(&self, lo: f32, hi: f32) -> bool {
        self.ready_to_burn() && self.gecis_mumkun(lo, hi)
    }

    /// Answers a dare: with a fire pass, or from the floor where the screen is too narrow for one.
    pub(super) fn ready_to_burn(&self) -> bool {
        self.strafe_play != Frequency::Off && self.actions.is_enabled("strafe") && self.free_guest() && self.can_fire() && self.can_fly()
    }

    /// The flame has just left its mouth.
    fn blows(&self) -> bool {
        self.clip.starts_with("breath") && self.player.frame() >= 2
    }
}

/// Carries a dare over to the other pet and tells the one that dared when to run.
pub(super) fn direct(cats: &mut [Cat], lo: f32, hi: f32) {
    for i in 0..cats.len() {
        if !cats[i].active {
            continue;
        }
        let State::Daring { name, left_ms } = &cats[i].state else { continue };
        if matches!(cats[i].prank, Some(prank::Prank::Chase { .. })) {
            continue;
        }
        let (name, left, x) = (name.clone(), *left_ms, cats[i].x);
        let Some(j) = cats.iter().position(|c| c.active && c.name == name) else {
            cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
            continue;
        };
        let dir = if x >= cats[j].x { 1.0 } else { -1.0 };
        match cats[j].state {
            State::Sit { .. } if left == DARE_MS || cats[j].chase_dir.is_none() => {
                if !cats[j].ready_to_burn() {
                    cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
                    continue;
                }
                if cats[j].passes(lo, hi) && prank::begin_chase(cats, i, j, lo, hi) {
                    cats[i].heard();
                    continue;
                }
                cats[j].chase_dir = Some(dir);
                cats[j].sign(crate::fx::Kind::Anger);
                if cats[j].passes(lo, hi) {
                    cats[j].request_action("strafe");
                } else {
                    cats[j].mouse_req = Some(("fire", if dir > 0.0 { Facing::Right } else { Facing::Left }));
                    cats[j].request_action("fire");
                }
            }
            _ if cats[j].blows() => cats[i].run_for_it(dir, lo, hi),
            State::Strafe { dir, .. } => {
                // Runs when the fire is about to reach it.
                let ahead = (x - cats[j].x) * dir;
                let turning = gecis::HIZ * cats[j].size_ratio * cats[j].squeeze * TURN_S;
                if ahead < 230.0 * cats[j].size_ratio.max(0.5) + turning {
                    cats[i].run_for_it(dir, lo, hi);
                }
            }
            _ => {}
        }
        if left <= 0 {
            cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        }
    }
}
