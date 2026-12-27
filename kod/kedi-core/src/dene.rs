//! The test menu ("Dene"): starts what was asked for, one thing after the other.
use crate::ball::Ball;
use crate::behavior::together::{Reason, Status, Together};
use crate::behavior::Cat;
use crate::objeler::World;
use crate::pack::Pack;
use std::collections::{HashMap, VecDeque};

/// The scene in which this pet takes a passenger (role `ride`), as a clip name without its side.
pub fn ride_scene(pack: &Pack) -> Option<String> {
    let name = pack.clips.iter().find(|(_, c)| c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("ride")))?.0;
    Some(name.trim_end_matches("_right").trim_end_matches("_left").to_string())
}

impl Cat {
    /// An entry of the test menu: most are actions, the ride is a scene asked for by name, the weather is the shell's.
    pub fn try_action(&mut self, action: &str) {
        // The weather is not an action of a pet: the shell starts it in the world and leaves the pet alone.
        if action == "weather" {
            return;
        }
        if action != "ride" {
            return self.dene(action);
        }
        if let Some(root) = ride_scene(&self.pack) {
            self.dene("scene");
            self.request_scene(&root);
        }
    }
}

/// What one press starts: (index of the pet, action).
pub type Adim = Vec<(usize, &'static str)>;

/// These need a place, an object or somebody else, so the pets do them one after the other, each brought to its place first.
/// The others are done where the pet is, by all of them at once.
const STAGED: [&str; 16] = ["pool", "scorch", "eat", "drink", "scratch", "bed", "sun", "box", "sleep", "warmbed", "butterfly", "fly", "strafe", "scene", "tease", "ride"];

/// How long to watch before the next one starts: at least, and at most.
const WATCH_MS: (i64, i64) = (1_200, 25_000);
/// Sleep has no end worth waiting for.
const LYING_MS: i64 = 7_000;

#[derive(Clone, Debug)]
enum Job {
    /// All of them now, where they are.
    Now(Adim),
    One(usize, &'static str),
    /// A scene of the "Together" part: (clip without its side, the pet to take when several can do it).
    Scene(String, Option<String>),
}

/// What the panel says about it. The shell turns it into text with `Note::text`.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Coming,
    Playing,
    Over,
    Failed(Reason),
}

impl Note {
    pub fn text(&self, name: impl Fn(&str) -> String) -> String {
        match self {
            Note::Coming => crate::dil::t("Yerlerine geliyorlar...").to_string(),
            Note::Playing => crate::dil::t("Oynuyor.").to_string(),
            Note::Over => String::new(),
            Note::Failed(why) => why.text(name),
        }
    }
}

/// Everything the test menu starts goes through here: a press always plays, or says why not. The shell calls `tick` once per
/// tick before `update_all`.
#[derive(Default)]
pub struct Tryout {
    jobs: VecDeque<Job>,
    /// Stopped halfway: the panel still shows a note about it.
    cleared: bool,
    show: Option<Together>,
    /// Being watched: (who, ms so far, at most).
    watch: Option<(Vec<String>, i64, i64)>,
    failed: Option<Reason>,
    /// Asked for and not seen yet: (pet, action, tries left).
    open: Vec<(usize, &'static str, u8)>,
    /// Which scene of a pet comes next.
    turn: HashMap<String, usize>,
    started: Adim,
    was_cycling: bool,
}

impl Tryout {
    /// A press on an action: what was going on stops.
    pub fn ask(&mut self, step: &[(usize, &'static str)], ball: &mut Option<Ball>) {
        self.stop(ball);
        self.add(step);
    }

    /// A press on a scene of the "Together" part.
    pub fn ask_scene(&mut self, root: &str, first: Option<String>, ball: &mut Option<Ball>) {
        self.stop(ball);
        self.jobs.push_back(Job::Scene(root.to_string(), first));
    }

    /// All steps in turn.
    pub fn cycle(&mut self, steps: &[Adim], ball: &mut Option<Ball>) {
        self.stop(ball);
        for s in steps {
            self.add(s);
        }
        self.was_cycling = !steps.is_empty();
    }

    pub fn stop(&mut self, ball: &mut Option<Ball>) {
        self.cleared |= self.is_busy();
        if self.show.take().is_some_and(|s| s.owns_ball()) {
            *ball = None;
        }
        self.jobs.clear();
        self.open.clear();
        (self.watch, self.failed, self.was_cycling) = (None, None, false);
        self.started.clear();
    }

    fn add(&mut self, step: &[(usize, &'static str)]) {
        let (staged, now): (Adim, Adim) = step.iter().partition(|s| STAGED.contains(&s.1));
        if !now.is_empty() {
            self.jobs.push_back(Job::Now(now));
        }
        self.jobs.extend(staged.into_iter().map(|(i, a)| Job::One(i, a)));
    }

    pub fn is_busy(&self) -> bool {
        self.show.is_some() || self.watch.is_some() || !self.jobs.is_empty()
    }

    /// It holds the toy in the air right now: the hand of the user stays out of it.
    pub fn holds_ball(&self) -> bool {
        self.show.as_ref().is_some_and(|s| s.holds_ball())
    }

    /// The toy belongs to the show, whatever the settings say.
    pub fn owns_ball(&self) -> bool {
        self.show.as_ref().is_some_and(|s| s.owns_ball())
    }

    /// True once: the round through all actions is over.
    pub fn cycle_ended(&mut self) -> bool {
        let over = self.was_cycling && !self.is_busy();
        self.was_cycling &= !over;
        over
    }

    /// What has begun since the last call (test log; the shell starts the weather).
    pub fn started(&mut self) -> Adim {
        std::mem::take(&mut self.started)
    }

    /// The next scene that this pet plays alone: every press shows another one.
    fn next_scene(&mut self, c: &Cat) -> Option<String> {
        let list = scenes_alone(&c.pack);
        let n = self.turn.entry(c.name.clone()).or_default();
        let root = list.get(*n % list.len().max(1)).cloned();
        *n += 1;
        root
    }

    pub fn tick(&mut self, cats: &mut [Cat], world: &mut World, ball: &mut Option<Ball>, dt: u32, lo: f32, hi: f32) -> Option<Note> {
        if std::mem::take(&mut self.cleared) && !self.is_busy() {
            return Some(Note::Over);
        }
        if let Some(s) = self.show.as_mut() {
            let st = s.tick(cats, world, ball, dt, lo, hi);
            return Some(match st {
                Status::Coming => Note::Coming,
                Status::Playing => Note::Playing,
                Status::Over => {
                    let lying = matches!(s.root(), "sleep" | "bed" | "sun" | "warmbed" | "box" | "pool");
                    self.watch = Some((s.cast().map(str::to_string).collect(), 0, if lying { LYING_MS } else { WATCH_MS.1 }));
                    self.show = None;
                    Note::Playing
                }
                Status::Failed(why) => {
                    self.show = None;
                    self.fail(why)
                }
            });
        }
        if let Some((who, ms, most)) = self.watch.as_mut() {
            *ms += dt as i64;
            // Something came in between (it was stroked, it was in a drawing with somebody): once more.
            self.open.retain_mut(|(i, a, left)| {
                let Some(c) = cats.get_mut(*i).filter(|c| c.is_active()) else { return false };
                if c.shows(a) || *left == 0 {
                    return false;
                }
                if c.rests() {
                    *left -= 1;
                    c.try_action(a);
                }
                true
            });
            let busy = cats.iter().any(|c| c.is_active() && who.contains(&c.name) && !c.sits_idle());
            if *ms < WATCH_MS.0 || (busy || !self.open.is_empty()) && *ms < *most {
                return Some(Note::Playing);
            }
            self.watch = None;
            if self.jobs.is_empty() {
                return Some(self.failed.take().map_or(Note::Over, Note::Failed));
            }
        }
        let job = self.jobs.pop_front()?;
        let made = match job {
            Job::Now(step) => {
                for &(i, a) in &step {
                    if let Some(c) = cats.get_mut(i) {
                        c.try_action(a);
                        if !matches!(a, "wake" | "weather") {
                            self.open.push((i, a, 3));
                        }
                    }
                }
                let who = step.iter().filter(|s| s.1 != "weather").filter_map(|s| Some(cats.get(s.0)?.name.clone())).collect();
                self.watch = Some((who, 0, WATCH_MS.1));
                self.started.extend(step);
                return Some(Note::Playing);
            }
            Job::One(i, a) => {
                let Some(c) = cats.get(i) else { return Some(Note::Over) };
                let key = c.name.clone();
                self.started.push((i, a));
                match if a == "scene" { self.next_scene(&cats[i]) } else { None } {
                    Some(root) => Together::new(cats, &root, Some(&key), lo, hi),
                    None => Together::action(cats, world, &key, a, lo, hi),
                }
            }
            Job::Scene(root, first) => Together::new(cats, &root, first.as_deref(), lo, hi),
        };
        Some(match made {
            Ok(s) => {
                self.show = Some(s);
                Note::Coming
            }
            Err(why) => self.fail(why),
        })
    }

    /// The reason stays to be read while the others go on, and at the end.
    fn fail(&mut self, why: Reason) -> Note {
        if !self.jobs.is_empty() {
            self.failed = Some(why.clone());
        }
        Note::Failed(why)
    }
}

/// Scenes this pet plays by itself, without anybody else and without an object, sorted.
pub fn scenes_alone(pack: &Pack) -> Vec<String> {
    let mut v: Vec<String> = pack
        .clips
        .iter()
        .filter(|(_, c)| c.scene.as_ref().is_some_and(|s| s.weight > 0.0 && s.guests.is_empty() && s.role.as_deref() != Some("balloon") && s.object.is_none() && s.ball.is_empty()))
        .map(|(n, _)| n.trim_end_matches("_right").trim_end_matches("_left").to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}
