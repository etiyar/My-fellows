//! Scenes in the air: a pet rides on the back of a flying one and is thrown off, everybody without wings that falls
//! from high up opens a parachute, and a friend welcomes the one that landed.
//! Who rides, carries and welcomes is in the pack: scene clips with the roles `ride` and `welcome`.
use super::*;
use crate::chute::Chute;

/// Feet at least this high (game px) for a parachute. Lower there is no time to open it.
const CHUTE_FROM: f32 = 150.0;
/// Dropped by hand from high up: how often it opens.
const CHUTE_CHANCE: f32 = 0.6;
/// Speed of the ride, its climb, the least room ahead and the lowest height.
const RIDE_PX_S: f32 = 95.0;
const RIDE_RISE_MS: i64 = 1300;
const RIDE_ROOM: f32 = 380.0;
pub(super) const RIDE_ALT: f32 = 180.0;
const RIDE_MS: (u32, u32) = (2500, 6000);
/// For so long after the landing somebody may come and say hello.
const WELCOME_MS: i64 = 20_000;
pub(super) const WELCOME_FAR: f32 = 600.0;

/// 1 on a full HD screen, less where there is less room.
fn ride_pace(lo: f32, hi: f32) -> f32 {
    ((hi - lo) / 528.0).clamp(0.5, 1.0)
}

impl Cat {
    pub fn chute(&self) -> Option<&Chute> {
        self.chute.as_ref()
    }

    /// Everything to draw: the canopy in use and the ones that float away.
    pub fn chutes(&self) -> impl Iterator<Item = &Chute> {
        self.old_chutes.iter().chain(&self.chute)
    }

    /// The window has to reach the top of the screen: carried by hand, falling, or a canopy still in the air.
    pub fn needs_full_height(&self) -> bool {
        // Above its flight area it is on its way down into it.
        self.is_carried() || self.alt > self.max_alt.max(40.0) + 12.0 || self.chutes().any(|c| c.is_high(self.now_ms))
    }

    /// Called when the pet is let go. True: it hangs on a parachute from now on.
    pub(super) fn open_chute(&mut self, feet: f32, sure: bool) -> bool {
        let s = side(self.facing);
        if !self.feat_scenes || self.has_flight_clips() || feet < if sure { 20.0 * self.size_ratio } else { CHUTE_FROM } || !self.pack.has(&format!("held_{s}")) {
            return false;
        }
        if !sure && self.fx_rng.next_f32() > CHUTE_CHANCE {
            return false;
        }
        // A bigger body needs a bigger canopy.
        let big = (self.sit_h() as f32 / 84.0).clamp(1.0, 1.5);
        if let Some(mut old) = self.chute.take() {
            old.cut_loose(self.now_ms);
            self.old_chutes.push(old);
        }
        self.chute = Some(Chute::new(self.now_ms, self.size_ratio.max(0.1) * big));
        self.state = State::Chute { ms: 0 };
        true
    }

    /// One tick on the parachute.
    pub(super) fn update_chute(&mut self, ms: i64, dt_ms: u32, lo: f32, hi: f32) {
        let ms = ms + dt_ms as i64;
        let tumble = self.clip_for("tumble", side(self.facing));
        let Some(t) = self.tasima.as_mut() else { return self.go_sit() };
        // It drifts the way it was going, or simply the way it looks.
        let wind = 14.0 * if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let hit = t.parasut(dt_ms, ms - crate::chute::FREE_MS, wind, lo, hi);
        let (x, h, angle, feet_angle, vx) = (t.x, t.h, t.aci, t.ayak_aci, t.vx);
        if self.clip != tumble || ms > crate::chute::FREE_MS + 260 {
            self.pick_held_frame(feet_angle);
        }
        self.place_carried();
        self.state = State::Chute { ms };
        if let Some(c) = &mut self.chute {
            c.follow(x, h, angle);
        }
        if let Some(v) = hit {
            if let Some(c) = &mut self.chute {
                c.cut_loose(self.now_ms);
            }
            self.welcome_ms = WELCOME_MS;
            self.touch_down(v, vx * 0.3);
        }
    }

