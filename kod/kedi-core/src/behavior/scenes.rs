//! Drawn scenes: the pack says from which pose a clip starts, with whom and at which object (`Scene`).
//! Nothing here knows a pet or a clip by name. A pet without the clip, the pose or the partner never starts a scene.
use super::*;
use crate::pack::Scene;

/// How long the pet that invites waits for the other one to get into the pose.
const WAIT_MS: i64 = 5000;
/// A drawn object only fits when pet and object have about the same size setting.
const FIT: f32 = 0.12;
/// A scene for two starts when the guest is closer than this.
const GUEST_FAR: f32 = 420.0;

/// Something a pet asks of another one. `update_all` delivers it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Invite {
    pub guest: String,
    /// Where the guest has to be, and the way it looks.
    pub x: f32,
    pub facing: Facing,
}

impl Cat {
    /// Scenes on or off (settings).
    pub fn set_scenes(&mut self, on: bool) {
        self.feat_scenes = on;
    }

    pub(super) fn scene_of(&self, clip: &str) -> Option<&Scene> {
        self.pack.get(clip).and_then(|c| c.scene.as_ref())
    }

    /// Plays this scene next, if it is possible at all (tests, test menu). `name` has no side.
    pub fn request_scene(&mut self, name: &str) {
        self.scene_wish = Some(name.to_string());
        self.request_action("scene");
    }

    /// Hidden because the drawing of the partner shows this pet too.
    pub fn is_hidden(&self) -> bool {
        matches!(self.state, State::Hidden { .. })
    }

    /// In a scene for two right now, with this guest.
    pub fn scene_guest(&self) -> Option<&str> {
        self.scene_of(&self.clip).and_then(|s| s.guest.as_ref()).map(|g| g.pet.as_str())
    }

    /// Two frames that melt into each other: (frame before, how far 0..1). Only clips with `fade`.
    pub fn fade(&self) -> Option<(u32, f32)> {
        let fade = self.scene_of(&self.clip)?.fade.max(1);
        let (frame, since) = self.player.frame_since();
        (frame > 0 && since < fade as u64).then(|| (frame - 1, since as f32 / fade as f32))
    }

    /// The bridge into the first frame of a scene and back.
    fn bridge(&self, from: &(String, u32), side: &str, reverse: bool) -> Vec<Step> {
        let part = |clip: String, frames: u32| Step::Part { clip, frames, reverse };
        let mut out = Vec::new();
        match from.0.as_str() {
            // Seen from the front or already sitting sideways: the turn is added by the caller.
            "sit_breath" | "turn" => {}
            // Curled up: lie down, then curl up.
            "sleep" => {
                out.push(part(format!("lie_{side}"), u32::MAX));
                out.push(part(format!("sleepin_{side}"), u32::MAX));
            }
            clip => out.push(part(format!("{clip}_{side}"), from.1)),
        }
        if reverse {
            out.reverse();
        }
        out
    }

    fn has_bridge(&self, from: &(String, u32), side: &str) -> bool {
        self.pack.has(&format!("turn_{side}"))
            && self.bridge(from, side, false).iter().all(|s| matches!(s, Step::Part { clip, .. } if self.pack.has(clip)))
    }

