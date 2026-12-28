//! The way out of whatever a pet is doing: to sitting, through the same pictures by which it got there. Everything that
//! calls a pet away (the test menu, a scene, fire, stroking) goes through `settle`, so nobody changes its pose at once.
use super::*;

/// A called pet hurries: its bridges and its last steps are this much faster.
pub(super) const HURRY: f32 = 2.0;
/// What is left of a movement is played to its end when it is no longer than this, else it goes back.
const SHORT_MS: i64 = 700;
/// The way back out of a movement never takes longer than this.
const BACK_MS: i64 = 450;

/// Every picture on the way back is on the screen for a tick of the shell.
pub(super) fn back_ms(frames: u32) -> i64 {
    BACK_MS.max(frames as i64 * 60)
}
/// A drawn scene that is over so soon ends by itself, a longer one melts into its last pose.
const SCENE_END_MS: i64 = 900;

/// How it is there when the clip that is on the screen ends.
#[derive(Clone, Copy, PartialEq)]
enum Now {
    Front,
    Side,
    Half,
    Feet,
    Lying,
    /// Curled up, and in the other ways to sleep (`sleepin_flop`).
    Asleep,
}

fn root(clip: &str) -> &str {
    clip.strip_suffix("_left").or(clip.strip_suffix("_right")).unwrap_or(clip)
}

impl Cat {
    /// Leaves what it does and sits down: in front (`None`) or sideways looking to that side. `next` comes after it.
    /// In the air, in the hand and on the way over the edge of the screen it only forgets its plans.
    pub(super) fn settle(&mut self, to: Option<Facing>, next: Vec<Step>) {
        if self.is_airborne() || self.is_carried() || matches!(self.state, State::Fly { .. }) {
            (self.arriving, self.leaving, self.chase_dir) = (None, false, None);
            return;
        }
        if self.perch.is_some() && !self.is_guest() && self.leave_perch() {
            self.called = true;
            return;
        }
        if self.called && to.is_none() && next.is_empty() && !matches!(self.state, State::Sit { .. }) {
            return; // on its way to sitting already
        }
        self.chase_dir = None;
        if self.leaving || self.arriving.is_some() {
            // Not there yet: it comes in first. Whoever still waits for its turn has it now.
            self.arriving = self.arriving.map(|w| w.min(1));
            self.called = true;
            return;
        }
        (self.mouse_req, self.zoomies_ms, self.stroked_ms) = (None, 0, 0);
        (self.kick_armed, self.asleep) = (false, false);
        self.bfly = None;
        if self.climbs_out() {
            self.called = true;
            return;
        }
        if let State::Sit { blinking, .. } = self.state {
            if to.is_none() && next.is_empty() {
                self.state = State::Sit { idle_left_ms: 0, blink_in_ms: 3000, blinking: false };
                if blinking {
                    self.set_clip("sit_breath");
                }
                self.forget_objects();
                self.queue.clear();
                self.pose = Pose::Front;
                return;
            }
        }
        // It looks the way its picture does, whatever it had in mind.
        if let Some(f) = self.drawn_side() {
            self.facing = f;
        }
        let on_bed = self.inside.is_some();
        let now = self.end_clip(to);
        let s = side(self.facing);
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        if now == Now::Asleep {
            // The same way to sleep it went in by.
            let style = root(&self.clip).trim_start_matches("sleepin").trim_start_matches("sleep").to_string();
            self.queue.push_back(play(format!("sleepin{style}_{s}"), true));
        }
        match now {
            Now::Asleep | Now::Lying => self.queue.push_back(play(format!("lie_{s}"), true)),
            Now::Half => self.queue.push_back(Step::Part { clip: format!("stand_{s}"), frames: 2, reverse: true }),
            Now::Feet => self.queue.push_back(play(format!("stand_{s}"), true)),
            _ => {}
        }
        if on_bed {
            self.queue.push_back(Step::Leave);
        } else {
            self.forget_objects();
        }
        let front = now == Now::Front;
        match to {
            None if !front => self.queue.push_back(play(format!("turn_{s}"), true)),
            Some(f) if front || f != self.facing => {
                if !front {
                    self.queue.push_back(play(format!("turn_{s}"), true));
                }
                self.queue.push_back(Step::Face(f));
                self.queue.push_back(play(format!("turn_{}", side(f)), false));
            }
            _ => {}
        }
        self.pose = if to.is_none() { Pose::Front } else { Pose::Side };
        self.called = next.is_empty();
        self.hurry = true;
        self.queue.extend(next);
    }

