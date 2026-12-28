//! Snow lies on the floor (festive mode) and the pet breathes fire: now and then it warms its place before it sleeps.
//! It blows low at the floor on one side, turns, blows at the other side and curls up where the snow is gone.
use super::*;

/// How often it does that when it goes to sleep, and the room it needs on both sides (px at size 1).
const CHANCE: f32 = 0.34;
const ROOM: f32 = 150.0;
/// The fire on the floor reaches this far on both sides.
const FLAMES: f32 = 104.0;
const FLAME_MS: u64 = 210;

#[derive(Clone, Debug, Default)]
pub(super) struct Bed {
    /// Snow lies on the floor (told by the shell).
    snow: bool,
    /// Asked for from the test menu.
    pub wish: bool,
    /// Its place stays free of snow until it gets up.
    pub warm: bool,
    flame_at: u64,
}

impl Cat {
    /// Is there snow on the floor? The shells say so once per tick.
    pub fn set_snow(&mut self, on: bool) {
        self.bed.snow = on;
    }

    /// Snow in front of it: the clip in which it blows its fire down at the floor. None: there is nothing to melt, the pack
    /// has no such drawing, or the fire would land outside the screen.
    pub(super) fn melts_snow(&self, side: &str, lo: f32, hi: f32) -> Option<String> {
        if !self.bed.snow || !self.feat_scenes || !self.pack.has(&format!("stand_{side}")) {
            return None;
        }
        let is_melt = |s: &crate::pack::Scene| s.role.as_deref() == Some("melt");
        let (name, clip) = self.pack.clips.iter().find(|(n, c)| n.ends_with(side) && c.scene.as_ref().is_some_and(is_melt))?;
        let reach = clip.scene.as_ref()?.burns.iter().flatten().map(|b| b[0] + b[1]).fold(0.0, f32::max) * self.size_ratio.max(0.1);
        let end = self.x + if side == "left" { -reach } else { reach };
        (lo - 56.0..=hi + 56.0).contains(&end).then(|| name.clone())
    }

    /// Where the fire in this frame of the drawing hits the floor: (place, half its width) in game px.
    pub fn burning_floor(&self) -> Option<(f32, f32)> {
        let [dx, half] = self.scene_of(self.clip_name()).filter(|_| self.active)?.burns.get(self.frame_index() as usize).copied().flatten()?;
        let k = self.size_ratio.max(0.1);
        Some((self.x + if self.facing == Facing::Left { -dx * k } else { dx * k }, half * k))
    }

    /// Lies in the place that it has warmed.
    pub fn keeps_warm(&self) -> bool {
        self.bed.warm && self.active
    }

    /// The flames warm the floor, not the things on it. So far they would reach into beds, boxes and posts from here (px).
    pub(super) fn fire_overlap(&self, objs: &[ObjInfo], x: f32) -> f32 {
        let far = FLAMES * self.size_ratio.max(0.1);
        let burns = |o: &&ObjInfo| o.on_ground() && matches!(o.role, Role::Bed | Role::Box | Role::Scratch);
        objs.iter().filter(burns).map(|o| (far + o.half_w - (o.x - x).abs()).max(0.0)).sum()
    }

    pub(super) fn warms_bed(&mut self, lo: f32, hi: f32) -> bool {
        let wish = std::mem::take(&mut self.bed.wish);
        let room = ROOM * self.size_ratio.max(0.1);
        let fits = self.feat_scenes && !self.force_sleep && self.x - room >= lo - 56.0 && self.x + room <= hi + 56.0;
        if !fits || !wish && self.fire_overlap(&self.objects, self.x) > 0.0 || !crate::panel::can_do(&self.pack, "warmbed") || !wish && !self.clear_of(self.x, room) {
            return false;
        }
        wish || self.bed.snow && self.rng.next_f32() < CHANCE
    }

    /// From sitting sideways to asleep, and up again.
    pub(super) fn warm_bed_steps(&mut self, sleep_ms: i64) -> Vec<Step> {
        let (here, there) = if self.facing == Facing::Left { ("left", "right") } else { ("right", "left") };
        let play = |clip: &str, s: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
        self.bed.warm = true;
        vec![
            play("stand", here, false),
            play("warmbed", here, false),
            play("stand", here, true),
            play("turn", here, true),
            Step::Face(if there == "left" { Facing::Left } else { Facing::Right }),
            play("turn", there, false),
            play("stand", there, false),
            play("warmbed", there, false),
            play("beddown", there, false),
            Step::Sleep { clip: format!("sleep_{there}"), ms: sleep_ms },
            play("sleepin", there, true),
            play("lie", there, true),
        ]
    }

    /// Warm breath out of the mouth: little flames where it meets the floor. They melt snow, and others keep away from them.
    pub(super) fn update_breath(&mut self) {
        let at = self.scene_of(&self.clip).and_then(|s| s.breath.get(self.player.frame() as usize).copied().flatten());
        let Some([dx, up]) = at.filter(|_| self.active && self.now_ms >= self.bed.flame_at) else { return };
        self.bed.flame_at = self.now_ms + FLAME_MS;
        let d = if self.facing == Facing::Left { -1.0 } else { 1.0 };
        let reach = dx + 8.0 + 34.0 * self.fx_rng.next_f32();
        self.yangin.kucuk(self.x + d * reach * self.size_ratio.max(0.1), self.now_ms, d > 0.0);
        if self.fx_move {
            for i in 0..3 {
                self.emit(crate::fx::Kind::Flame, dx, up, (38.0 + 16.0 * i as f32, -4.0));
            }
        }
    }
}
