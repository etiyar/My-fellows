//! "Together" in the test menu: brings the pets of one drawn scene to their places first and then plays it. A plain
//! wish (`request_scene`) only works when everybody happens to sit in the right place, which is rare.
//! Which scenes there are is in the pack: every scene clip with a `label` gets a button.
use super::*;
use crate::ball::Ball;
use crate::objeler::{ObjInfo, World};
use crate::pack::Pack;

/// The whole thing gives up after this long, and after so many attempts.
const GIVE_UP_MS: i64 = 60_000;
const TRIES: u32 = 4;
/// So long the host has to begin once everybody is in place.
const BEGIN_MS: i64 = 15_000;
/// The place of a pet is good enough when it is this close.
const NEAR: f32 = 2.5;
/// So long everybody waits for a pet that is only in the way.
const ASIDE_MS: i64 = 5_000;
/// Farther than this it runs to its place.
const RUN_FROM: f32 = 160.0;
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
    /// Who has to be there besides the pet that has the drawing.
    pub guests: Vec<String>,
}

/// What this pack offers, sorted.
pub fn offers(pack: &Pack) -> Vec<Offer> {
    let mut out: Vec<Offer> = pack
        .clips
        .iter()
        .filter_map(|(n, c)| {
            let s = c.scene.as_ref()?;
            Some(Offer { root: root_of(n).to_string(), label: s.label.clone()?, guests: s.guests.iter().map(|g| g.pet.clone()).collect() })
        })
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
    /// What it needs is not on the desktop.
    NoObject,
    /// The fire pass is switched off.
    FireOff,
    /// The mode of the moment lets nobody play.
    Mode,
    /// Something kept getting in the way.
    Stuck,
}