    /// The side a pet at rest shows. The plain sitting clip of a pet that sits sideways looks to the right.
    pub(super) fn resting_side(&self) -> Option<Facing> {
        let sideways = self.clip.starts_with("sit_") && self.pack.has("sit_breath_left");
        self.drawn_side().or(sideways.then_some(Facing::Right))
    }

    /// A pet that rests sideways turns round over its front (`about_*`: side to front) before it does anything to the other side.
    pub(super) fn round_first(&mut self) {
        let (Some(Step::Play { clip, .. } | Step::Part { clip, .. } | Step::Quick { clip, .. }), Some(now)) = (self.queue.front(), self.resting_side()) else { return };
        let to = if clip.ends_with("_left") { Facing::Left } else if clip.ends_with("_right") { Facing::Right } else { return };
        if clip.starts_with("about") || self.clip.starts_with("about") {
            return;
        }
        for s in self.round(now, to).into_iter().rev() {
            self.queue.push_front(s);
        }
    }

    fn round(&self, now: Facing, to: Facing) -> Vec<Step> {
        let (a, b) = (format!("about_{}", side(now)), format!("about_{}", side(to)));
        if now == to || self.is_airborne() || self.is_carried() || !self.pack.has(&a) || !self.pack.has(&b) {
            return Vec::new();
        }
        vec![Step::Play { clip: a, reverse: false, hold: false }, Step::Play { clip: b, reverse: true, hold: false }]
    }

    /// It is about to sit down for a while and looks the other way than its picture: it turns round for that. True: it does.
    pub(super) fn round_to_sit(&mut self) -> bool {
        let Some(now) = self.resting_side().filter(|_| !self.clip.starts_with("about") && self.pack.has("sit_breath_left")) else { return false };
        let steps = self.round(now, self.facing);
        if steps.is_empty() {
            return false;
        }
        self.queue = steps.into();
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        self.pose = Pose::Front;
        true
    }

    /// One that only sat begins with the steps of `settle` right away.
    pub(super) fn get_going(&mut self) {
        if matches!(self.state, State::Sit { .. } | State::SideIdle { .. } | State::Pet { .. }) && !self.queue.is_empty() {
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        }
    }

    /// It has heard: a sign over the head at once, before it has ended what it does.
    pub(super) fn heard(&mut self) {
        if self.called && !self.is_airborne() && !self.is_hidden() {
            self.sign(crate::fx::Kind::Exclaim);
        }
    }

    fn forget_objects(&mut self) {
        (self.obj_use, self.obj_retry) = (None, None);
    }

    /// The side the picture on the screen shows.
    fn drawn_side(&self) -> Option<Facing> {
        if self.clip.ends_with("_left") { Some(Facing::Left) } else if self.clip.ends_with("_right") { Some(Facing::Right) } else { None }
    }

