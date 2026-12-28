//! Drawn scenes: the pack says from which pose a clip starts, with whom and at which object (`Scene`).
//! Nothing here knows a pet or a clip by name. A pet without the clip, the pose or the partner never starts a scene.
use super::*;
use crate::pack::Scene;

/// How long the pet that invites waits for the other one to get into the pose.
const WAIT_MS: i64 = 22_000;
/// A drawn object only fits when pet and object have about the same size setting.
const FIT: f32 = 0.12;
/// A scene for two starts when the guest is closer than this.
const GUEST_FAR: f32 = 420.0;

/// Pets in one drawing may differ a little more: a dog of 2.5x plays with cats of 3x.
const FIT_PETS: f32 = 0.21;

/// One drawing has one scale.
pub(super) fn same_size(a: f32, b: f32) -> bool {
    (a / b.max(0.1) - 1.0).abs() <= FIT_PETS
}

/// Beside a box (`Cat::box_way`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BoxWay {
    pub at: f32,
    pub facing: Facing,
    pub drawn: bool,
}

/// Something a pet asks of another one. `update_all` delivers it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Invite {
    pub guest: String,
    /// Where the guest has to be, and the way it looks.
    pub x: f32,
    pub facing: Facing,
}

/// How far away the first guest may sit. For a friend that has just come down the way may be longer.
fn reach(s: &Scene) -> f32 {
    if s.role.as_deref() == Some("welcome") { ride::WELCOME_FAR } else { GUEST_FAR }
}

/// What a pet knows about another one.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Other {
    pub name: String,
    pub x: f32,
    /// Sits and has nothing to do: can be a guest.
    pub free: bool,
    pub size: f32,
    /// Could start a fire pass right now.
    pub burns: bool,
    /// Part of a scene with several pets right now.
    pub stage: bool,
    /// Could be shot at with a toy rocket.
    pub target: bool,
    /// Asleep and warm on a cold night.
    pub warm: bool,
}