    /// Scenes that can start now: (clip, weight). The clip name carries the side.
    fn scenes_now(&self, lo: f32, hi: f32, side_only: bool) -> Vec<(String, f32)> {
        if !self.feat_scenes || self.asleep || self.is_airborne() {
            return Vec::new();
        }
        let k = self.size_ratio.max(0.1);
        let mut out: Vec<(String, f32)> = Vec::new();
        for (name, clip) in &self.pack.clips {
            let Some(s) = &clip.scene else { continue };
            let root = name.strip_suffix("_right").or(name.strip_suffix("_left")).unwrap_or(name);
            let wished = self.scene_wish.as_deref() == Some(root);
            if (s.weight <= 0.0 && !wished) || s.object.is_some() || (self.scene_wish.is_some() && !wished) {
                continue;
            }
            let side = if name.ends_with("_left") { "left" } else { "right" };
            if clip.facing != Facing::None && side_only && side != super::side(self.facing) {
                continue;
            }
            let half = clip.frame_w as f32 * k / 2.0;
            if s.guest.is_none() && (self.x - half < lo - 60.0 || self.x + half > hi + 60.0) || !self.has_bridge(&s.from, side) {
                continue;
            }
            if let Some(g) = &s.guest {
                if !self.feat_pair || self.guest_place(g.dx, &g.pet, side, lo, hi).is_none() {
                    continue;
                }
            } else if !self.clear_of(self.x, half.max(40.0)) {
                continue; // a wide drawing over another pet
            }
            out.push((name.clone(), s.weight.max(0.01)));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0)); // the map has no order, the random choice needs one
        out
    }

    pub(super) fn scene_weight(&self, lo: f32, hi: f32, side_only: bool) -> f32 {
        self.scenes_now(lo, hi, side_only).iter().map(|s| s.1).sum()
    }

    /// Where this pet walks for a scene with `guest`, who stays where it is.
    fn guest_place(&self, dx: f32, guest: &str, side: &str, lo: f32, hi: f32) -> Option<f32> {
        let (gx, free, size) = self.guests.iter().find(|g| g.0 == guest).map(|g| (g.1, g.2, g.3))?;
        let free = free && (size / self.size_ratio.max(0.1) - 1.0).abs() <= FIT; // one drawing has one scale
        let d = if side == "left" { -dx } else { dx };
        let place = gx - d * self.size_ratio.max(0.1);
        (free && place >= lo && place <= hi && (gx - self.x).abs() < GUEST_FAR).then_some(place)
    }

    /// The steps of the chosen scene. None: nothing fits any more.
    pub(super) fn scene_steps(&mut self, lo: f32, hi: f32, side_only: bool, steps: &mut Vec<Step>) -> Option<()> {
        let list = self.scenes_now(lo, hi, side_only);
        self.scene_wish = None;
        let mut pick = self.rng.next_f32() * list.iter().map(|s| s.1).sum::<f32>();
        let name = list
            .iter()
            .find(|s| {
                pick -= s.1;
                pick <= 0.0
            })
            .or(list.last())?
            .0
            .clone();
        let clip = self.pack.get(&name)?;
        let (scene, front) = (clip.scene.clone()?, clip.facing == Facing::None);
        let side = if front { super::side(self.facing) } else if name.ends_with("_left") { "left" } else { "right" };
        let facing = if side == "left" { Facing::Left } else { Facing::Right };
        let turn = format!("turn_{side}");
        let play = |clip: &str, reverse: bool| Step::Play { clip: clip.to_string(), reverse, hold: false };
        self.turn_to(facing, steps);
        if front {
            if self.pose == Pose::Side {
                steps.push(play(&turn, true));
            }
        } else if self.pose == Pose::Front {
            steps.push(play(&turn, false));
        }
        if let Some(g) = &scene.guest {
            let place = self.guest_place(g.dx, &g.pet, side, lo, hi)?;
            let stand = format!("stand_{side}");
            if (place - self.x).abs() > 3.0 {
                // Walks there first, whatever way that is, and turns to the guest afterwards.
                let way = if place > self.x { Facing::Right } else { Facing::Left };
                if way != facing || !self.can_walk_to(place - self.x, way) {
                    return None;
                }
                steps.push(play(&stand, false));
                steps.push(Step::WalkTo { target: place, run: false });
                steps.push(play(&stand, true));
            }
            steps.extend(self.bridge(&scene.from, side, false));
            steps.push(Step::Invite(Invite { guest: g.pet.clone(), x: place + g.dx * self.size_ratio.max(0.1) * if side == "left" { -1.0 } else { 1.0 }, facing }));
        } else {
            steps.extend(self.bridge(&scene.from, side, false));
        }
        for _ in 0..self.rng.range_u32(scene.repeat[0].max(1), scene.repeat[1].max(1)) {
            steps.push(play(&name, false));
        }
        steps.extend(self.bridge(&scene.from, side, true));
        if front {
            steps.push(play(&turn, false));
        }
        self.pose = Pose::Side;
        Some(())
    }

    // ---- The box -------------------------------------------------------------------------------------------------

    /// The drawn way into and out of an object: the clip, and where the pet stands for it.
    pub(super) fn drawn_way(&self, root: &str, o: &ObjInfo, lo: f32, hi: f32) -> Option<(String, f32)> {
        let name = self.clip_for(root, side(self.facing));
        let own = self.scene_of(&name)?.object.as_ref()?;
        let size = o.half_w * 2.0 / crate::objeler::def(&o.id)?.frame_w as f32;
        let dir = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let place = o.x - dir * own.dx * size;
        (self.feat_scenes && own.role == "box" && (self.size_ratio / size.max(0.1) - 1.0).abs() <= FIT && place >= lo && place <= hi)
            .then_some((name, place))
    }

    /// Steps for an object the pet can climb into with drawn clips. Empty: the pet hops, as before.
    pub(super) fn box_steps(&mut self, o: &ObjInfo, lo: f32, hi: f32) -> Vec<Step> {
        let s = side(self.facing);
        let (stand, turn) = (self.clip_for("stand", s), self.clip_for("turn", s));
        let Some((climb, place)) = self.drawn_way("boxin", o, lo, hi) else { return Vec::new() };
        let way = if place > self.x { Facing::Right } else { Facing::Left };
        if (place - self.x).abs() > 3.0 && (way != self.facing || !self.can_walk_to(place - self.x, way)) {
            return Vec::new();
        }
        let play = |clip: &str, reverse: bool| Step::Play { clip: clip.to_string(), reverse, hold: false };
        let mut out = vec![play(&stand, false), Step::WalkTo { target: place, run: false }, play(&climb, false), Step::InBox(o.id.clone())];
        out.push(Step::Sleep { clip: "sit_breath".into(), ms: self.rng.range_u32(BOX_SIT_MS.0, BOX_SIT_MS.1) as i64 / 2 });
        if self.scene_of("boxpeek").is_some() && self.rng.next_f32() < 0.8 {
            out.push(Step::OnBox(o.id.clone()));
            out.push(play("boxpeek", false));
            out.push(Step::InBox(o.id.clone()));
            out.push(Step::Sleep { clip: "sit_breath".into(), ms: self.rng.range_u32(BOX_SIT_MS.0, BOX_SIT_MS.1) as i64 / 3 });
        }
        match self.drawn_way("boxout", o, lo, hi) {
            Some((leave, at)) => {
                out.push(Step::OutOfBox(o.id.clone(), at));
                out.push(play(&leave, false));
                out.push(play(&stand, true));
            }
            None => {
                out.push(play(&turn, false));
                out.push(Step::Leave);
            }
        }
        out
    }

    /// Sits in the box (`Some`) or is drawn in front of it on the floor (`None`).
    pub(super) fn put_in_box(&mut self, id: &str, inside: bool) -> bool {
        let Some((x, seat)) = self.objects.iter().find(|o| o.id == id && o.on_ground()).and_then(|o| o.giris.map(|g| (o.x, g.1))) else {
            return false;
        };
        self.x = x;
        self.lift = if inside { seat } else { 0.0 };
        self.lift_v = 0.0;
        self.inside = inside.then(|| id.to_string());
        true
    }

    /// A scene clip is cut short (stroked, object gone): the pet goes back through the bridge it came in by.
    /// Returns false if no scene is playing.
    pub(super) fn leave_scene(&mut self) -> bool {
        let Some(scene) = self.scene_of(&self.clip).cloned() else { return false };
        let s = side(self.facing);
        self.queue.clear();
        let back = self.bridge(&scene.from, s, true);
        self.queue.extend(back);
        self.pose = if scene.from.0 == "sit_breath" { Pose::Front } else { Pose::Side };
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        true
    }

    // ---- Two pets ------------------------------------------------------------------------------------------------

    /// Free to be a guest: awake, sitting, nothing planned.
    pub(super) fn free_guest(&self) -> bool {
        self.active
            && self.feat_scenes
            && self.feat_pair
            && !self.asleep
            && !self.force_sleep
            && self.annoyed_ms <= 0
            && self.inside.is_none()
            && self.lift < 0.5
            && self.size_ratio > 0.0
            && matches!(self.state, State::Sit { .. })
    }

    /// Who else is there: (name, place, free, size). `update_all` tells it on every tick.
    pub(super) fn set_guests(&mut self, g: Vec<(String, f32, bool, f32)>) {
        self.guests = g;
    }

    /// The guest gets into the first pose of the scene and then vanishes into the drawing of `host`.
    pub(super) fn accept(&mut self, host: &str, inv: &Invite, from: &(String, u32)) -> bool {
        let s = side(inv.facing);
        if !self.free_guest() || (self.x - inv.x).abs() > 8.0 || !self.has_bridge(from, s) {
            return false;
        }
        self.facing = inv.facing;
        self.queue.clear();
        self.queue.push_back(Step::Play { clip: format!("turn_{s}"), reverse: false, hold: false });
        self.pose = Pose::Side;
        let there = self.bridge(from, s, false);
        self.queue.extend(there);
        self.queue.push_back(Step::Vanish { host: host.to_string(), from: from.clone() });
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        true
    }

    /// The drawing for two is over (or was cut short): the guest is back at its own place.
    pub(super) fn reappear(&mut self) {
        let State::Hidden { from, .. } = &self.state else { return };
        let from = from.clone();
        self.queue.clear();
        let back = self.bridge(&from, side(self.facing), true);
        self.queue.extend(back);
        self.pose = Pose::Side;
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }
}

