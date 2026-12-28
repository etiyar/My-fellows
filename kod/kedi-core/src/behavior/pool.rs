//! The paddling pool. A bird that can swim (`swim` in its card) hops in, floats, does this and that, hops out and shakes the
//! water off. Whoever has a drawing for it (scene role `pawdip`) dips a paw in from the edge.
use super::*;
use crate::fx::Kind;

/// How long it floats (ms), and how high it bobs (px).
const FLOAT_MS: (u32, u32) = (16_000, 38_000);
const BOB: f32 = 1.6;
/// Splashes reach this far: whoever sits there gets wet.
const WET: f32 = 150.0;

fn other(f: Facing) -> Facing {
    if f == Facing::Left { Facing::Right } else { Facing::Left }
}

impl Cat {
    /// The place is behind it: it goes there first and then turns to look this way.
    pub(super) fn back_up(&mut self, at: f32, f: Facing, steps: &mut Vec<Step>) {
        let d = if f == Facing::Left { -1.0 } else { 1.0 };
        if (at - self.x) * d > -2.0 {
            return;
        }
        let way = other(f);
        self.turn_to(way, steps);
        let play = |c: &str, reverse: bool| Step::Play { clip: format!("{c}_{}", side(way)), reverse, hold: false };
        steps.push(Step::Face(way));
        if self.pose != Pose::Side {
            steps.push(play("turn", false));
        }
        steps.extend([play("stand", false), Step::WalkTo { target: at, run: self.is_far(at) }, play("stand", true), play("turn", true), Step::Face(f)]);
        self.pose = Pose::Front;
        self.facing = f;
    }

    fn swims(&self, s: &str) -> bool {
        self.pack.role("swim", s).is_some() && self.pack.has(&format!("stand_{s}"))
    }

    /// Where it goes for the pool, and the way it looks.
    ///
    /// It may stand too close: then it walks back first (`back_up`).
    pub(super) fn pool_target(&self, lo: f32, hi: f32) -> Option<(f32, Facing)> {
        let o = self.nearest_obj(Role::Pool, false)?;
        let f = self.obj_face(o.x);
        if self.swims(side(f)) {
            return ((lo..=hi).contains(&o.x) && self.can_walk_to(o.x - self.x, f)).then_some((o.x, f));
        }
        let k = self.size_ratio.max(0.1);
        if !self.feat_scenes || !self.fits_pool(o.half_w, &o.id) {
            return None;
        }
        // From the side it is on, or from the other one.
        let near = if o.x >= self.x { [1.0, -1.0] } else { [-1.0, 1.0] };
        near.into_iter().flat_map(|d| [(d, false), (d, true)]).find_map(|(d, back): (f32, bool)| {
            let f = if d > 0.0 { Facing::Right } else { Facing::Left };
            let clip = self.prank_clip("pawdip", side(f))?;
            let dx = self.scene_of(&clip)?.object.as_ref()?.dx;
            let at = o.x - d * (dx + (crate::objeler::def(&o.id)?.frame_w as f32 - POOL_DRAWN) / 2.0) * k;
            let ahead = (at - self.x) * d;
            ((lo..=hi).contains(&at) && (ahead.abs() < 1.0 || (ahead > 0.0) != back && self.can_walk_to(at - self.x, if back { other(f) } else { f }))).then_some((at, f))
        })
    }

    /// A drawing with the water in it has the size of the pool. Whoever swims fits always.
    pub(super) fn fits_pool(&self, half_w: f32, id: &str) -> bool {
        let Some(def) = crate::objeler::def(id) else { return false };
        self.swims("left") || (self.size_ratio * def.frame_w as f32 / (half_w * 2.0).max(1.0) - 1.0).abs() <= 0.12
    }