/// Two pictures cover nearly the same place, so that one can melt into the other. Any other pair would show the pet twice.
pub(super) fn alike((a, i): (&crate::pack::Clip, u32), (b, j): (&crate::pack::Clip, u32), least: f32) -> bool {
    let on = |c: &crate::pack::Clip, f: u32, x: i32, up: i32| {
        let (x, y) = (x + c.frame_w as i32 / 2, c.ground_y as i32 - up);
        x >= 0 && y >= 0 && x < c.frame_w as i32 && y < c.frame_h as i32 && c.pixel(f, x as u32, y as u32)[3] > 30
    };
    let (half, high) = (a.frame_w.max(b.frame_w) as i32 / 2, a.ground_y.max(b.ground_y) as i32);
    let (mut both, mut any) = (0u32, 0u32);
    for up in (-3..=high).step_by(4) {
        for x in (-half..=half).step_by(4) {
            let (p, q) = (on(a, i, x, up), on(b, j, x, up));
            both += (p && q) as u32;
            any += (p || q) as u32;
        }
    }
    both as f32 >= any as f32 * least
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
    pub(super) fn host(&self) -> Option<&str> {
        if let State::Hidden { host, .. } = &self.state { Some(host) } else { None }
    }

    pub fn is_hidden(&self) -> bool {
        matches!(self.state, State::Hidden { gone: true, .. })
    }

    /// Ready for a scene of another pet, or already part of its drawing.
    pub(super) fn is_guest(&self) -> bool {
        matches!(self.state, State::Hidden { .. })
    }

    /// Who else is in the drawing that is on the screen right now.
    pub fn scene_guests(&self) -> Vec<String> {
        self.scene_of(&self.clip).map(|s| s.guests.iter().map(|g| g.pet.clone()).collect()).unwrap_or_default()
    }

    /// Two frames that melt into each other: (frame before, how far 0..1). Only clips with `fade`.
    pub fn fade(&self) -> Option<(u32, f32)> {
        let fade = self.scene_of(&self.clip)?.fade.max(1);
        let (frame, since) = self.player.frame_since();
        let c = self.current_clip()?;
        (frame > 0 && since < fade as u64 && alike((c, frame - 1), (c, frame), ALIKE)).then(|| (frame - 1, since as f32 / fade as f32))
    }

    /// The bridge into the first frame of a scene and back.
    pub(super) fn bridge(&self, from: &(String, u32), side: &str, reverse: bool) -> Vec<Step> {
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
            if s.role.as_deref() == Some("honk") && !wished && self.quiet_here() {
                continue;
            }
            let edge = s.object.as_ref().filter(|o| o.role == "edge");
            if s.role.as_deref() == Some("balloon") {
                continue; // `voyage.rs` begins it
            }
            if (s.weight <= 0.0 && !wished) || s.object.is_some() && edge.is_none() && s.ball.is_empty() || (self.scene_wish.is_some() && !wished) {
                continue;
            }
            let side = if name.ends_with("_left") { "left" } else { "right" };
            if clip.facing != Facing::None && side_only && side != super::side(self.facing) {
                continue;
            }
            let half = clip.frame_w as f32 * k / 2.0;
            let alone = s.guests.is_empty();
            if let Some(o) = edge {
                if self.edge_place(o.dx, side, lo, hi).is_some() && self.has_bridge(&s.from, side) {
                    out.push((name.clone(), s.weight.max(0.01)));
                }
                continue;
            }
            if let Some(o) = s.object.as_ref().filter(|_| !s.ball.is_empty()) {
                if !self.stage_taken() && self.ball_place(o.dx, side, lo, hi).is_some() && self.has_bridge(&s.from, side) {
                    out.push((name.clone(), s.weight.max(0.01)));
                }
                continue;
            }
            if alone && (self.x - half < lo - 60.0 || self.x + half > hi + 60.0) || !self.has_bridge(&s.from, side) {
                continue;
            }
            if alone && !self.clear_of(self.x, half.max(40.0)) {
                continue; // a wide drawing over another pet
            }
            if !alone && (!self.feat_pair || self.stage_taken() || self.scene_place(&s.guests, reach(s), side, lo, hi).is_none()) {
                continue;
            }
            let run = self.scene_run(name) * if side == "left" { -1.0 } else { 1.0 };
            if run != 0.0 {
                let from = if alone { Some(self.x) } else { self.scene_place(&s.guests, reach(s), side, lo, hi) };
                if !from.is_some_and(|x| (lo..=hi).contains(&(x + run))) {
                    continue;
                }
            }
            if s.role.as_deref() == Some("ride") && !self.scene_place(&s.guests, reach(s), side, lo, hi).is_some_and(|x| self.can_ride(side, x, lo, hi)) {
                continue;
            }
            out.push((name.clone(), s.weight.max(0.01)));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0)); // the map has no order, the random choice needs one
        out
    }

    pub(super) fn scene_weight(&self, lo: f32, hi: f32, side_only: bool) -> f32 {
        self.scenes_now(lo, hi, side_only).iter().map(|s| s.1).sum()
    }

    /// Where it stands to stretch up the edge of the screen. `reach`: from the pet to the wall in the drawing.
    fn edge_place(&self, reach: f32, side: &str, lo: f32, hi: f32) -> Option<f32> {
        if self.floor.is_some() {
            return None; // the end of a window is no wall
        }
        let back = (reach * self.size_ratio - INSIDE).max(0.0);
        let at = if side == "left" { lo + back } else { hi - back };
        let way = if side == "left" { Facing::Left } else { Facing::Right };
        let there = (at - self.x).abs() <= 3.0;
        // Nearer to the edge than the drawing it would have to walk backwards.
        if !there && (at > self.x) != (side == "right") {
            return None;
        }
        ((self.size_ratio - 1.0).abs() <= FIT && (at - self.x).abs() < 600.0 && self.clear_of(at, 60.0) && (there || self.can_walk_to(at - self.x, way))).then_some(at)
    }

    /// The drawing moves over the floor this fast now. It stands in its first and in its last picture.
    pub(super) fn gliding(&self) -> Option<f32> {
        let c = self.pack.get(&self.clip)?;
        let v = c.scene.as_ref()?.speed;
        let f = self.player.frame();
        // Pushed once, it slides more and more slowly.
        let left = if c.scene.as_ref()?.role.as_deref() == Some("boxslide") { 1.9 * (1.0 - f as f32 / c.frame_count as f32) } else { 1.0 };
        (v != 0.0 && f > 0 && f + 1 < c.frame_count).then_some(v * left)
    }

    /// How far the drawing moves over the floor while it plays.
    fn scene_run(&self, clip: &str) -> f32 {
        self.pack.get(clip).map_or(0.0, |c| c.scene.as_ref().map_or(0.0, |s| s.speed) * c.total_ms() as f32 / 1000.0 * self.size_ratio.max(0.1))
    }

    /// Where this pet walks for a scene. The first guest stays where it is, the others come to their places. If this pet
    /// already stands too close, it stays and the first guest makes room.
    fn scene_place(&self, guests: &[crate::pack::Guest], far: f32, side: &str, lo: f32, hi: f32) -> Option<f32> {
        let k = self.size_ratio.max(0.1);
        let d = if side == "left" { -k } else { k };
        let first = guests.first()?;
        let n = self.others.iter().find(|n| n.name == first.pet)?;
        // It has to come the way it looks in the drawing.
        let comes = |p: f32| (p - self.x).abs() <= 3.0 || (p - self.x) * d > 0.0 && self.can_walk_to(p - self.x, if d > 0.0 { Facing::Right } else { Facing::Left });
        // Both have come to rest a few pixels beside their places.
        let (from, to) = (lo - 3.0, hi + 3.0);
        let fits = |p: f32| {
            p >= from
                && p <= to
                && guests.iter().all(|g| {
                    let at = p + g.dx * d;
                    // One drawing has one scale.
                    self.others.iter().any(|n| {
                        n.name == g.pet && n.free && same_size(n.size, k) && (n.x - self.x).abs() <= far * self.roam && (n.x - at).abs() <= GUEST_FAR * self.roam && at >= from && at <= to
                    })
                })
        };
        let there = n.x - first.dx * d;
        if comes(there) {
            return fits(there).then_some(there.clamp(lo, hi));
        }
        let on_that_side = (n.x - self.x) * first.dx * d > 0.0;
        (on_that_side && fits(self.x)).then_some(self.x)
    }

    /// Where everybody has to be for this scene, with the shortest ways: the host first, then the guests.
    pub(super) fn scene_plan(&self, root: &str, cats: &[Cat], lo: f32, hi: f32) -> Option<Vec<(String, f32)>> {
        let k = self.size_ratio.max(0.1);
        let at = |name: &str| cats.iter().find(|c| c.name == name).map(|c| c.x);
        let mut best: Option<(f32, Vec<(String, f32)>)> = None;
        for end in ["_right", "_left", ""] {
            let Some(s) = self.scene_of(&format!("{root}{end}")) else { continue };
            let d = if end == "_left" { -k } else { k };
            let cast: Vec<(&str, f32)> = std::iter::once((self.name.as_str(), 0.0)).chain(s.guests.iter().map(|g| (g.pet.as_str(), g.dx * d))).collect();
            let (mut from, mut to) = cast.iter().fold((lo, hi), |r, c| (r.0.max(lo - c.1), r.1.min(hi - c.1)));
            if s.guests.is_empty() {
                // A wide drawing stays on the screen.
                let half = self.pack.get(&format!("{root}{end}")).map_or(0.0, |c| c.frame_w as f32 * k / 2.0) - 60.0;
                (from, to) = (from.max(lo + half), to.min(hi - half));
            }
            if s.role.as_deref() == Some("ride") {
                if d < 0.0 { from = from.max(lo + self.ride_room(lo, hi)) } else { to = to.min(hi - self.ride_room(lo, hi)) }
            }
            let run = self.scene_run(&format!("{root}{end}"));
            if d < 0.0 { from = from.max(lo + run) } else { to = to.min(hi - run) }
            let steps = ((to - from) / 20.0).floor();
            if steps < 0.0 {
                continue;
            }
            // Places somebody already has are tried first, so that nobody walks without need.
            let tries = cast.iter().filter_map(|c| Some(at(c.0)? - c.1)).chain((0..=steps as i32).map(|i| from + 20.0 * i as f32));
            for p in tries.filter(|p| (from..=to).contains(p)) {
                let way: f32 = cast.iter().filter_map(|c| Some((at(c.0)? - p - c.1).abs())).sum();
                // Better not in front of somebody who is not in it.
                let (a, b) = cast.iter().fold((p, p), |r, c| (r.0.min(p + c.1), r.1.max(p + c.1)));
                let in_the_way = cats.iter().filter(|c| c.active && !cast.iter().any(|m| m.0 == c.name) && (a - 60.0 * k..=b + 60.0 * k).contains(&c.x)).count();
                let cost = way + 500.0 * in_the_way as f32;
                if best.as_ref().is_none_or(|b| cost < b.0) {
                    best = Some((cost, cast.iter().map(|c| (c.0.to_string(), p + c.1)).collect()));
                }
            }
        }
        best.map(|b| b.1)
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
        // Seen from the front with a guest: the guest sits on the right of the drawing.
        let shared_front = front && !scene.guests.is_empty();
        let side = if front && !shared_front { super::side(self.facing) } else if name.ends_with("_left") { "left" } else { "right" };
        let facing = if side == "left" { Facing::Left } else { Facing::Right };
        let turn = format!("turn_{side}");
        let play = |clip: &str, reverse: bool| Step::Play { clip: clip.to_string(), reverse, hold: false };
        self.turn_to(facing, steps);
        let was_front = self.pose == Pose::Front;
        if front {
            if !was_front && !shared_front {
                steps.push(play(&turn, true));
            }
        } else if self.pose == Pose::Front {
            steps.push(play(&turn, false));
        }
        if !scene.guests.is_empty() {
            let place = self.scene_place(&scene.guests, reach(&scene), side, lo, hi)?;
            let stand = format!("stand_{side}");
            let far = (place - self.x).abs() > 3.0;
            if shared_front && far && was_front {
                steps.push(play(&turn, false));
            }
            if far {
                let way = if place > self.x { Facing::Right } else { Facing::Left };
                if way != facing || !self.can_walk_to(place - self.x, way) {
                    return None;
                }
                steps.push(play(&stand, false));
                steps.push(Step::WalkTo { target: place, run: self.is_far(place) });
                steps.push(play(&stand, true));
            }
            if shared_front && (far || !was_front) {
                steps.push(play(&turn, true));
            }
            steps.extend(self.bridge(&scene.from, side, false));
            let d = self.size_ratio.max(0.1) * if side == "left" { -1.0 } else { 1.0 };
            for g in &scene.guests {
                let facing = match (g.faces, facing) {
                    (true, Facing::Right) => Facing::Left,
                    (true, _) => Facing::Right,
                    (false, f) => f,
                };
                steps.push(Step::Invite(Invite { guest: g.pet.clone(), x: place + g.dx * d, facing }));
            }
        } else {
            let mut on_feet = false;
            if let Some(o) = &scene.object {
                let place = if scene.ball.is_empty() { self.edge_place(o.dx, side, lo, hi)? } else { self.ball_place(o.dx, side, lo, hi)? };
                if (place - self.x).abs() > 3.0 {
                    let stand = format!("stand_{side}");
                    steps.push(play(&stand, false));
                    steps.push(Step::WalkTo { target: place, run: self.is_far(place) });
                    // It stays on its feet for a drawing that starts standing.
                    on_feet = scene.from.0 == "stand";
                    if !on_feet {
                        steps.push(play(&stand, true));
                    }
                }
            }
            if !on_feet {
                steps.extend(self.bridge(&scene.from, side, false));
            }
        }
        for _ in 0..self.rng.range_u32(scene.repeat[0].max(1), scene.repeat[1].max(1)) {
            steps.push(play(&name, false));
        }
        if scene.role.as_deref() == Some("ride") {
            steps.push(Step::Ride);
            self.pose = Pose::Side;
            return Some(());
        }
        if let Some(o) = scene.object.as_ref().filter(|_| scene.role.as_deref() == Some("fetch")) {
            let place = self.ball_place(o.dx, side, lo, hi)?;
            steps.extend(self.carry_steps(place, side, lo, hi));
        }
        steps.extend(self.bridge(scene.to.as_ref().unwrap_or(&scene.from), side, true));
        if front {
            steps.push(play(&turn, false));
        }
        self.pose = if scene.to.as_ref().is_some_and(|t| t.0 == "sit_breath") { Pose::Front } else { Pose::Side };
        Some(())
    }

    // ---- The box -------------------------------------------------------------------------------------------------

    /// How the pet gets into a box: where it stands beside it, the way it looks, and whether the climb is drawn. It goes to a
    /// free side, over the rim, and never sits down in front of the box first. None: no room on either side.
    pub(super) fn box_way(&self, o: &ObjInfo, lo: f32, hi: f32) -> Option<BoxWay> {
        self.box_side(o, lo, hi, &|at| self.clear_of(at, STACK_GAP)).filter(|_| self.clear_of(o.x, STACK_GAP))
    }

    /// The screen has room for that, whoever sits there now.
    pub(super) fn box_has_room(&self, o: &ObjInfo, lo: f32, hi: f32) -> bool {
        self.box_side(o, lo, hi, &|_| true).is_some()
    }

    fn box_side(&self, o: &ObjInfo, lo: f32, hi: f32, clear: &dyn Fn(f32) -> bool) -> Option<BoxWay> {
        let near = if o.x >= self.x { [1.0f32, -1.0] } else { [-1.0, 1.0] };
        let free = |at: f32| (lo..=hi).contains(&at) && clear(at);
        let walks = |at: f32| self.can_walk_to(at - self.x, if at >= self.x { Facing::Right } else { Facing::Left });
        let look = |d: f32| if d < 0.0 { Facing::Left } else { Facing::Right };
        let drawn = near.into_iter().filter_map(|d| {
            let at = o.x - d * self.drawn_reach("boxin", o, look(d))?;
            Some(BoxWay { at, facing: look(d), drawn: true })
        });
        let leaps = near.into_iter().filter(|d| self.can_leap(look(*d))).map(|d| BoxWay { at: o.x - d * self.beside(o), facing: look(d), drawn: false });
        drawn.chain(leaps).find(|w| free(w.at) && walks(w.at))
    }

    /// How far from the middle of a box it stands to leap over the rim.
    fn beside(&self, o: &ObjInfo) -> f32 {
        o.half_w + self.sit_w() as f32 * 0.45 * self.size_ratio.max(0.1)
    }

    /// From the place of the pet to the middle of the box in the drawing. None: no such drawing, or it does not fit this box.
    fn drawn_reach(&self, root: &str, o: &ObjInfo, f: Facing) -> Option<f32> {
        let own = self.scene_of(&self.clip_for(root, side(f)))?.object.as_ref()?;
        let size = o.half_w * 2.0 / crate::objeler::def(&o.id)?.frame_w as f32;
        (self.feat_scenes && own.role == "box" && (self.size_ratio / size.max(0.1) - 1.0).abs() <= FIT).then_some(own.dx * size)
    }

    /// Steps into a box, from sitting sideways at any distance, and out of it again. `at`: from `box_way`.
    pub(super) fn box_steps(&mut self, o: &ObjInfo, at: f32, lo: f32, hi: f32) -> Vec<Step> {
        let f = self.facing;
        let s = side(f);
        let (stand, turn) = (self.clip_for("stand", s), self.clip_for("turn", s));
        let play = |clip: &str, reverse: bool| Step::Play { clip: clip.to_string(), reverse, hold: false };
        let drawn = self.drawn_reach("boxin", o, f).is_some_and(|r| ((at - o.x).abs() - r.abs()).abs() < 1.0);
        // It walks on until its nose is at the rim: there the drawing goes on with its hind feet, without a jump.
        let near = if drawn { NOSE_IN * self.size_ratio * if f == Facing::Left { -1.0 } else { 1.0 } } else { 0.0 };
        let mut out = vec![play(&stand, false)];
        if self.is_far(at) || !drawn {
            out.push(Step::WalkTo { target: at, run: self.is_far(at) });
        }
        if drawn {
            out.push(Step::WalkTo { target: at + near, run: false });
            out.extend([Step::From { clip: self.clip_for("boxin", s), frame: 1, x: at }, Step::InBox(o.id.clone())]);
        } else {
            out.extend(self.over_steps(f, o.x, true));
            out.extend([play(&stand, true), play(&turn, true)]);
        }
        let ms = self.rng.range_u32(BOX_SIT_MS.0, BOX_SIT_MS.1) as i64;
        let peeks = self.feat_scenes && self.scene_of("boxpeek").is_some();
        out.push(Step::Sleep { clip: "sit_breath".into(), ms: if peeks || drawn { ms / 2 } else { ms } });
        // The drawing in the box begins with a look to the right.
        let mut s = s;
        if peeks && !drawn && s == "left" && self.pack.has("about_left") && self.pack.has("about_right") {
            s = "right";
            out.extend([play("about_left", false), Step::Face(Facing::Right), play("about_right", true)]);
        }
        if peeks && (!drawn || self.rng.next_f32() < 0.8) {
            out.extend([Step::OnBox(o.id.clone()), play("boxpeek", false), Step::InBox(o.id.clone())]);
            out.push(Step::Sleep { clip: "sit_breath".into(), ms: ms / 3 });
        }
        let leave = self.drawn_reach("boxout", o, f).map(|r| o.x - r * if f == Facing::Left { -1.0 } else { 1.0 });
        match leave.filter(|at| drawn && (lo..=hi).contains(at)) {
            Some(at) => out.extend([Step::OutOfBox(o.id.clone(), at), play(&self.clip_for("boxout", s), false), play(&stand, true)]),
            None => out.extend([play(&self.clip_for("turn", s), false), Step::Leave]),
        }
        out
    }

    /// `leap_steps` over the rim of the thing it uses.
    pub(super) fn over_steps(&self, f: Facing, x: f32, into: bool) -> Vec<Step> {
        let mut out = self.leap_steps(f, x, 0.0, None);
        for s in out.iter_mut().filter(|s| matches!(s, Step::Leap { .. })) {
            *s = Step::Over { x, into };
        }
        out
    }

    /// `Step::Leave` in a box: it leaps out over the side with room, ahead of it if it can. False: it hops as before.
    pub(super) fn way_out(&mut self, lo: f32, hi: f32) -> bool {
        let Some(o) = self.inside.as_ref().and_then(|id| self.objects.iter().find(|o| o.id == *id && o.role == Role::Box)).cloned() else { return false };
        let ahead = if self.facing == Facing::Left { -1.0f32 } else { 1.0 };
        let look = |d: f32| if d < 0.0 { Facing::Left } else { Facing::Right };
        let ways: Vec<(f32, f32)> = [ahead, -ahead].into_iter().filter(|d| self.can_leap(look(*d))).map(|d| (d, o.x + d * self.beside(&o))).filter(|w| (lo..=hi).contains(&w.1)).collect();
        let Some(&(d, x)) = ways.iter().find(|w| self.clear_of(w.1, STACK_GAP)).or(ways.first()) else { return false };
        let f = look(d);
        let play = |c: &str, f: Facing, reverse: bool| Step::Play { clip: format!("{c}_{}", side(f)), reverse, hold: false };
        let mut steps = Vec::new();
        if f != self.facing {
            let (old, new) = (format!("_{}", side(self.facing)), format!("_{}", side(f)));
            steps.extend([play("turn", self.facing, true), Step::Face(f), play("turn", f, false)]);
            // What it does after that begins on the new side.
            for s in self.queue.iter_mut().take_while(|s| !matches!(s, Step::Face(_))) {
                if let Step::Play { clip, .. } | Step::Part { clip, .. } = s {
                    if let Some(root) = clip.strip_suffix(&old) {
                        *clip = format!("{root}{new}");
                    }
                }
            }
        }
        steps.push(play("stand", f, false));
        steps.extend(self.over_steps(f, x, false));
        steps.push(play("stand", f, true));
        steps.into_iter().rev().for_each(|s| self.queue.push_front(s));
        true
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
        if self.alt > 1.0 {
            self.queue.push_back(Step::FlyDown);
            self.pose = Pose::Side;
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
            return true;
        }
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

    /// Who else is there. `update_all` tells it on every tick.
    pub(super) fn set_others(&mut self, o: Vec<Other>) {
        self.others = o;
    }

    /// Plays a drawn scene now.
    pub(crate) fn performs(&self) -> bool {
        self.prank.is_some() || self.scene_of(&self.clip).is_some()
    }

    /// Takes part in something with others, or is on its way over the edge of the screen: nobody may pull it out.
    pub(super) fn on_stage(&self) -> bool {
        self.leaving
            || self.prank.is_some()
            || self.arriving.is_some()
            || self.perch.is_some()
            || matches!(self.state, State::Leap(_) | State::Aboard | State::Ride { .. } | State::Chute { .. } | State::Waiting { .. } | State::Hidden { .. } | State::Dash { .. } | State::Slide { .. } | State::Daring { .. })
            || self.scene_of(&self.clip).is_some_and(|s| !s.guests.is_empty())
    }

    /// One big scene at a time.
    pub(super) fn stage_taken(&self) -> bool {
        // Whoever is asked by hand does not wait for the show of others.
        !self.insist && self.others.iter().any(|o| o.stage)
    }

    /// The guest gets into the first pose of the scene and then vanishes into the drawing of `host`.
    pub(super) fn accept(&mut self, host: &str, inv: &Invite, g: &crate::pack::Guest) -> bool {
        let from = &g.from;
        let s = side(inv.facing);
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        let way = if inv.x > self.x { Facing::Right } else { Facing::Left };
        let far = (self.x - inv.x).abs() > 3.0;
        if !self.free_guest() || (self.x - inv.x).abs() > GUEST_FAR * self.roam || !self.has_bridge(from, s) || far && !self.pack.has(&format!("walk_{}", side(way))) {
            return false;
        }
        self.queue.clear();
        if far {
            let w = side(way);
            for (clip, reverse) in [("turn", false), ("stand", false)] {
                self.queue.push_back(play(format!("{clip}_{w}"), reverse));
            }
            self.queue.push_back(Step::WalkTo { target: inv.x, run: self.is_far(inv.x) });
            self.queue.push_back(play(format!("stand_{w}"), true));
            if way != inv.facing {
                self.queue.push_back(play(format!("turn_{w}"), true));
                self.queue.push_back(Step::Face(inv.facing));
            }
            self.facing = way;
        } else {
            self.facing = inv.facing;
        }
        // Some drawings show the guest from the front.
        let front = from.0 == "sit_breath";
        match (front, far) {
            (true, true) if way == inv.facing => self.queue.push_back(play(format!("turn_{s}"), true)),
            (true, _) => {}
            (false, true) if way == inv.facing => {}
            (false, _) => self.queue.push_back(play(format!("turn_{s}"), false)),
        }
        self.pose = if front { Pose::Front } else { Pose::Side };
        let there = self.bridge(from, s, false);
        self.queue.extend(there);
        if let Some([ahead, up]) = g.perch {
            let k = self.size_ratio.max(0.1);
            let x = inv.x + (ahead - g.dx) * if inv.facing == Facing::Left { -k } else { k };
            let up = self.leap_steps(inv.facing, x, up * k, Some(host.to_string()));
            self.queue.extend(up);
            self.queue.push_back(play(format!("stand_{s}"), true));
            // Up there it curls up, if that is how the drawing begins.
            if let Some(to) = g.to.as_ref().filter(|t| t.0 == "sleep") {
                let curl = self.bridge(to, s, false);
                self.queue.extend(curl);
            }
        }
        self.queue.push_back(Step::Vanish { host: host.to_string(), from: g.to.as_ref().unwrap_or(from).clone() });
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        true
    }

    /// The drawing for two is over (or was cut short): the guest is back at its own place.
    pub(super) fn reappear(&mut self) {
        let State::Hidden { from, .. } = &self.state else { return };
        let from = from.clone();
        if let Some((x, up, vx, face)) = self.aloft.take() {
            self.fall_from(x, up, vx, face);
            return;
        }
        self.queue.clear();
        if self.perch.is_some() {
            if from.0 == "sleep" {
                let up = self.bridge(&from, side(self.facing), true);
                self.queue.extend(up);
            }
            // It turns round up there and leaps down behind the one that carried it.
            let (o, d) = if self.facing == Facing::Left { (Facing::Right, 1.0) } else { (Facing::Left, -1.0) };
            let play = |clip: &str, f: Facing, reverse: bool| Step::Play { clip: format!("{clip}_{}", side(f)), reverse, hold: false };
            self.queue.extend([play("turn", self.facing, true), Step::Face(o), play("turn", o, false), play("stand", o, false)]);
            let down = self.leap_steps(o, self.x + d * 74.0 * self.size_ratio, 0.0, None);
            self.queue.extend(down);
            self.queue.extend([play("stand", o, true), play("turn", o, true)]);
            self.pose = Pose::Front;
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
            return;
        }
        let back = self.bridge(&from, side(self.facing), true);
        self.queue.extend(back);
        self.pose = if from.0 == "sit_breath" { Pose::Front } else { Pose::Side };
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }
}