/// Scenes for two: carries invitations over, starts the drawing when both are ready, ends it when one is gone.
pub(super) fn link(cats: &mut [Cat]) {
    // A guest that is expected stays seated until the host is there.
    for i in (0..cats.len()).filter(|i| cats[*i].active).collect::<Vec<_>>() {
        let Some(name) = cats[i].queue.iter().find_map(|s| match s {
            Step::Invite(inv) => Some(inv.guest.clone()),
            _ => None,
        }) else {
            continue;
        };
        if let Some(State::Sit { idle_left_ms, .. }) = cats.iter_mut().find(|c| c.name == name).map(|c| &mut c.state) {
            *idle_left_ms = (*idle_left_ms).max(1500);
        }
    }
    // The drawing shows the guest: it ends when the guest is somewhere else (switched off, picked for something else).
    for i in 0..cats.len() {
        let Some(name) = cats[i].scene_guest().map(str::to_string) else { continue };
        let host = &cats[i].name;
        if cats[i].active && !cats.iter().any(|c| c.active && c.name == name && matches!(&c.state, State::Hidden { host: h, .. } if h == host)) {
            cats[i].leave_scene();
        }
    }
    for i in 0..cats.len() {
        let Some(inv) = cats[i].invite.clone() else { continue };
        let State::Waiting { left_ms } = cats[i].state else {
            cats[i].invite = None;
            continue;
        };
        let from = cats[i].queue.iter().find_map(|s| match s {
            Step::Play { clip, .. } => cats[i].scene_of(clip).and_then(|s| s.guest.as_ref()).map(|g| g.from.clone()),
            _ => None,
        });
        let host = cats[i].name.clone();
        let guest = cats.iter().position(|c| c.active && c.name == inv.guest);
        let (Some(from), Some(j)) = (from, guest) else {
            cats[i].give_up_waiting();
            continue;
        };
        let hidden = matches!(&cats[j].state, State::Hidden { host: h, .. } if *h == host);
        let coming = cats[j].queue.iter().any(|s| matches!(s, Step::Vanish { host: h, .. } if *h == host));
        if hidden {
            cats[i].invite = None;
            cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        } else if left_ms <= 0 || (!coming && !cats[j].accept(&host, &inv, &from)) {
            cats[i].give_up_waiting();
        }
    }
    for j in 0..cats.len() {
        let State::Hidden { host, .. } = &cats[j].state else { continue };
        let playing = cats.iter().any(|c| {
            c.active && c.name == *host && !c.is_carried() && c.scene_guest() == Some(cats[j].name.as_str()) || c.active && c.name == *host && c.scene_soon(&cats[j].name)
        });
        if !playing {
            cats[j].reappear();
        }
    }
}