    /// The steps at the pool, from sitting sideways.
    pub(super) fn pool_steps(&mut self, at: f32) -> Vec<Step> {
        let s = side(self.facing);
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        let stand = format!("stand_{s}");
        let mut out = vec![play(stand.clone(), false), Step::WalkTo { target: at, run: self.is_far(at) }, play(stand.clone(), true)];
        let Some(float) = self.pack.role("swim", s).filter(|_| self.swims(s)) else {
            out.extend(self.prank_clip("pawdip", s).map(|c| play(c, false)));
            return out;
        };
        out.push(Step::Enter);
        if std::mem::take(&mut self.rescue) {
            // No time to swim: it beats the water out of the pool with its wings.
            let beat = play(format!("tail_{s}"), false);
            out.extend([Step::Douse, beat.clone(), beat, Step::Leave, Step::Splash, play(format!("tail_{s}"), false)]);
            return out;
        }
        out.push(play(float.clone(), false));
        let all = self.rng.range_u32(FLOAT_MS.0, FLOAT_MS.1) as i64;
        // It floats, now and then it beats its wings or tidies its feathers, and floats on.
        out.push(Step::Float { ms: all / 2 });
        out.push(play(float.clone(), true));
        let between = ["tail", "lick", "honk"].map(|c| format!("{c}_{s}")).into_iter().filter(|c| self.pack.has(c)).collect::<Vec<_>>();
        if !between.is_empty() {
            let n = self.rng.range_u32(0, between.len() as u32 - 1) as usize;
            out.push(play(between[n].clone(), false));
        }
        out.push(play(float.clone(), false));
        out.push(Step::Float { ms: all / 2 });
        out.push(play(float, true));
        out.push(Step::Leave);
        if self.pack.has(&format!("tail_{s}")) {
            out.push(Step::Splash);
            out.push(play(format!("tail_{s}"), false));
        }
        out
    }

    /// Let go over the pool: into the water with a big splash. A bird that swims likes it. Anybody else is out again at once,
    /// runs a little way, complains, shakes itself and licks itself dry.
    pub(super) fn plunge(&mut self, lo: f32, hi: f32) -> bool {
        let k = self.size_ratio.max(0.1);
        let (h, sinks) = self.tasima.as_ref().map_or((f32::MAX, false), |t| (t.ayak() - self.under, t.vh <= 0.0));
        let Some((id, x, half, (rim, seat))) = self.objects.iter().filter(|o| o.role == Role::Pool && o.on_ground() && (o.x - self.x).abs() < o.half_w * 0.82).find_map(|o| Some((o.id.clone(), o.x, o.half_w, o.giris?))) else { return false };
        if !sinks || h > rim {
            return false;
        }
        let s = side(self.facing);
        self.tasima = None;
        self.alt = 0.0;
        self.x = self.x.clamp(x - half * 0.45, x + half * 0.45);
        self.pose = Pose::Side;
        self.queue.clear();
        (self.obj_use, self.inside) = (Some(("pool", id.clone(), x)), Some(id));
        // A crown of water, high in the middle and wide at the sides.
        for i in 0..60 {
            let a = (i as f32 / 59.0 * 2.0 - 1.0) + 0.16 * (self.fx_rng.next_f32() - 0.5);
            let rise = 230.0 + 170.0 * (1.0 - a.abs()) + 80.0 * self.fx_rng.next_f32();
            self.emit(Kind::Splat, a * 34.0, 20.0, (a * 190.0, rise));
        }
        self.noise = Some(react::Noise::Splash { x, reach: WET * k });
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        let first = |c: &Cat, names: &[&str], s: &str| names.iter().map(|n| format!("{n}_{s}")).find(|n| c.pack.has(n));
        if self.swims(s) {
            self.lift = seat;
            self.queue.extend([play(format!("tail_{s}"), false), Step::Leave, Step::Splash, play(format!("tail_{s}"), false)]);
        } else {
            // It stands on the bottom, with the water up to its belly.
            self.lift = seat * 0.3;
            self.drips_until = self.now_ms + 13_000;
            self.sign(Kind::Exclaim);
            // On the way it looks, if there is room; no time to think about it.
            let (ahead, room) = if self.facing == Facing::Right { (1.0, hi - self.x) } else { (-1.0, self.x - lo) };
            let d = if room > half + 240.0 * k || room > (hi - lo) / 2.0 { ahead } else { -ahead };
            let f = if d > 0.0 { Facing::Right } else { Facing::Left };
            let o = side(f);
            self.queue.extend(first(self, &["shock", "flap", "ear"], s).map(|c| play(c, false)));
            if f != self.facing {
                self.queue.extend([play(format!("turn_{s}"), true), Step::Face(f), play(format!("turn_{o}"), false)]);
            }
            self.queue.push_back(play(format!("stand_{o}"), false));
            let out = (x + d * (half + 46.0 * k)).clamp(lo, hi);
            let leap = self.over_steps(f, out, false);
            self.queue.extend(leap);
            let to = (out + d * 190.0 * k).clamp(lo, hi);
            if self.can_dash(o) {
                self.queue.extend([Step::Dash { target: to, leave: false }, Step::Slide, Step::Part { clip: format!("stand_{o}"), frames: 2, reverse: true }, play(format!("stand_{o}"), false)]);
            } else {
                self.queue.push_back(Step::WalkTo { target: to, run: self.pack.has(&format!("run_{o}")) });
            }
            self.queue.extend([Step::Shake { ms: 1300 }, play(format!("stand_{o}"), true)]);
            let dry = first(self, &["lick", "winglick", "ear"], o);
            self.queue.extend(dry.iter().chain(dry.iter()).map(|c| play(c.clone(), false)));
        }
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        self.next_step(lo, hi);
        true
    }