    /// In the box, or on the way in or out: it goes on with the way out it had planned, and does nothing else in there.
    fn climbs_out(&mut self) -> bool {
        let out = |s: &Step| matches!(s, Step::OutOfBox(..) | Step::Over { into: false, .. }) || matches!(s, Step::Play { clip, .. } if clip.starts_with("boxout"));
        let drawn = self.clip.starts_with("box") || self.inside.is_some() && self.queue.iter().any(out);
        let sits = self.inside.is_some() && self.queue.iter().any(|s| matches!(s, Step::Leave)) && (self.clip.starts_with("sit_") || self.clip.starts_with("turn_"));
        if !drawn && !sits && !self.leaps_over() {
            return false;
        }
        let boxes = |c: &str| c.starts_with("boxpeek");
        self.queue.retain(|s| !matches!(s, Step::Sleep { .. } | Step::OnBox(_)) && !matches!(s, Step::Play { clip, .. } if boxes(clip)));
        // Only the last way in counts: after `boxin` it is in the box once.
        let keep = self.clip.starts_with("boxin");
        self.queue.retain(|s| keep || !matches!(s, Step::InBox(_)));
        if !matches!(self.state, State::OneShot { .. } | State::Hop { .. } | State::Leap(_)) || boxes(&self.clip) {
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        }
        self.pose = Pose::Side;
        self.hurry = true;
        true
    }