impl Cat {
    /// The clip for two is the very next thing this pet does.
    fn scene_soon(&self, guest: &str) -> bool {
        matches!(self.state, State::OneShot { left_ms: 0, .. })
            && matches!(self.queue.front(), Some(Step::Play { clip, .. }) if self.scene_of(clip).and_then(|s| s.guest.as_ref()).is_some_and(|g| g.pet == guest))
    }

    /// Nobody comes: the drawing for two is skipped, the bridge back stays.
    fn give_up_waiting(&mut self) {
        self.invite = None;
        while let Some(Step::Play { clip, .. }) = self.queue.front() {
            if self.scene_of(clip).is_none() {
                break;
            }
            self.queue.pop_front();
        }
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }

    pub(super) fn start_waiting(&mut self, inv: Invite) {
        self.invite = Some(inv);
        self.state = State::Waiting { left_ms: WAIT_MS };
    }
}

/// How far outside the screen a pet starts, and the pause between two arrivals.
const OUTSIDE: f32 = 140.0;
const ARRIVAL_GAP_MS: i64 = 1100;

impl Cat {
    /// The app has just started: this pet comes in from the nearer edge, each in its own way (flying, running, walking).
    /// `slot`: its turn. Its place stays the one it had.
    pub fn arrive(&mut self, slot: usize) {
        self.arriving = Some(slot as i64 * ARRIVAL_GAP_MS + 1);
    }

