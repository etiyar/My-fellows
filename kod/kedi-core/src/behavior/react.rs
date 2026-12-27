//! What one pet does is noticed by the others: a loud call wakes sleepers and makes the near ones jump, water from the pool
//! wets whoever sits beside it. The answers use the signs and movements a pet has anyway.
use super::*;
use crate::fx::Kind;

/// How far a call is heard by a sleeper, and how near it startles (px at size 100).
const HEARD: f32 = 360.0;
const LOUD: f32 = 150.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Noise {
    /// `dir`: it calls this way.
    Call { x: f32, dir: f32 },
    Splash { x: f32, reach: f32 },
}

impl Cat {
    /// The loud moment of a drawn call (scene role `honk`): a sign, and everybody hears it. Called once per tick.
    pub(super) fn calls_out(&mut self) {
        let loud = self.scene_of(&self.clip).is_some_and(|s| s.role.as_deref() == Some("honk")) && self.player.frame() == 8;
        if loud && !self.calling {
            let dir = if self.facing == Facing::Left { -1.0 } else { 1.0 };
            self.noise = Some(Noise::Call { x: self.x, dir });
            self.call_marks();
        }
        self.calling = loud;
    }

    /// Lines that fly out of the open bill.
    fn call_marks(&mut self) {
        let Some((_, front, top)) = self.outline() else { return };
        for (a, b) in [(46.0, 26.0), (58.0, 0.0), (46.0, -26.0)] {
            self.emit(Kind::Speed, front + 6.0, top * 0.86 + b * 0.22, (a, b));
        }
        self.sign(Kind::Alarm);
    }

    /// Does it hold its tongue here? Beside a friend it is quiet.
    pub(super) fn quiet_here(&self) -> bool {
        self.others.iter().any(|o| self.pack.card.fond.contains(&o.name) && (o.x - self.x).abs() < 190.0 * self.size_ratio.max(0.3))
    }

    fn hears(&mut self, n: &Noise) {
        if self.is_airborne() || self.is_carried() || self.is_guest() || self.on_stage() || self.force_sleep {
            return;
        }
        match *n {
            Noise::Call { x, dir } => {
                let k = self.size_ratio.max(0.3);
                let gap = (self.x - x).abs();
                if self.asleep && gap < HEARD * k {
                    self.shock_wake();
                    self.sign(Kind::Grumble);
                } else if matches!(self.state, State::Sit { .. }) && gap < LOUD * k && (self.x - x) * dir > 0.0 {
                    self.start_shock(0);
                    self.sign(Kind::Exclaim);
                } else if matches!(self.state, State::Sit { .. }) && gap < HEARD * k {
                    self.sign(if self.lucky(0.5) { Kind::Question } else { Kind::Exclaim });
                }
            }
            Noise::Splash { x, reach } => {
                if (self.x - x).abs() > reach || self.pack.role("swim", side(self.facing)).is_some() {
                    return;
                }
                if self.asleep {
                    self.shock_wake();
                }
                if matches!(self.state, State::Sit { .. }) {
                    self.start_shock(0);
                }
                self.sign(Kind::Grumble);
            }
        }
    }
}

/// Something burns: whoever can swim runs to the pool, if it is near enough.
fn fire_brigade(cats: &mut [Cat]) {
    for c in cats.iter_mut().filter(|c| c.rescue && !c.objects.iter().any(|o| o.fill >= 2 && o.role == Role::Scratch)) {
        c.rescue = false;
    }
    if cats.iter().any(|c| c.rescue) {
        return;
    }
    for c in cats.iter_mut().filter(|c| c.active && c.free_guest()) {
        let Some(fire) = c.objects.iter().find(|o| o.role == Role::Scratch && o.fill == 3).map(|o| o.x) else { return };
        let pool = c.objects.iter().find(|o| o.role == Role::Pool && o.on_ground()).map(|o| o.x);
        if c.pack.role("swim", side(c.facing)).is_some() && pool.is_some_and(|p| (p - fire).abs() < crate::objeler::DOUSE_FAR) {
            c.rescue = true;
            c.sign(Kind::Alarm);
            c.insist = true;
            c.request_action("pool");
            return;
        }
    }
}

pub(super) fn direct(cats: &mut [Cat]) {
    fire_brigade(cats);
    for i in 0..cats.len() {
        let Some(n) = cats[i].noise.take() else { continue };
        for c in cats.iter_mut().enumerate().filter(|(j, c)| *j != i && c.active).map(|c| c.1) {
            c.hears(&n);
        }
    }
}
