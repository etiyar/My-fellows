//! Cold nights: whoever sleeps beside a pet that breathes fire is warm. The others look for its side at night.
use super::*;
use crate::ortam::DayPart;

/// They come from farther away than for an ordinary nap together.
const WARM_FAR: f32 = 700.0;

impl Cat {
    fn is_night(&self) -> bool {
        self.feat_clock && matches!(self.env.day_part(), Some(DayPart::Night | DayPart::Late))
    }

    /// Lies asleep and gives off heat.
    pub(super) fn is_warm(&self) -> bool {
        self.active && self.asleep && self.can_fire() && self.is_night()
    }

    /// A free place beside the nearest warm sleeper: (where, looking at it).
    pub(super) fn warm_place(&self, lo: f32, hi: f32) -> Option<(f32, Facing)> {
        if !self.feat_scenes || !self.is_night() || self.can_fire() {
            return None;
        }
        let gap = BUDDY_SLEEP_GAP + self.pay;
        let mut places: Vec<f32> = self.others.iter().filter(|o| o.warm && (o.x - self.x).abs() < WARM_FAR * self.roam).flat_map(|o| [o.x - gap, o.x + gap]).collect();
        places.sort_by(|a, b| (a - self.x).abs().total_cmp(&(b - self.x).abs()));
        let at = places.into_iter().find(|p| *p >= lo && *p <= hi && self.others.iter().all(|o| (o.x - p).abs() > gap * 0.7) && self.dests.iter().all(|d| (d - p).abs() > gap * 0.7))?;
        let warm = self.others.iter().filter(|o| o.warm).min_by(|a, b| (a.x - at).abs().total_cmp(&(b.x - at).abs()))?;
        let way = if at >= self.x { Facing::Right } else { Facing::Left };
        // It lies down the way it has walked, unless it is there already.
        let looks = if (at - self.x).abs() < 6.0 { if warm.x >= at { Facing::Right } else { Facing::Left } } else { way };
        self.can_walk_to(at - self.x, way).then_some((at, looks))
    }

    /// Glows softly because somebody warms up beside it.
    pub fn glows(&self) -> bool {
        self.glow
    }
}

pub(super) fn direct(cats: &mut [Cat]) {
    let sleepers: Vec<(usize, f32)> = cats.iter().enumerate().filter(|(_, c)| c.active && c.asleep && !c.is_carried()).map(|(i, c)| (i, c.x)).collect();
    for i in 0..cats.len() {
        if !cats[i].active {
            continue;
        }
        let near = BUDDY_SLEEP_GAP + 40.0 + cats[i].pay;
        cats[i].glow = cats[i].is_warm() && cats[i].fx_move && sleepers.iter().any(|(j, x)| *j != i && (x - cats[i].x).abs() < near);
    }
}