    /// So far beside its place it is drawn while it shakes itself (px).
    pub fn shiver(&self) -> f32 {
        if self.now_ms >= self.shakes_until {
            return 0.0;
        }
        [1.6, 0.0, -1.6, 0.0][(self.now_ms / 40 % 4) as usize] * self.size_ratio
    }

    /// Water runs off it, and flies in all directions while it shakes itself.
    fn drip(&mut self) {
        if self.now_ms >= self.shakes_until.max(self.drips_until) {
            return;
        }
        let up = self.outline().map_or(40.0, |o| o.2) * 0.5;
        if self.now_ms < self.shakes_until {
            if self.now_ms / 60 != self.dripped / 60 {
                for i in 0..4 {
                    let d = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let (v, rise) = (d * (70.0 + 150.0 * self.fx_rng.next_f32()), 90.0 + 150.0 * self.fx_rng.next_f32());
                    self.emit(Kind::Splat, d * 14.0, up, (v, rise));
                }
            }
            if self.dripped + 200 < self.shakes_until && self.now_ms + 200 >= self.shakes_until {
                self.sign(Kind::Grumble);
            }
            self.dripped = self.now_ms;
        } else if self.now_ms < self.drips_until && self.now_ms >= self.dripped + 260 {
            self.dripped = self.now_ms;
            let (a, v) = ((self.fx_rng.next_f32() - 0.5) * 44.0, (self.fx_rng.next_f32() - 0.5) * 10.0);
            self.emit(Kind::Splat, a, up * 0.6, (v, 4.0));
        }
    }

    /// Floating: the picture stands still, the water carries it up and down.
    pub(super) fn bob(&self) -> f32 {
        match self.state {
            State::Floating { .. } => (self.now_ms as f32 / 620.0).sin() * BOB * self.size_ratio,
            _ => 0.0,
        }
    }

    pub(super) fn splash(&mut self, n: u32, ahead: f32, up: f32) {
        for i in 0..n {
            let v = (self.fx_rng.next_f32() - 0.5) * 120.0;
            let rise = 40.0 + 60.0 * self.fx_rng.next_f32();
            self.emit(Kind::Drop, ahead + v * 0.12, up + (i % 3) as f32 * 3.0, (v, rise));
        }
    }