    /// Falls from a place in the air: thrown off, or its carrier is gone. `up`: height of the middle of the body.
    pub(super) fn fall_from(&mut self, x: f32, up: f32, vx: f32, face: Facing) {
        self.facing = face;
        self.pose = Pose::Side;
        self.x = x;
        self.alt = 0.0;
        self.set_clip("sit_breath"); // not the pose it had in the drawing of the other one
        self.grab(x, up);
        let s = side(self.facing);
        let tumble = format!("tumble_{s}");
        if self.pack.has(&tumble) {
            self.set_clip(&tumble);
        }
        let r = self.size_ratio.max(0.1);
        let [dx, chest] = self.current_clip().and_then(|c| c.grip).unwrap_or([0.0, self.hang_h / r]);
        self.grip_dx = dx;
        if let Some(t) = self.tasima.as_mut() {
            t.beden.gogus = chest * r;
            t.place(x, up.max(chest * r), vx, 40.0);
        }
        let feet = self.tasima.as_ref().map_or(0.0, |t| t.ayak());
        self.place_carried();
        if !self.open_chute(feet, true) {
            self.state = State::Dropped { ms: 0, kanat: false };
        }
    }

    // ---- The ride ------------------------------------------------------------------------------------------------

    fn role_clip(&self, role: &str, side: &str) -> Option<&String> {
        self.pack.clips.iter().find(|(n, c)| n.ends_with(side) && c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some(role))).map(|(n, _)| n)
    }

    pub(super) fn flies_high_enough(&self) -> bool {
        self.max_alt >= RIDE_ALT
    }

    /// Room ahead that a ride needs. On a narrow screen it goes slower, more up than along.
    pub(super) fn ride_room(&self, lo: f32, hi: f32) -> f32 {
        RIDE_ROOM * ride_pace(lo, hi) * self.size_ratio.max(0.1)
    }

    /// Room and height to take somebody for a ride on this side.
    pub(super) fn can_ride(&self, side: &str, from: f32, lo: f32, hi: f32) -> bool {
        let ahead = if side == "left" { from - lo } else { hi - from };
        self.flies_high_enough()
            && self.can_fly_side(side)
            && ahead >= self.ride_room(lo, hi)
            && ["ridefly", "ridelook", "rideroll"].iter().all(|c| self.pack.has(&format!("{c}_{side}")))
    }

    /// The passenger is on: up, along, and at the end the trick.
    pub(super) fn start_ride(&mut self, lo: f32, hi: f32) {
        let s = side(self.facing);
        if self.max_alt < RIDE_ALT {
            // The flight area has changed while the guest got on.
            self.queue = self.bridge(&("stand".to_string(), 4), s, true).into();
            return self.next_step(lo, hi);
        }
        let k = self.size_ratio.max(0.1) * ride_pace(lo, hi);
        let ahead = if s == "left" { self.x - lo } else { hi - self.x };
        // The last 200 px are for the trick and the way down.
        let most = ((ahead - 200.0 * k) / (RIDE_PX_S * k) * 1000.0) as i64 - RIDE_RISE_MS / 2;
        let ms = (self.rng.range_u32(RIDE_MS.0, RIDE_MS.1) as i64).min(most).max(600);
        self.set_clip(&format!("ridefly_{s}"));
        self.state = State::Ride { t: 0, ms, high: (self.max_alt * 0.96).min(420.0) };
    }

    pub(super) fn update_ride(&mut self, dt: i64, lo: f32, hi: f32) {
        let State::Ride { t, ms, high } = self.state else { return };
        if self.max_alt < high {
            self.queue.clear();
            self.fly_down(lo, hi);
            return self.next_step(lo, hi);
        }
        let t = t + dt;
        let k = self.size_ratio.max(0.1) * ride_pace(lo, hi);
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        self.last_moved_ms = self.now_ms;
        let up = (t as f32 / RIDE_RISE_MS as f32).min(1.0);
        // The body goes with the beat of the wings.
        let beat = if self.clip.starts_with("ridefly") { [3.0, 0.0, -3.0, 0.0][self.player.frame().min(3) as usize] * up } else { 0.0 };
        self.alt = (high * smooth(up) + beat).max(0.0);
        self.x = (self.x + d * RIDE_PX_S * k * smooth(up) * dt as f32 / 1000.0).clamp(lo, hi);
        self.fly_v = d * RIDE_PX_S * k;
        self.state = State::Ride { t, ms, high };
        let s = side(self.facing);
        let (look, roll) = (format!("ridelook_{s}"), format!("rideroll_{s}"));
        let flown = t - RIDE_RISE_MS - ms;
        if flown < 0 {
            return;
        }
        let look_ms = self.pack.get(&look).map_or(0, |c| c.total_ms() as i64);
        let roll_ms = self.pack.get(&roll).map_or(0, |c| c.total_ms() as i64);
        if flown < look_ms {
            self.klip_degistir(&look);
        } else if flown < look_ms + roll_ms {
            self.klip_degistir(&roll);
        } else {
            // It is off. Comes out of the roll, laughs, and lands.
            let play = |c: &str| Step::Play { clip: format!("{c}_{s}"), reverse: false, hold: false };
            self.queue = ["rollout", "laugh"].iter().filter(|c| self.pack.has(&format!("{c}_{s}"))).map(|c| play(c)).collect();
            self.fly_down(lo, hi);
            self.next_step(lo, hi);
        }
    }

    /// The way back to the floor from any height.
    pub(super) fn fly_down(&mut self, lo: f32, hi: f32) {
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let mut to = self.x + d * 260.0;
        if to < lo || to > hi {
            to = self.x - d * 260.0;
        }
        self.queue.push_back(Step::Cruise { target: to.clamp(lo, hi), alt: self.alt.min(self.max_alt.max(30.0)), land: true });
        self.queue.push_back(Step::Land);
    }

    /// Where a guest that this drawing shows comes out of it when it ends in the air: (x, height of its body).
    pub(super) fn aloft(&self) -> Option<(f32, f32)> {
        if self.alt < 1.0 || self.scene_of(&self.clip).is_none_or(|s| s.guests.is_empty()) {
            return None;
        }
        let k = self.size_ratio.max(0.1);
        let d = if self.facing == Facing::Left { -k } else { k };
        let [dx, up] = self.scene_of(&self.clip).and_then(|s| s.drop).unwrap_or([0.0, 60.0]);
        Some((self.x + dx * d, self.alt * k + up * k))
    }

    /// Says hello to a friend that has just come down.
    pub(super) fn welcome(&mut self, landed: &[(String, f32)]) -> bool {
        if landed.is_empty() || self.forced.is_some() || !self.free_guest() {
            return false;
        }
        let Some(name) = self.role_clip("welcome", "right").or(self.role_clip("welcome", "left")).cloned() else { return false };
        let guests = self.pack.get(&name).and_then(|c| c.scene.as_ref()).map(|s| s.guests.clone()).unwrap_or_default();
        if landed.iter().any(|(n, x)| (x - self.x).abs() < WELCOME_FAR * self.roam && guests.iter().any(|g| g.pet == *n)) {
            let root = name.trim_end_matches("_right").trim_end_matches("_left").to_string();
            self.request_scene(&root);
            return true;
        }
        false
    }
}

/// Tells friends who has just landed and sits.
pub(super) fn direct(cats: &mut [Cat]) {
    let landed: Vec<(String, f32)> = cats.iter().filter(|c| c.welcome_ms > 0 && c.free_guest()).map(|c| (c.name.clone(), c.x)).collect();
    if landed.is_empty() {
        return;
    }
    // One friend is enough.
    if cats.iter_mut().filter(|c| c.active).any(|c| c.welcome(&landed)) {
        for c in cats.iter_mut().filter(|c| landed.iter().any(|l| l.0 == c.name)) {
            c.welcome_ms = 0;
        }
    }
}
