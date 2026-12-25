//! "Together" in the test menu: brings the pets of one drawn scene to their places first and then plays it. A plain
//! wish (`request_scene`) only works when everybody happens to sit in the right place, which is rare.
//! Which scenes there are is in the pack: every scene clip with a `label` gets a button.
use super::*;
use crate::ball::Ball;
use crate::objeler::World;
use crate::pack::Pack;

/// The whole thing gives up after this long, and after so many attempts.
const GIVE_UP_MS: i64 = 60_000;
const TRIES: u32 = 4;
/// So long the host has to begin once everybody is in place.
const BEGIN_MS: i64 = 15_000;
/// The place of a pet is good enough when it is this close.
const NEAR: f32 = 2.5;
/// Farther than this it runs to its place.
const RUN_FROM: f32 = 260.0;
/// The disc: shown for so long before the throw, how long one throw may take, and how long it stays afterwards.
const SHOW_MS: i64 = 900;
const THROW_MS: i64 = 9_000;
const STAY_MS: i64 = 14_000;

/// A button of the "Together" part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The clip without its side.
    pub root: String,
    /// Turkish, translated when it is shown.
    pub label: String,
}

/// What this pack offers, sorted.
pub fn offers(pack: &Pack) -> Vec<Offer> {
    let mut out: Vec<Offer> = pack
        .clips
        .iter()
        .filter_map(|(n, c)| c.scene.as_ref()?.label.clone().map(|label| Offer { root: root_of(n).to_string(), label }))
        .collect();
    out.sort_by(|a, b| a.root.cmp(&b.root));
    out.dedup();
    out
}

fn root_of(name: &str) -> &str {
    name.strip_suffix("_right").or(name.strip_suffix("_left")).unwrap_or(name)
}

/// Why it does not play. Names are the keys of the pets.
#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    /// Not on the desktop.
    Absent(String),
    /// One drawing has one scale.
    Sizes(String, String),
    /// May not fly high enough.
    Flight(String),
    NoRoom,
    ScenesOff,
    PairsOff,
    /// The mode of the moment lets nobody play.
    Mode,
    /// Something kept getting in the way.
    Stuck,
}