    /// Water in the drawings and round a pet that swims or shakes itself. Called once per tick.
    pub(super) fn wet_effects(&mut self) {
        self.drip();
        let frame = self.player.frame();
        let turned = std::mem::replace(&mut self.wet.1, frame) != frame;
        if let Some([ahead, up]) = self.scene_of(&self.clip).and_then(|s| s.splash) {
            let n = self.pack.get(&self.clip).map_or(0, |c| c.frame_count);
            if turned && frame >= 5 && frame + 6 < n && frame % 2 == 0 {
                self.splash(4, ahead, up);
            }
            return;
        }
        let shakes = self.clip.starts_with("tail");
        if self.wet.0 && !shakes && !matches!(self.state, State::Hop { .. }) {
            self.wet.0 = false;
        }
        if turned && shakes && (self.wet.0 || self.in_pool()) && (1..8).contains(&frame) {
            let top = self.outline().map_or(40.0, |o| o.2);
            self.splash(5, 0.0, top * 0.45);
        }
    }

    pub(super) fn in_pool(&self) -> bool {
        self.inside.as_ref().is_some_and(|id| self.objects.iter().any(|o| o.id == *id && o.role == Role::Pool))
    }

    /// `Step::Splash`: out of the water, and everybody near it gets some.
    pub(super) fn shake_off(&mut self) {
        self.wet.0 = true;
        self.noise = Some(react::Noise::Splash { x: self.x, reach: WET * self.size_ratio.max(0.3) });
    }
}

// ---- Fire and water --------------------------------------------------------------------------------------------------

/// The drawn breath of fire reaches from here to there (px ahead).
const REACH: (f32, f32) = (34.0, 104.0);
/// Fire near the post does not always catch it.
const CATCHES: f32 = 0.34;

impl Cat {
    /// Where it stands to breathe fire at the post.
    pub(super) fn scorch_place(&self, lo: f32, hi: f32) -> Option<(f32, Facing)> {
        let o = self.nearest_obj(Role::Scratch, false)?;
        let k = self.size_ratio.max(0.1);
        let near = if o.x >= self.x { [1.0, -1.0] } else { [-1.0, 1.0] };
        near.into_iter().flat_map(|d| [(d, false), (d, true)]).find_map(|(d, back): (f32, bool)| {
            let at = o.x - d * 78.0 * k;
            let f = if d > 0.0 { Facing::Right } else { Facing::Left };
            let ahead = (at - self.x) * d;
            ((lo..=hi).contains(&at) && self.pack.has(&format!("breath_{}", side(f))) && (ahead.abs() < 2.0 || (ahead > 0.0) != back)).then_some((at, f))
        })
    }

    /// The breath of fire has come as far as the post. Called once per tick.
    pub(super) fn fire_catches(&mut self) {
        if !self.clip.starts_with("breath") {
            self.scorched = false;
            return;
        }
        if self.scorched || self.player.frame() < 3 {
            return;
        }
        self.scorched = true;
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let k = self.size_ratio.max(0.1);
        let hit = self.objects.iter().find(|o| o.role == Role::Scratch && o.on_ground() && o.fill == 0 && (REACH.0 * k..=REACH.1 * k).contains(&((o.x - self.x) * d))).map(|o| o.id.clone());
        let Some(id) = hit else { return };
        if self.last_action == "scorch" || self.fx_rng.next_f32() < CATCHES {
            self.obj_events.push(ObjEvent::Ignite(id));
            self.sign(Kind::Sweat);
        }
    }

    /// Water flies in a high curve at what burns.
    pub(super) fn throw_water(&mut self) {
        let to = self.objects.iter().filter(|o| o.role == Role::Scratch && o.fill >= 2).min_by(|a, b| (a.x - self.x).abs().total_cmp(&(b.x - self.x).abs())).map(|o| o.x);
        let Some(to) = to else { return };
        let k = self.size_ratio.max(0.1);
        for i in 0..22 {
            let v = (to - self.x) / k * (0.75 + 0.5 * self.fx_rng.next_f32());
            let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
            let rise = 60.0 + 90.0 * self.fx_rng.next_f32();
            self.emit(Kind::Drop, 0.0, 34.0 + (i % 5) as f32 * 3.0, (v * d, rise));
        }
        self.obj_events.push(ObjEvent::Douse(self.x as i32));
        self.noise = Some(react::Noise::Splash { x: self.x, reach: WET * k });
    }
}

/// The pool in the drawings with a paw in it was this wide (px).
const POOL_DRAWN: f32 = 110.0;