/// Scenes with guests: carries invitations over, starts the drawing when everybody is ready, ends it when somebody is gone.
pub(super) fn link(cats: &mut [Cat]) {
    // A guest that is expected stays seated until the host is there.
    for i in (0..cats.len()).filter(|i| cats[*i].active).collect::<Vec<_>>() {
        for name in cats[i].invited() {
            if let Some(State::Sit { idle_left_ms, .. }) = cats.iter_mut().find(|c| c.name == name).map(|c| &mut c.state) {
                *idle_left_ms = (*idle_left_ms).max(1500);
            }
        }
    }
    // Whoever still has somebody on its back stands still.
    for i in (0..cats.len()).filter(|i| cats[*i].active && !cats[*i].is_guest()).collect::<Vec<_>>() {
        let Some(on) = cats[i].perch.clone() else { continue };
        if let Some(State::Sit { idle_left_ms, .. }) = cats.iter_mut().find(|c| c.name == on).map(|c| &mut c.state) {
            *idle_left_ms = (*idle_left_ms).max(800);
        }
    }
    let ready = |cats: &[Cat], host: &str, name: &str| {
        cats.iter().any(|c| c.active && c.name == name && matches!(&c.state, State::Hidden { host: h, .. } if h == host))
    };
    // The drawing shows the guests: it ends when one is somewhere else (switched off, picked for something else).
    for i in (0..cats.len()).filter(|i| cats[*i].active).collect::<Vec<_>>() {
        let host = cats[i].name.clone();
        if cats[i].scene_guests().iter().any(|g| !ready(cats, &host, g)) {
            cats[i].leave_scene();
        }
    }
    for i in 0..cats.len() {
        let Some(inv) = cats[i].invite.clone() else {
            if matches!(cats[i].state, State::Waiting { .. }) {
                cats[i].give_up_waiting();
            }
            continue;
        };
        let State::Waiting { left_ms } = cats[i].state else {
            cats[i].invite = None;
            continue;
        };
        let host = cats[i].name.clone();
        let spec = cats[i].queue.iter().find_map(|s| match s {
            Step::Play { clip, .. } => cats[i].scene_of(clip).and_then(|s| s.guests.iter().find(|g| g.pet == inv.guest)).cloned(),
            _ => None,
        });
        let guest = cats.iter().position(|c| c.active && c.name == inv.guest);
        let (Some(spec), Some(j)) = (spec, guest) else {
            cats[i].give_up_waiting();
            continue;
        };
        let coming = cats[j].queue.iter().any(|s| matches!(s, Step::Vanish { host: h, .. } if *h == host));
        if ready(cats, &host, &inv.guest) {
            cats[i].invite = None;
            cats[i].state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        } else if left_ms <= 0 || (!coming && !cats[j].accept(&host, &inv, &spec)) {
            cats[i].give_up_waiting();
        }
    }
    // A guest waits in its pose, is hidden while the drawing shows it, and goes on when the host is done.
    for j in (0..cats.len()).filter(|j| cats[*j].active).collect::<Vec<_>>() {
        let State::Hidden { host, .. } = &cats[j].state else { continue };
        let me = cats[j].name.clone();
        let host = cats.iter().find(|c| c.active && c.name == *host && !c.is_carried());
        let drawn = host.is_some_and(|h| h.scene_guests().contains(&me));
        let expected = host.is_some_and(|h| h.expects(&me));
        // Up in the air the guest is where the drawing shows it, whatever ends the ride.
        if drawn {
            let air = host.and_then(|h| h.aloft().map(|(x, up)| (x, up, h.fly_v, h.facing)));
            // Where the drawing leaves it.
            let at = host.and_then(|h| {
                let g = h.scene_of(&h.clip)?.guests.iter().find(|g| g.pet == me)?;
                let dx = g.perch.map(|p| p[0]).or(g.to_dx)?;
                Some(h.x + dx * h.size_ratio.max(0.1) * if h.facing == Facing::Left { -1.0 } else { 1.0 })
            });
            if let Some(x) = air.map(|a| a.0).or(at) {
                cats[j].x = x;
            }
            cats[j].aloft = air;
            // It comes out of the drawing in the pose that shows it last.
            let State::Hidden { from, .. } = &cats[j].state else { continue };
            let pose = format!("{}_{}", from.0, side(cats[j].facing));
            let last = (from.1.max(1) - 1).min(cats[j].pack.get(&pose).map_or(0, |c| c.frame_count - 1));
            if from.0 == "stand" && cats[j].perch.is_none() && cats[j].aloft.is_none() && cats[j].clip != pose && cats[j].pack.has(&pose) {
                cats[j].set_clip(&pose);
                cats[j].player.seek(last);
            }
        }
        if let State::Hidden { gone, .. } = &mut cats[j].state {
            *gone = drawn;
        }
        if !drawn && !expected {
            cats[j].reappear();
        }
    }
}