impl Reason {
    /// The sentence for the panel. `name` turns a key into the name the user sees.
    pub fn text(&self, name: impl Fn(&str) -> String) -> String {
        use crate::dil::{t, tf};
        match self {
            Reason::Absent(a) => tf("{} açık değil.", &[&name(a)]),
            Reason::Sizes(a, b) => tf("{} ve {} aynı boyda olmalı.", &[&name(a), &name(b)]),
            Reason::Flight(a) => tf("{} için hareket alanını büyüt.", &[&name(a)]),
            Reason::NoRoom => t("Ekranda yeterli yer yok.").to_string(),
            Reason::ScenesOff => t("Çizili sahneler ayarı kapalı.").to_string(),
            Reason::PairsOff => t("Birlikte oynasınlar ayarı kapalı.").to_string(),
            Reason::Mode => t("Şu anki mod oyuna izin vermiyor.").to_string(),
            Reason::Stuck => t("Olmadı, bir daha dene.").to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// On their way to their places.
    Coming,
    /// It has begun.
    Playing,
    Over,
    Failed(Reason),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Scene,
    Butterfly,
    Disc,
    /// Fires at somebody far away, or pushes the red button.
    Rocket,
    Raid,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Gather,
    Begin,
    Fly,
    After,
}

/// One show on its way. The shell keeps it and calls `tick` once per tick before `update_all`.
#[derive(Clone, Debug)]
pub struct Together {
    root: String,
    host: String,
    kind: Kind,
    /// Everybody in it and where they have to be.
    places: Vec<(String, f32)>,
    phase: Phase,
    ms: i64,
    all_ms: i64,
    tries: u32,
    /// The toy was brought for this only.
    own_ball: bool,
    /// Throws go this way.
    dir: f32,
}

impl Together {
    /// `first`: the pet to take when several can do it.
    pub fn new(cats: &mut [Cat], root: &str, first: Option<&str>, lo: f32, hi: f32) -> Result<Together, Reason> {
        let able = |c: &&Cat| c.pack.clips.iter().any(|(n, k)| root_of(n) == root && k.scene.is_some());
        let host = cats
            .iter()
            .filter(able)
            .min_by_key(|c| (!c.active, Some(c.name.as_str()) != first))
            .ok_or(Reason::Stuck)?;
        let scene = host.any_scene(root).ok_or(Reason::Stuck)?;
        if !host.active {
            return Err(Reason::Absent(host.name.clone()));
        }
        let kind = match scene.role.as_deref() {
            Some("catch") => Kind::Butterfly,
            Some("snatch") => Kind::Disc,
            Some("rocket") => Kind::Rocket,
            Some("raid") => Kind::Raid,
            _ => Kind::Scene,
        };
        let mut cast = vec![host.name.clone()];
        for g in &scene.guests {
            let Some(c) = cats.iter().find(|c| c.name == g.pet && c.active) else { return Err(Reason::Absent(g.pet.clone())) };
            if !scenes::same_size(c.size_ratio, host.size_ratio) {
                return Err(Reason::Sizes(host.name.clone(), g.pet.clone()));
            }
            cast.push(g.pet.clone());
        }
        if kind == Kind::Rocket {
            // Whoever can be shot down plays along.
            let able = |c: &&Cat| c.prank_clip("sooty", "right").is_some();
            let Some(c) = cats.iter().filter(able).min_by_key(|c| !c.active) else { return Err(Reason::Stuck) };
            if !c.active {
                return Err(Reason::Absent(c.name.clone()));
            }
            if c.free_alt < 60.0 {
                return Err(Reason::Flight(c.name.clone()));
            }
            cast.push(c.name.clone());
        }
        if !host.feat_scenes {
            return Err(Reason::ScenesOff);
        }
        if (!scene.guests.is_empty() || matches!(kind, Kind::Rocket | Kind::Raid)) && !host.feat_pair {
            return Err(Reason::PairsOff);
        }
        if cats.iter().any(|c| cast.contains(&c.name) && (c.flee || c.force_sleep)) {
            return Err(Reason::Mode);
        }
        if scene.role.as_deref() == Some("ride") && host.free_alt < ride::RIDE_ALT {
            return Err(Reason::Flight(host.name.clone()));
        }
        let host = host.name.clone();
        let mut show = Together { root: root.to_string(), host, kind, places: Vec::new(), phase: Phase::Gather, ms: 0, all_ms: 0, tries: 0, own_ball: false, dir: 1.0 };
        if kind == Kind::Rocket {
            show.places = cast.iter().map(|n| (n.clone(), 0.0)).collect();
        }
        show.plan(cats, lo, hi)?;
        for c in cats.iter_mut().filter(|c| cast.contains(&c.name)) {
            if c.aloft.is_some() {
                c.reappear(); // on somebody's back: it falls off with its parachute
            } else {
                c.drop_everything();
            }
        }
        Ok(show)
    }

    /// It holds the toy in the air right now: the hand of the user stays out of it.
    pub fn holds_ball(&self) -> bool {
        self.kind == Kind::Disc && self.phase == Phase::Begin
    }

    /// The toy belongs to the show, whatever the settings say.
    pub fn owns_ball(&self) -> bool {
        self.own_ball
    }

    fn plan(&mut self, cats: &[Cat], lo: f32, hi: f32) -> Result<(), Reason> {
        let host = cats.iter().find(|c| c.name == self.host).ok_or(Reason::Stuck)?;
        self.places = match self.kind {
            Kind::Scene => host.scene_plan(&self.root, cats, lo, hi).ok_or(Reason::NoRoom)?,
            Kind::Raid | Kind::Rocket if hi - lo < prank::ROOM => return Err(Reason::NoRoom),
            Kind::Raid => vec![(host.name.clone(), host.x.clamp(lo + 60.0, hi - 60.0))],
            Kind::Rocket => {
                // As far apart as the screen lets them be, everybody on the side it is on.
                let name = self.places.last().map(|p| p.0.clone()).ok_or(Reason::Stuck)?;
                let x = cats.iter().find(|c| c.name == name).map_or(host.x, |c| c.x);
                let side = ((hi - lo) * 0.12).min(60.0);
                let gap = (hi - lo - 2.0 * side).min(520.0);
                if gap < prank::far(lo, hi) + 10.0 {
                    return Err(Reason::NoRoom);
                }
                let left = ((host.x + x - gap) / 2.0).clamp(lo + side, (hi - side - gap).max(lo + side));
                let (a, b) = if host.x <= x { (left, left + gap) } else { (left + gap, left) };
                vec![(host.name.clone(), a), (name, b)]
            }
            Kind::Butterfly => {
                // Where nobody sits in front of the jump.
                let others: Vec<f32> = cats.iter().filter(|c| c.active && c.name != host.name).map(|c| c.x).collect();
                let k = host.size_ratio.max(0.1);
                let mut best = (f32::MAX, host.x, 1.0);
                for i in 0..=((hi - lo - 80.0) / 10.0).max(0.0) as i32 {
                    let x = lo + 40.0 + 10.0 * i as f32;
                    for d in [1.0f32, -1.0] {
                        let land = x + d * ballgame::LURE.0 * k;
                        if land < lo + 20.0 || land > hi - 20.0 {
                            continue;
                        }
                        let room = others.iter().map(|o| (o - land).abs().min((o - x).abs())).fold(400.0, f32::min);
                        let cost = (x - host.x).abs() + 6.0 * (150.0 - room).max(0.0);
                        if cost < best.0 {
                            best = (cost, x, d);
                        }
                    }
                }
                self.dir = best.2;
                vec![(host.name.clone(), best.1)]
            }
            Kind::Disc => {
                self.dir = if host.x < (lo + hi) / 2.0 { 1.0 } else { -1.0 };
                let from = if self.dir > 0.0 { lo } else { hi };
                vec![(host.name.clone(), from + self.dir * (hi - lo) * 0.35)]
            }
        };
        Ok(())
    }

    /// Before `update_all`. `ball`: the toy of the shell, may be put there.
    pub fn tick(&mut self, cats: &mut [Cat], world: &mut World, ball: &mut Option<Ball>, dt: u32, lo: f32, hi: f32) -> Status {
        self.ms += dt as i64;
        self.all_ms += dt as i64;
        for (name, _) in &self.places {
            if !cats.iter().any(|c| c.name == *name && c.active) {
                return self.end(Status::Failed(Reason::Absent(name.clone())), ball);
            }
        }
        let Some(h) = cats.iter().position(|c| c.name == self.host) else { return Status::Failed(Reason::Stuck) };
        if self.kind == Kind::Disc {
            cats[h].set_ball_play(Frequency::Normal);
        }
        if self.phase == Phase::After {
            // The toy stays until it has been brought back.
            let busy = self.kind == Kind::Disc && self.ms < STAY_MS;
            return if busy { Status::Playing } else { self.end(Status::Over, ball) };
        }
        if self.begun(&cats[h]) {
            self.enter(Phase::After);
            return Status::Playing;
        }
        if self.all_ms > GIVE_UP_MS || self.tries >= TRIES {
            return self.end(Status::Failed(Reason::Stuck), ball);
        }
        match self.phase {
            Phase::Gather => {
                let mut there = true;
                for (name, at) in &self.places {
                    let Some(c) = cats.iter_mut().find(|c| c.name == *name) else { continue };
                    there &= c.wait_at(*at);
                }
                if there {
                    self.begin(&mut cats[h], world, ball);
                    self.enter(Phase::Begin);
                }
            }
            Phase::Begin | Phase::Fly => match self.kind {
                Kind::Scene | Kind::Rocket | Kind::Raid => {
                    for (name, at) in self.places.iter().skip(1) {
                        // Guests stay seated until they are asked.
                        if let Some(c) = cats.iter_mut().find(|c| c.name == *name) {
                            c.stay_seated(*at);
                        }
                    }
                    let lost = self.ms > 400 && matches!(cats[h].state, State::Sit { .. }) && cats[h].scene_wish.is_none() && cats[h].forced.is_none();
                    if self.ms > BEGIN_MS || lost {
                        self.again(cats, lo, hi);
                    }
                }
                Kind::Butterfly => {
                    let k = cats[h].size_ratio.max(0.1);
                    let at = cats[h].x + self.dir * ballgame::LURE.0 * k;
                    let here = world.lure(at, ballgame::LURE.1 * k);
                    if !here {
                        cats[h].stay_seated(self.places[0].1);
                    } else if matches!(cats[h].state, State::Sit { .. }) && cats[h].forced.is_none() {
                        cats[h].request_action("butterfly");
                    }
                    if self.ms > BEGIN_MS {
                        self.again(cats, lo, hi); // somebody has sat down in the way
                    }
                }
                Kind::Disc => self.throw(&cats[h], ball, dt, lo, hi),
            },
            Phase::After => {}
        }
        if self.phase == Phase::Gather { Status::Coming } else { Status::Playing }
    }

    fn enter(&mut self, p: Phase) {
        (self.phase, self.ms) = (p, 0);
    }

    fn end(&mut self, s: Status, ball: &mut Option<Ball>) -> Status {
        if std::mem::take(&mut self.own_ball) {
            *ball = None;
        }
        s
    }

    /// The drawing itself is on the screen.
    fn begun(&self, host: &Cat) -> bool {
        let last_throw = self.kind == Kind::Disc && self.tries + 1 >= TRIES;
        root_of(&host.clip) == self.root || last_throw && host.has_ball
    }

    fn again(&mut self, cats: &[Cat], lo: f32, hi: f32) {
        self.tries += 1;
        let _ = self.plan(cats, lo, hi);
        self.enter(Phase::Gather);
    }

    fn begin(&mut self, host: &mut Cat, world: &mut World, ball: &mut Option<Ball>) {
        match self.kind {
            Kind::Scene => host.request_scene(&self.root),
            Kind::Rocket => host.request_action("rocket"),
            Kind::Raid => host.request_action("raid"),
            Kind::Butterfly => {
                world.invite_butterfly(host.x + self.dir * 130.0, GIVE_UP_MS);
            }
            Kind::Disc => {
                if !ball.as_ref().is_some_and(|b| b.is_disc()) {
                    *ball = Some(Ball::disc(host.x));
                    self.own_ball = true;
                }
            }
        }
    }

    fn tries_elsewhere(&mut self, host: &Cat, lo: f32, hi: f32) {
        self.tries += 1;
        self.dir = if host.x < (lo + hi) / 2.0 { 1.0 } else { -1.0 };
        let share = [0.35, 0.65, 0.2, 0.5][self.tries as usize % 4];
        self.places = vec![(host.name.clone(), lo + (hi - lo) * share)];
        self.enter(Phase::Gather);
    }

    /// Holds the disc up behind the pet, then throws it so that the pet can just reach it.
    fn throw(&mut self, host: &Cat, ball: &mut Option<Ball>, dt: u32, lo: f32, hi: f32) {
        let Some(b) = ball.as_mut() else { return };
        match self.phase {
            Phase::Begin => {
                let from = (host.x - self.dir * 60.0).clamp(lo, hi);
                b.hold(from, 170.0, dt);
                if self.ms > SHOW_MS {
                    let good = host.best_throw(lo, hi);
                    if good.is_none() && self.tries + 1 < TRIES {
                        // Somebody sits where it would catch it: from another place.
                        b.throw(from, 0.0, 0.0, 0.0);
                        return self.tries_elsewhere(host, lo, hi);
                    }
                    let (x, h, vx, vh) = good.unwrap_or((from, 170.0, self.dir * 320.0, 40.0));
                    b.throw(x, h, vx, vh);
                    self.enter(Phase::Fly);
                }
            }
            _ => {
                let lies = b.is_resting() && matches!(host.state, State::Sit { .. });
                if self.ms > THROW_MS || self.ms > 2500 && lies {
                    self.tries_elsewhere(host, lo, hi);
                }
            }
        }
    }
}

impl Cat {
    fn any_scene(&self, root: &str) -> Option<&crate::pack::Scene> {
        ["_right", "_left", ""].iter().find_map(|s| self.scene_of(&format!("{root}{s}")))
    }

    /// Walks to `at` and sits there, facing the user. True: it is there and has nothing to do.
    fn wait_at(&mut self, at: f32) -> bool {
        if self.floor.is_some() && !self.is_carried() {
            self.drop_off(0.0, 0.0); // down from the window first
        }
        if !matches!(self.state, State::Sit { .. }) || self.is_airborne() {
            return false;
        }
        if (self.x - at).abs() <= NEAR {
            self.stay_seated(at);
            return true;
        }
        let way = if at > self.x { Facing::Right } else { Facing::Left };
        let s = side(way);
        let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
        self.drop_everything();
        self.facing = way;
        self.queue.extend([play("turn", false), play("stand", false)]);
        self.queue.push_back(Step::WalkTo { target: at, run: (self.x - at).abs() > RUN_FROM && self.pack.has(&format!("run_{s}")) });
        self.queue.extend([play("stand", true), play("turn", true)]);
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        false
    }

    /// Keeps sitting for now, unless it has left its place.
    fn stay_seated(&mut self, at: f32) {
        if (self.x - at).abs() > NEAR * 2.0 {
            return;
        }
        if let State::Sit { idle_left_ms, .. } = &mut self.state {
            *idle_left_ms = (*idle_left_ms).max(1500);
            (self.mouse_req, self.forced) = (None, None);
        }
    }
}