    /// Wider bounds as long as the pet is still outside. Starts the way in when its turn has come.
    pub(super) fn arrival(&mut self, dt: i64, lo: f32, hi: f32) -> (f32, f32) {
        let Some(wait) = self.arriving else { return (lo, hi) };
        if !self.feat_scenes || hi - lo < 200.0 || self.force_sleep {
            self.arriving = None;
            return (lo, hi);
        }
        if wait > 0 {
            self.arriving = Some((wait - dt).max(0));
            if wait > dt {
                return (lo, hi);
            }
            let home = self.x.clamp(lo, hi);
            // Nothing to come in with (a pack may hold a single sitting clip): it is simply there.
            let s = side(if home - lo <= hi - home { Facing::Right } else { Facing::Left });
            if !["walk", "run"].iter().any(|c| self.pack.has(&format!("{c}_{s}"))) {
                self.arriving = None;
                return (lo, hi);
            }
            let from_left = home - lo <= hi - home;
            self.x = if from_left { lo - OUTSIDE } else { hi + OUTSIDE };
            self.facing = if from_left { Facing::Right } else { Facing::Left };
            self.pose = Pose::Side;
            self.queue.clear();
            let s = side(self.facing);
            let stand = Step::Play { clip: format!("stand_{s}"), reverse: true, hold: false };
            let runs = self.pack.has(&format!("run_{s}")) && self.params.w_run >= self.params.w_walk * 0.5;
            if self.can_fly_side(s) && self.max_alt > 60.0 {
                self.alt = self.max_alt * 0.8;
                self.queue.push_back(Step::Cruise { target: home, alt: self.alt, land: true });
                self.queue.push_back(Step::Land);
            } else {
                self.queue.push_back(Step::Walk { target: home, run: runs });
                self.queue.push_back(stand);
            }
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        } else if (lo..=hi).contains(&self.x) || self.is_carried() {
            self.arriving = None;
            return (lo, hi);
        }
        (lo - OUTSIDE, hi + OUTSIDE)
    }

    /// Its turn has not come yet: nothing to see.
    pub(super) fn not_here_yet(&self) -> bool {
        self.arriving.is_some_and(|w| w > 0)
    }
}