impl Cat {
    /// Pets this one is on its way to.
    fn invited(&self) -> Vec<String> {
        self.queue
            .iter()
            .filter_map(|s| match s {
                Step::Invite(inv) => Some(inv.guest.clone()),
                Step::Dare(name) => Some(name.clone()),
                _ => None,
            })
            .collect()
    }

    /// The drawing with this guest is still to come.
    fn expects(&self, guest: &str) -> bool {
        self.queue
            .iter()
            .any(|s| matches!(s, Step::Play { clip, .. } if self.scene_of(clip).is_some_and(|s| s.guests.iter().any(|g| g.pet == guest))))
    }

    /// Nobody comes: the drawing for two is skipped, the bridge back stays.
    pub(super) fn give_up_waiting(&mut self) {
        self.invite = None;
        // The ride has no bridge of its own back to the floor.
        let ride = self.queue.iter().any(|s| matches!(s, Step::Ride));
        let queue = std::mem::take(&mut self.queue);
        self.queue = queue
            .into_iter()
            .filter(|s| !matches!(s, Step::Invite(_) | Step::Ride) && !matches!(s, Step::Play { clip, .. } if self.scene_of(clip).is_some()))
            .collect();
        if ride {
            let back = self.bridge(&("stand".to_string(), 4), side(self.facing), true);
            self.queue.extend(back);
        }
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }

    pub(super) fn start_waiting(&mut self, inv: Invite) {
        self.invite = Some(inv);
        self.state = State::Waiting { left_ms: WAIT_MS };
    }
}

/// How far outside the screen a pet starts at least, and the pause between two arrivals.
/// The first picture of the climb into the box stands so much farther ahead than the walk (px).
const NOSE_IN: f32 = 34.0;
const OUTSIDE: f32 = 140.0;
/// The bounds end this far inside the screen.
/// Pictures inside one drawing melt into each other only if they cover so much of the same place; a pose of its own that goes
/// over into another one on the spot may differ more.
const ALIKE: f32 = 0.8;
pub(super) const ALIKE_POSE: f32 = 0.05;
const INSIDE: f32 = 56.0;
const ARRIVAL_GAP_MS: i64 = 1100;

impl Cat {
    /// The app has just started: this pet comes in from the nearer edge, each in its own way (flying, running, walking).
    /// `slot`: its turn. Its place stays the one it had.
    pub fn arrive(&mut self, slot: usize) {
        self.arriving = Some(slot as i64 * ARRIVAL_GAP_MS + 1);
    }

    /// Wider bounds as long as the pet is still outside. Starts the way in when its turn has come.
    pub(super) fn arrival(&mut self, dt: i64, lo: f32, hi: f32) -> (f32, f32) {
        let out = self.outside();
        if self.leaving {
            if matches!(self.state, State::Dash { .. }) {
                return (lo - out, hi + out);
            }
            // Something ended the run: it comes back in.
            (self.leaving, self.arriving) = (false, Some(0));
        }
        let Some(wait) = self.arriving else { return (lo, hi) };
        if !self.feat_scenes || hi - lo < 200.0 || self.force_sleep {
            self.arriving = None;
            return (lo, hi);
        }
        if wait > 0 {
            self.arriving = Some((wait - dt).max(0));
            if wait > dt {
                // Outside already (`Step::WaitOut`), it stays there.
                return if (lo..=hi).contains(&self.x) { (lo, hi) } else { (lo - out, hi + out) };
            }
            let home = self.x.clamp(lo, hi);
            // Nothing to come in with (a pack may hold a single sitting clip): it is simply there.
            let s = side(if home - lo <= hi - home { Facing::Right } else { Facing::Left });
            if !["walk", "run"].iter().any(|c| self.pack.has(&format!("{c}_{s}"))) {
                self.arriving = None;
                return (lo, hi);
            }
            let from_left = home - lo <= hi - home;
            self.x = if from_left { lo - out } else { hi + out };
            self.facing = if from_left { Facing::Right } else { Facing::Left };
            self.pose = Pose::Side;
            self.queue.clear();
            let s = side(self.facing);
            let stand = Step::Play { clip: format!("stand_{s}"), reverse: true, hold: false };
            let runs = self.pack.has(&format!("run_{s}")) && (self.is_far(home) || self.params.w_run >= self.params.w_walk * 0.5);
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
        } else if matches!(self.state, State::Sit { .. } | State::SideIdle { .. }) {
            self.arriving = Some(1); // came to rest outside: the way in starts again
        }
        (lo - out, hi + out)
    }

    /// Where nothing of the pet is on the screen any more, whatever its size.
    pub(super) fn outside(&self) -> f32 {
        let w = self.pack.clips.iter().filter(|(n, _)| ["panic", "run", "walk", "fly"].iter().any(|r| n.starts_with(r))).map(|(_, c)| c.frame_w).max().unwrap_or(0);
        OUTSIDE.max(INSIDE + w as f32 / 2.0 * self.size_ratio)
    }

    /// Its turn has not come yet: nothing to see.
    pub(super) fn not_here_yet(&self) -> bool {
        self.arriving.is_some_and(|w| w > 0)
    }
}