impl Reason {
    /// The sentence for the panel. `name` turns a key into the name the user sees.
    pub fn text(&self, name: impl Fn(&str) -> String) -> String {
        use crate::dil::{t, tf};
        // Also a thing on the desktop has a name.
        let name = |k: &str| crate::objeler::def(k).map_or_else(|| name(k), |d| t(&d.label).to_string());
        match self {
            Reason::Absent(a) => tf("{} açık değil.", &[&name(a)]),
            Reason::Sizes(a, b) => tf("{} ve {} aynı boyda olmalı.", &[&name(a), &name(b)]),
            Reason::Flight(a) => tf("{} için hareket alanını büyüt.", &[&name(a)]),
            Reason::NoRoom => t("Ekranda yeterli yer yok.").to_string(),
            Reason::ScenesOff => t("Çizili sahneler ayarı kapalı.").to_string(),
            Reason::PairsOff => t("Birlikte oynasınlar ayarı kapalı.").to_string(),
            Reason::NoObject => t("Bunun için gereken obje kapalı.").to_string(),
            Reason::Mode => t("Şu anki mod oyuna izin vermiyor.").to_string(),
            Reason::FireOff => t("Ateş geçişi ayarı kapalı.").to_string(),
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
    /// The balloon.
    Voyage,
    /// One pet does one thing (an action of the test menu).
    Act(&'static str),
    Tease,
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
    /// Pets that are not in it but in the way, and where they wait.
    aside: Vec<(String, f32)>,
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
            Some("balloon") => Kind::Voyage,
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
        if (!scene.guests.is_empty() || matches!(kind, Kind::Rocket | Kind::Raid | Kind::Voyage)) && !host.feat_pair {
            return Err(Reason::PairsOff);
        }
        if cats.iter().any(|c| cast.contains(&c.name) && (c.flee || c.force_sleep)) {
            return Err(Reason::Mode);
        }
        if scene.role.as_deref() == Some("ride") && host.free_alt < ride::RIDE_ALT {
            return Err(Reason::Flight(host.name.clone()));
        }
        let host = host.name.clone();
        let mut show = Together { root: root.to_string(), host, kind, places: Vec::new(), phase: Phase::Gather, ms: 0, all_ms: 0, tries: 0, own_ball: false, dir: 1.0, aside: Vec::new() };
        if kind == Kind::Rocket {
            show.places = cast.iter().map(|n| (n.clone(), 0.0)).collect();
        }
        show.plan(cats, &[], lo, hi)?;
        show.call(cats);
        Ok(show)
    }

    /// Everybody it needs stops what it does.
    fn call(&self, cats: &mut [Cat]) {
        let mine = |n: &str| self.places.iter().chain(&self.aside).any(|p| p.0 == n);
        // Whoever is in the drawing of somebody else comes out of it: that drawing ends.
        let hosts: Vec<String> = cats.iter().filter(|c| mine(&c.name)).filter_map(|c| c.host().map(str::to_string)).collect();
        for c in cats.iter_mut().filter(|c| hosts.contains(&c.name) && !mine(&c.name)) {
            c.stop_and_wait();
        }
        for c in cats.iter_mut().filter(|c| mine(&c.name)) {
            if c.aloft.is_some() {
                c.reappear(); // on somebody's back: it falls off with its parachute
            } else {
                c.stop_and_wait();
                c.heard();
            }
        }
    }

    /// One pet does one thing from the test menu. Whoever is in the way makes room first.
    pub fn action(cats: &mut [Cat], world: &World, key: &str, action: &'static str, lo: f32, hi: f32) -> Result<Together, Reason> {
        let host = cats.iter().find(|c| c.name == key).ok_or(Reason::Stuck)?;
        if !host.active {
            return Err(Reason::Absent(key.to_string()));
        }
        if host.flee || host.force_sleep {
            return Err(Reason::Mode);
        }
        // The only pool there is has another size than the pet.
        if action == "pool" {
            if let Some(o) = world.infos().iter().find(|o| o.role == Role::Pool && !host.fits_pool(o.half_w, &o.id)) {
                return Err(Reason::Sizes(host.name.clone(), o.id.clone()));
            }
        }
        let kind = match action {
            "ride" => return Together::new(cats, &crate::dene::ride_scene(&host.pack).ok_or(Reason::Stuck)?, Some(key), lo, hi),
            "tease" if !host.feat_scenes => return Err(Reason::ScenesOff),
            "tease" if !host.feat_pair => return Err(Reason::PairsOff),
            "tease" => Kind::Tease,
            "fly" | "strafe" if !host.can_fly() => return Err(Reason::Flight(key.to_string())),
            "strafe" if !host.gecis_mumkun(lo, hi) => return Err(Reason::NoRoom),
            a => Kind::Act(a),
        };
        let mut show = Together { root: action.to_string(), host: key.to_string(), kind, places: Vec::new(), phase: Phase::Gather, ms: 0, all_ms: 0, tries: 0, own_ball: false, dir: 1.0, aside: Vec::new() };
        show.plan(cats, &world.infos(), lo, hi)?;
        show.call(cats);
        Ok(show)
    }

    /// The clip without its side, or the action.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// Who is in it. The first one plays the host.
    pub fn cast(&self) -> impl Iterator<Item = &str> {
        self.places.iter().map(|p| p.0.as_str())
    }

    /// Where the pet stands before it goes to the thing itself, and the place that has to be free.
    fn act_place(host: &Cat, action: &str, objs: &[ObjInfo], lo: f32, hi: f32) -> Result<(f32, f32), Reason> {
        let k = host.size_ratio.max(0.1);
        let role = match action {
            "eat" => Role::Food,
            "drink" => Role::Water,
            "scratch" | "scorch" => Role::Scratch,
            "bed" => Role::Bed,
            "box" => Role::Box,
            "sun" => Role::Sun,
            "pool" => Role::Pool,
            // It needs room on both sides for its flames.
            "warmbed" => {
                let room = (150.0 * k - 56.0).max(0.0) + 2.0 * NEAR;
                if hi - lo < 2.0 * room {
                    return Err(Reason::NoRoom);
                }
                // The nearest place where the flames touch no bed, or the one where they touch the least.
                let (from, to) = (lo + room, hi - room);
                let places = std::iter::once(host.x.clamp(from, to)).chain((0..=((to - from) / 10.0) as i32).map(|i| from + 10.0 * i as f32));
                let cost = |x: f32| 100.0 * host.fire_overlap(objs, x) + (x - host.x).abs();
                let x = places.min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(from);
                return Ok((x, x));
            }
            _ => return Ok((host.x.clamp(lo, hi), host.x.clamp(lo, hi))),
        };
        let near = |a: &&ObjInfo, b: &&ObjInfo| (a.x - host.x).abs().total_cmp(&(b.x - host.x).abs());
        let o = objs.iter().filter(|o| o.role == role && o.on_ground()).min_by(near).ok_or(Reason::NoObject)?;
        if role == Role::Box && !host.box_has_room(o, lo, hi) {
            return Err(Reason::NoRoom);
        }
        let away = if matches!(role, Role::Scratch | Role::Pool) { 170.0 } else { 80.0 } * k.max(0.5) + o.half_w;
        // From the side it is on, or from the other one when there is no room.
        let d = if host.x < o.x { -1.0 } else { 1.0 };
        let at = [d, -d].into_iter().map(|d| o.x + d * away).find(|x| (lo..=hi).contains(x)).unwrap_or(host.x.clamp(lo, hi));
        let already = (host.x - o.x).abs() <= away && !matches!(role, Role::Scratch | Role::Pool | Role::Box) && (lo..=hi).contains(&host.x);
        Ok((if already { host.x } else { at }, o.x))
    }

    /// Sends everybody who is not in it away from these places: (place, free on both sides).
    fn make_room(&mut self, cats: &[Cat], spots: &[(f32, f32)], lo: f32, hi: f32) {
        self.aside.clear();
        for c in cats.iter().filter(|c| c.active && !c.is_airborne() && !self.places.iter().any(|p| p.0 == c.name)) {
            let free = |x: f32| spots.iter().map(|s| (x - s.0).abs() - s.1).fold(f32::MAX, f32::min);
            if free(c.x) >= 0.0 {
                continue;
            }
            let taken: Vec<f32> = cats.iter().filter(|o| o.active && o.name != c.name && !self.aside.iter().any(|a| a.0 == o.name)).map(|o| o.x).chain(self.aside.iter().map(|a| a.1)).collect();
            let cost = |x: f32| {
                let crowd = taken.iter().map(|t| (50.0 - (x - t).abs()).max(0.0)).sum::<f32>();
                (x - c.x).abs() + 20.0 * (-free(x)).max(0.0) + 3.0 * crowd
            };
            let to = (0..=((hi - lo) / 10.0).max(0.0) as i32).map(|i| lo + 10.0 * i as f32).min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
            if let Some(to) = to.filter(|t| (t - c.x).abs() > NEAR) {
                self.aside.push((c.name.clone(), to));
            }
        }
    }

    /// It holds the toy in the air right now: the hand of the user stays out of it.
    pub fn holds_ball(&self) -> bool {
        self.kind == Kind::Disc && self.phase == Phase::Begin
    }

    /// The toy belongs to the show, whatever the settings say.
    pub fn owns_ball(&self) -> bool {
        self.own_ball
    }

    fn plan(&mut self, cats: &[Cat], objs: &[ObjInfo], lo: f32, hi: f32) -> Result<(), Reason> {
        let host = cats.iter().find(|c| c.name == self.host).ok_or(Reason::Stuck)?;
        let mut spots: Vec<(f32, f32)> = Vec::new();
        self.places = match self.kind {
            Kind::Act(a) => {
                let (at, busy) = Self::act_place(host, a, objs, lo, hi)?;
                spots.extend([(at, 50.0 + host.pay), (busy, 70.0 + host.pay)]);
                vec![(host.name.clone(), at)]
            }
            Kind::Tease => {
                let fire = cats.iter().filter(|c| c.name != host.name && c.can_fire() && c.has_flight_clips());
                let Some(o) = fire.min_by(|a, b| (!a.active, (a.x - host.x).abs()).partial_cmp(&(!b.active, (b.x - host.x).abs())).unwrap_or(std::cmp::Ordering::Equal)) else { return Err(Reason::Stuck) };
                if !o.active {
                    return Err(Reason::Absent(o.name.clone()));
                }
                if !o.can_fly() {
                    return Err(Reason::Flight(o.name.clone()));
                }
                if o.strafe_play == Frequency::Off || !o.actions.is_enabled("strafe") {
                    return Err(Reason::FireOff);
                }
                let (from, to) = host.tease_room(lo, hi).ok_or(Reason::NoRoom)?;
                // The other one moves as little as possible, so that somebody fits in front of its nose.
                let at = if host.x >= o.x { o.x.clamp(lo, to) } else { o.x.clamp(from, hi) };
                let nose = host.tease_place(at, host.x >= o.x);
                spots.extend([(at, 50.0 + o.pay), (nose, 50.0 + host.pay)]);
                vec![(host.name.clone(), host.x.clamp(lo, hi)), (o.name.clone(), at)]
            }
            Kind::Scene => host.scene_plan(&self.root, cats, lo, hi).ok_or(Reason::NoRoom)?,
            Kind::Raid | Kind::Rocket if hi - lo < prank::ROOM => return Err(Reason::NoRoom),
            Kind::Raid => vec![(host.name.clone(), host.x.clamp(lo + 60.0, hi - 60.0))],
            Kind::Voyage if !host.can_voyage(lo, hi) => return Err(Reason::NoRoom),
            Kind::Voyage => vec![(host.name.clone(), host.x.clamp(lo, hi))],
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
        if self.kind == Kind::Scene {
            let half = 40.0 * host.size_ratio.max(0.1);
            let wide = if self.places.len() == 1 { host.scene_half(&self.root) } else { half };
            spots.extend(self.places.iter().map(|p| (p.1, wide.max(40.0) + host.pay + 4.0)));
        }
        self.make_room(cats, &spots, lo, hi);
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
            let busy = self.kind == Kind::Disc && self.ms < STAY_MS || self.kind == Kind::Voyage && cats[h].voyage.is_some();
            return if busy { Status::Playing } else { self.end(Status::Over, ball) };
        }
        if self.begun(&cats[h]) {
            self.enter(Phase::After);
            return Status::Playing;
        }
        if self.all_ms > self.patience() || self.tries >= TRIES {
            return self.end(Status::Failed(Reason::Stuck), ball);
        }
        match self.phase {
            Phase::Gather => {
                let mut there = true;
                // Whoever only makes room is not waited for much longer.
                let aside = if self.ms < ASIDE_MS { &self.aside[..] } else { &[] };
                for (name, at) in self.places.iter().chain(aside) {
                    let Some(c) = cats.iter_mut().find(|c| c.name == *name) else { continue };
                    there &= c.wait_at(*at);
                }
                if matches!(self.kind, Kind::Act("scratch" | "scorch")) {
                    there &= world.fresh_post();
                }
                if there {
                    self.begin(&mut cats[h], world, ball);
                    self.enter(Phase::Begin);
                }
            }
            Phase::Begin | Phase::Fly => match self.kind {
                Kind::Scene | Kind::Rocket | Kind::Raid | Kind::Voyage => {
                    for (name, at) in self.places.iter().skip(1) {
                        // Guests stay seated until they are asked.
                        if let Some(c) = cats.iter_mut().find(|c| c.name == *name) {
                            c.stay_seated(*at);
                        }
                    }
                    let lost = self.ms > 400 && matches!(cats[h].state, State::Sit { .. }) && cats[h].scene_wish.is_none() && cats[h].forced.is_none();
                    if self.ms > BEGIN_MS || lost {
                        self.again(cats, &[], lo, hi);
                    }
                }
                Kind::Act(_) | Kind::Tease => {
                    for (name, at) in self.places.iter().skip(1).chain(&self.aside) {
                        if let Some(c) = cats.iter_mut().find(|c| c.name == *name) {
                            c.stay_seated(*at);
                        }
                    }
                    // Somebody may have emptied the bowl on its way.
                    if matches!(self.kind, Kind::Act("eat" | "drink")) {
                        world.fill_all();
                    }
                    // It sits again and nothing has come of it, or it has lain down instead.
                    let c = &mut cats[h];
                    if self.ms > 400 && (matches!(c.state, State::Sit { .. }) && c.forced.is_none() || c.clip.starts_with("sleep")) {
                        c.stop_and_wait();
                        self.again(cats, &world.infos(), lo, hi);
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
                        self.again(cats, &[], lo, hi); // somebody has sat down in the way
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
        if self.phase == Phase::Gather {
            return false; // it may have been doing just that when it was called
        }
        match self.kind {
            Kind::Act(a) => host.shows(a),
            Kind::Tease => host.scene_of(&host.clip).is_some_and(|s| s.role.as_deref() == Some("tease")),
            Kind::Voyage => host.voyage.is_some(),
            _ => root_of(&host.clip) == self.root || last_throw && host.has_ball,
        }
    }

    /// A long way on a wide screen takes its time.
    fn patience(&self) -> i64 {
        if matches!(self.kind, Kind::Act(_) | Kind::Tease) { 2 * GIVE_UP_MS } else { GIVE_UP_MS }
    }

    fn again(&mut self, cats: &mut [Cat], objs: &[ObjInfo], lo: f32, hi: f32) {
        self.tries += 1;
        let _ = self.plan(cats, objs, lo, hi);
        for c in cats.iter_mut().filter(|c| self.aside.iter().any(|a| a.0 == c.name)) {
            c.stop_and_wait();
        }
        self.enter(Phase::Gather);
    }

    fn begin(&mut self, host: &mut Cat, world: &mut World, ball: &mut Option<Ball>) {
        match self.kind {
            Kind::Scene => {
                host.insist = true;
                host.request_scene(&self.root)
            }
            Kind::Act(a) => {
                if matches!(a, "eat" | "drink") {
                    world.fill_all();
                }
                host.insist = true;
                host.request_action(a);
            }
            Kind::Tease => {
                host.insist = true;
                host.request_action("tease");
            }
            Kind::Rocket | Kind::Raid | Kind::Voyage => {
                host.insist = true;
                host.request_action(match self.kind {
                    Kind::Rocket => "rocket",
                    Kind::Raid => "raid",
                    _ => "balloon",
                });
            }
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
        let share = [0.35, 0.65, 0.2, 0.5][self.tries as usize % 4];
        // The nearest place from which a throw can be caught, as the others sit now.
        let mut there = host.clone();
        let mut catches = |x: f32| {
            there.x = x;
            there.best_throw(lo, hi).is_some()
        };
        let mut tries: Vec<f32> = (0..=12).map(|i| lo + (hi - lo) * i as f32 / 12.0).filter(|x| (x - host.x).abs() > 30.0).collect();
        tries.sort_by(|a, b| (a - host.x).abs().total_cmp(&(b - host.x).abs()));
        let at = tries.into_iter().find(|x| catches(*x)).unwrap_or(lo + (hi - lo) * share);
        self.dir = if at < (lo + hi) / 2.0 { 1.0 } else { -1.0 };
        self.places = vec![(host.name.clone(), at)];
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
    /// Called while it was busy: a flight ends now, and once it is down it does not begin anything of its own.
    fn come_down(&mut self, at: f32) {
        if self.called && !self.is_airborne() {
            return; // it is coming
        }
        match self.state {
            State::Fly { .. } => {
                // Where it is wanted is on the way: it lands there.
                self.queue = match (at - self.x).abs() > 200.0 {
                    true => [Step::Cruise { target: at, alt: self.alt, land: true }, Step::Land].into(),
                    false => [Step::FlyDown].into(),
                };
                self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
                (self.summoned, self.called) = (true, true);
            }
            _ if self.is_airborne() || self.on_stage() => {}
            State::OneShot { .. } | State::Walk { .. } | State::SideIdle { .. } | State::Sleeping { .. } | State::Pet { .. } if !self.clip.starts_with("land") => self.stop_and_wait(),
            _ => {}
        }
    }

    /// Leaves what it does, sits down and stays seated until it is told where to go: it must not think of something else first.
    pub(crate) fn stop_and_wait(&mut self) {
        self.settle(None, Vec::new());
        self.summoned = false;
        (self.forced, self.scene_wish) = (None, None);
        if let State::Sit { idle_left_ms, .. } = &mut self.state {
            *idle_left_ms = 1500;
        }
    }

    /// This action is on the screen.
    pub(crate) fn shows(&self, action: &str) -> bool {
        let starts: &[&str] = match action {
            "sleep" | "bed" | "sun" => &["lie", "sleep"],
            "fly" => &["takeoff", "fly"],
            "fire" | "scorch" => &["breath"],
            "strafe" => &["dive", "strafe"],
            "box" => return self.inside.is_some() || self.clip.starts_with("boxin"),
            "pool" => return self.in_pool() || self.scene_of(&self.clip).is_some_and(|s| s.role.as_deref() == Some("pawdip")),
            "butterfly" => &["turn", "stalk", "gaze"],
            a => return self.clip.strip_prefix(a).is_some_and(|r| r.starts_with('_')),
        };
        starts.iter().any(|s| self.clip.starts_with(s))
    }

    /// Sits and has nothing to do.
    pub(crate) fn sits_idle(&self) -> bool {
        matches!(self.state, State::Sit { .. }) && self.queue.is_empty() && self.forced.is_none() && !self.is_airborne()
    }

    /// The same, also when it sits sideways for a moment.
    pub(crate) fn rests(&self) -> bool {
        self.sits_idle() || matches!(self.state, State::SideIdle { .. }) && self.queue.is_empty() && self.forced.is_none()
    }

    /// Half the width of a drawn scene.
    fn scene_half(&self, root: &str) -> f32 {
        ["_right", "_left", ""].iter().find_map(|s| self.pack.get(&format!("{root}{s}"))).map_or(40.0, |c| c.frame_w as f32 / 2.0) * self.size_ratio.max(0.1)
    }

    fn any_scene(&self, root: &str) -> Option<&crate::pack::Scene> {
        ["_right", "_left", ""].iter().find_map(|s| self.scene_of(&format!("{root}{s}")))
    }

    /// Walks to `at` and sits there, facing the user. True: it is there and has nothing to do.
    fn wait_at(&mut self, at: f32) -> bool {
        if self.floor.is_some() && !self.is_carried() {
            self.drop_off(0.0, 0.0); // down from the window first
        }
        if !matches!(self.state, State::Sit { .. }) || self.is_airborne() || self.leaving || self.arriving.is_some() {
            if !self.summoned && !self.is_carried() {
                self.come_down(at);
            }
            return false;
        }
        if (self.x - at).abs() <= NEAR {
            self.summoned = false;
            self.stay_seated(at);
            return true;
        }
        let way = if at > self.x { Facing::Right } else { Facing::Left };
        let s = side(way);
        let play = |clip: &str, reverse: bool| Step::Play { clip: format!("{clip}_{s}"), reverse, hold: false };
        self.settle(None, Vec::new());
        self.summoned = true;
        self.facing = way;
        self.queue.extend([play("turn", false), play("stand", false)]);
        self.queue.push_back(Step::WalkTo { target: at, run: (self.x - at).abs() > RUN_FROM && self.pack.has(&format!("run_{s}")) });
        self.queue.extend([play("stand", true), play("turn", true)]);
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        false
    }

    /// Keeps sitting for now, unless it has left its place.
    pub(super) fn stay_seated(&mut self, at: f32) {
        if (self.x - at).abs() > NEAR * 2.0 {
            return;
        }
        if let State::Sit { idle_left_ms, .. } = &mut self.state {
            *idle_left_ms = (*idle_left_ms).max(1500);
            (self.mouse_req, self.forced) = (None, None);
        }
    }
}