    /// Ends the clip on the screen as soon as it can be left, and says how the pet is there then. Its plans are gone.
    fn end_clip(&mut self, to: Option<Facing>) -> Now {
        const AT_ONCE: State = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        let halted = self.halt.take().is_some();
        let clip = self.clip.clone();
        let name = root(&clip).to_string();
        if name == "about" {
            // Turning round: it goes on over the front to the other side.
            let rest = self.queue.iter().find(|s| matches!(s, Step::Play { clip, reverse: true, .. } if clip.starts_with("about"))).cloned();
            let end = if let Some(Step::Play { clip, .. }) = &rest { clip.clone() } else { clip.clone() };
            self.facing = if end.ends_with("_left") { Facing::Left } else { Facing::Right };
            self.queue = rest.into_iter().collect();
            return Now::Side;
        }
        match &self.state {
            State::Hidden { .. } => {
                self.reappear();
                return if self.pose == Pose::Front { Now::Front } else { Now::Side };
            }
            State::Waiting { .. } => {
                self.give_up_waiting();
                return if self.pose == Pose::Front { Now::Front } else { Now::Side };
            }
            State::Dash { .. } => {
                let look = Step::Play { clip: format!("look_{}", side(self.facing)), reverse: false, hold: false };
                self.queue = [Step::Slide, self.sit_back(), look].into();
                self.state = AT_ONCE;
                return Now::Side;
            }
            State::Slide { .. } => {
                self.queue = [self.sit_back()].into();
                return Now::Side;
            }
            State::Walk { .. } if !halted => {
                self.queue.clear();
                // To the end of the step, still going the same way.
                let left = self.player.cycle_remaining_ms() as i64;
                self.state = State::Walk { target: self.x, tail_left_ms: Some(left) };
                return Now::Feet;
            }
            State::Hop { .. } => {
                self.queue.clear();
                return Now::Side;
            }
            State::Rise { .. } => {
                self.queue = [Step::Part { clip, frames: self.frame_index() + 1, reverse: true }].into();
                self.state = AT_ONCE;
                return Now::Side;
            }
            State::Fall { .. } => {
                self.queue.clear();
                return Now::Side;
            }
            _ => {}
        }
        let left = match self.state {
            State::OneShot { left_ms, hold_left_ms, .. } => left_ms - hold_left_ms.max(0),
            _ => 0,
        };
        let playing = matches!(self.state, State::OneShot { .. }) && left > 0;
        if let Some(scene) = self.scene_of(&clip).cloned() {
            if playing && left <= SCENE_END_MS && scene.guests.is_empty() {
                self.queue.clear();
                self.state = State::OneShot { left_ms: left, hold_left_ms: 0, peak: None };
                let back = self.bridge(scene.to.as_ref().unwrap_or(&scene.from), side(self.facing), true);
                self.queue.extend(back);
                return if scene.to.as_ref().unwrap_or(&scene.from).0 == "sit_breath" { Now::Front } else { Now::Side };
            }
            self.leave_scene();
            return if self.pose == Pose::Front { Now::Front } else { Now::Side };
        }
        let leaps = self.queue.iter().any(|s| matches!(s, Step::Leap { .. } | Step::Over { .. }));
        self.queue.clear();
        if leaps && name == "pounce" {
            // Crouched for a leap that does not come.
            self.queue.push_back(Step::Back { clip, frames: self.frame_index() + 1 });
            self.state = AT_ONCE;
            return Now::Feet;
        }
        let back = self.player.is_reversed();
        // A bridge: (how it is at its beginning, at its end).
        let bridge = match name.as_str() {
            "turn" => Some((Now::Front, Now::Side)),
            "stand" => Some((Now::Side, Now::Feet)),
            "lie" => Some((Now::Side, Now::Lying)),
            "scratchin" => Some((Now::Feet, Now::Feet)),
            n if n.starts_with("sleepin") => Some((Now::Lying, Now::Asleep)),
            _ => None,
        };
        if let Some((first, last)) = bridge {
            if !playing {
                // Held in its last picture, or just over.
                self.state = AT_ONCE;
                let (frame, count) = (self.frame_index(), self.pack.get(&clip).map_or(1, |c| c.frame_count));
                if frame > 0 && frame + 1 < count {
                    self.queue.push_back(Step::Part { clip, frames: frame + 1, reverse: true });
                    return first;
                }
                return if frame == 0 { first } else { last };
            }
            if name == "turn" && !back && to == Some(self.facing) {
                self.state = State::OneShot { left_ms: left, hold_left_ms: 0, peak: None };
                return last; // it turns there already
            }
            if !back {
                // Back from the picture that is on the screen.
                self.queue.push_back(Step::Part { clip, frames: self.frame_index() + 1, reverse: true });
                self.state = AT_ONCE;
            } else {
                self.state = State::OneShot { left_ms: left, hold_left_ms: 0, peak: None };
            }
            return first;
        }
        if playing {
            if left > SHORT_MS && !back && self.drift_px_s == 0.0 {
                self.queue.push_back(Step::Back { clip: clip.clone(), frames: self.frame_index() + 1 });
                self.state = AT_ONCE;
            } else {
                self.state = State::OneShot { left_ms: left, hold_left_ms: 0, peak: None };
            }
        } else {
            self.state = AT_ONCE;
        }
        match name.split('_').next().unwrap_or("") {
            "sit" => Now::Front,
            "walk" | "run" | "stalk" | "stretch" | "eat" | "drink" | "pounce" | "panic" | "brake" | "landing" => Now::Feet,
            "scratch" => {
                let down = self.clip_for("scratchin", side(self.facing));
                if self.pack.has(&down) {
                    self.queue.push_back(Step::Play { clip: down, reverse: true, hold: false });
                }
                Now::Feet
            }
            "roll" => Now::Lying,
            "sleep" => Now::Asleep,
            "pin" => Now::Half,
            _ => Now::Side,
        }
    }

    /// From the slide to sitting: back on its haunches first.
    pub(super) fn sit_back(&self) -> Step {
        Step::Part { clip: format!("stand_{}", side(self.facing)), frames: 2, reverse: true }
    }

    /// How long until the steps up to the first one that is no bridge are over, at the pace of a pet in a hurry (ms).
    pub(super) fn bridge_ms(&self) -> i64 {
        let left = if let State::OneShot { left_ms, .. } | State::Walk { tail_left_ms: Some(left_ms), .. } = self.state { left_ms } else { 0 };
        let steps: i64 = self
            .queue
            .iter()
            .map(|s| match s {
                Step::Play { clip, .. } => self.pack.get(clip).map_or(0, |c| c.total_ms() as i64),
                Step::Back { clip, frames } => self.pack.get(clip).map_or(0, |c| c.first_ms((*frames).min(c.frame_count)) as i64).min(back_ms(*frames)),
                Step::Part { clip, frames, .. } => self.pack.get(clip).map_or(0, |c| c.first_ms((*frames).min(c.frame_count)) as i64),
                _ => 0,
            })
            .sum();
        ((left + steps) as f32 / HURRY) as i64
    }
}
