//! One screen with its pets, objects and toy, without any window: time and mouse go in, a picture comes out.
//! A shell that uses it (macOS) only has to show the picture, hand over the mouse and own the windows.
use crate::ball::Ball;
use crate::behavior::floors::update_floors;
use crate::behavior::{Cat, CursorInfo};
use crate::dene::{Note, Tryout};
use crate::etkilesim::{self, Taps};
use crate::layout::HoverTimer;
use crate::modlar::{Context, Effective};
use crate::objeler::{self, BallLook, ObjEvent, World};
use crate::ortam::Environment;
use crate::pack::Pack;
use crate::panel::{CatInfo, PanelEvent};
use crate::pet::{portrait, seed_for, start_fraction, PetInfo, Thumb};
use crate::rng::Rng;
use crate::scene::{hit_test, render_key_scene, render_scene_with};
use crate::settings::{Frequency, Settings, Toy};
use crate::temperament::Params;
use crate::uygula;
use std::path::Path;
use std::sync::Arc;

/// The floor is so many screen pixels above the lower edge.
const PAD: i32 = 4;
/// Pressed for so long, or moved so far (screen pixels): it is picked up. Otherwise it is a click.
const HOLD_MS: u32 = 250;
const MOVE_PX: i32 = 6;
/// The mouse rests on a pet for so long: it is stroked.
const STROKE_MS: u32 = 1200;

/// What the shell knows about the outside, once per tick. Screen pixels, from the upper left corner of the work area.
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub cursor: (i32, i32),
    pub down: bool,
    /// Minute of the day and day of the week (0 is Monday).
    pub minute: u16,
    pub weekday: u8,
    pub date: (u16, u8, u8),
    pub battery: (Option<u8>, bool),
    /// The program in front.
    pub app: Option<String>,
}

/// A picture for a window: premultiplied BGRA, and where its upper left corner is.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub bgra: Vec<u8>,
}

pub struct Desk {
    pub settings: Settings,
    pub cats: Vec<Cat>,
    pub world: World,
    pub names: Vec<String>,
    pub tryout: Tryout,
    /// What the panel has to say about it since the last tick.
    pub note: Option<Note>,
    eff: Effective,
    /// Screen pixels per game pixel.
    scale: f32,
    w: i32,
    h: i32,
    ball: Option<Ball>,
    press: Option<(usize, i32, i32, u32)>,
    held: Option<usize>,
    ball_held: bool,
    was_down: bool,
    over: Option<usize>,
    over_ball: bool,
    hover: HoverTimer,
    taps: Taps,
    now_ms: i64,
    env_ms: i64,
    charging: Option<bool>,
    last_cursor: (i32, i32),
    travel: i32,
    travel_ms: u32,
    moving: bool,
    last_key: Option<u64>,
    last_h: i32,
    /// The cable has just gone in: sparks for so long.
    shock_ms: i32,
    frame: u64,
}

pub fn build_cat(root: &Path, pet: &PetInfo, settings: &Settings, i: usize, seed: u64) -> Cat {
    let cs = settings.cat(&pet.key);
    let (pack, _) = Pack::load(&root.join(&pet.key).join("paketler").join("temel"));
    let mut c = Cat::new(&pet.key, Arc::new(pack), Params::from_temperament(&cs.effective_temperament()), Rng::new(seed_for(i) ^ seed), 0.0);
    c.apply_settings(&cs);
    (c.sniffs, c.proportion) = (pet.sniffs, pet.proportion());
    c
}

impl Desk {
    /// `w`, `h`: the work area in screen pixels. `settings.screen` says how much the system enlarges.
    pub fn new(root: &Path, mut settings: Settings, w: i32, h: i32, seed: u64) -> Desk {
        let pets = PetInfo::discover(root);
        settings.ensure_pets(&pets);
        settings.ensure_objects();
        let eff = settings.effective(&Context { minute: 12 * 60, weekday: 0, app: None });
        let cats = pets.iter().enumerate().map(|(i, p)| build_cat(root, p, &settings, i, seed)).collect();
        let mut d = Desk {
            scale: settings.world_scale(),
            settings,
            cats,
            world: World::new(),
            names: pets.iter().map(|p| p.name.clone()).collect(),
            tryout: Tryout::default(),
            note: None,
            eff,
            w: w.max(64),
            h: h.max(64),
            ball: None,
            press: None,
            held: None,
            ball_held: false,
            was_down: false,
            over: None,
            over_ball: false,
            hover: HoverTimer::new(),
            taps: Taps::default(),
            now_ms: 0,
            env_ms: 0,
            charging: None,
            last_cursor: (0, 0),
            travel: 0,
            travel_ms: 0,
            moving: false,
            last_key: None,
            last_h: 0,
            shock_ms: 0,
            frame: 0,
        };
        let (lo, hi) = d.range();
        for (i, c) in d.cats.iter_mut().enumerate() {
            c.x = lo + (hi - lo) * start_fraction(i);
        }
        d.use_settings();
        if d.settings.scenes {
            for (slot, c) in d.cats.iter_mut().filter(|c| c.is_active()).enumerate() {
                c.arrive(slot);
            }
        }
        d
    }

    fn sc(&self) -> f32 {
        self.scale
    }

    /// Where pets walk (game px).
    fn range(&self) -> (f32, f32) {
        (56.0, (self.w as f32 / self.sc() - 56.0).max(57.0))
    }

    /// The screen has changed.
    pub fn resize(&mut self, w: i32, h: i32) {
        if (w, h) != (self.w, self.h) && w >= 64 && h >= 64 {
            (self.w, self.h) = (w, h);
            self.use_settings();
        }
    }

    /// The system enlarges things more or less from now on (another screen, another display setting).
    pub fn set_screen_scale(&mut self, k: f32) {
        if (self.settings.screen - k).abs() > 0.001 {
            self.settings.screen = k;
            self.use_settings();
        }
    }

    /// Hands the present settings to everybody.
    fn use_settings(&mut self) {
        let k = self.scale / self.settings.world_scale();
        if (k - 1.0).abs() > 0.001 {
            self.scale = self.settings.world_scale();
            self.cats.iter_mut().for_each(|c| c.rescale(k));
            self.world.rescale(k);
            self.ball = None; // comes back in the middle
        }
        let s = &self.settings;
        for c in self.cats.iter_mut() {
            c.apply_settings(&s.cat(&c.name));
            c.set_features(s.pair_play, s.self_care, s.clock_behaviour);
            c.set_scenes(s.scenes);
            c.set_effects(s.effects, s.mood_signs);
        }
        uygula::apply(&mut self.cats, &self.settings, &self.eff, self.h);
        let (lo, hi) = self.range();
        self.world.sync(&self.settings, self.eff.objects, lo, hi);
        self.last_key = None;
    }

    /// Something was pressed in the settings window. `settings`: the panel's own copy, which already has the change.
    /// Returns what only the shell can do (files, updates, start with the system).
    pub fn on_event(&mut self, e: PanelEvent, settings: &Settings) -> Option<PanelEvent> {
        match e {
            PanelEvent::Test(step) => self.tryout.ask(&step, &mut self.ball),
            PanelEvent::Together(root) => self.tryout.ask_scene(&root, None, &mut self.ball),
            PanelEvent::TestCycle(steps) => self.tryout.cycle(&steps, &mut self.ball),
            PanelEvent::TestMode(on) => self.cats.iter_mut().for_each(|c| c.set_test_mode(on)),
            PanelEvent::Celebrate => self.world.festive.celebrate(),
            e @ (PanelEvent::Export(_)
            | PanelEvent::Remove(_)
            | PanelEvent::Restore(_)
            | PanelEvent::AddCharacter
            | PanelEvent::CharacterUpdate(..)
            | PanelEvent::Autostart(_)
            | PanelEvent::UpdateNow
            | PanelEvent::EditObjects) => return Some(e),
            e => {
                let toy = matches!(e, PanelEvent::Toy(_));
                let extra = settings.festive && !self.settings.festive;
                self.settings = Settings { screen: self.settings.screen, ..settings.clone() };
                if toy {
                    self.ball = None; // the other one takes its place
                }
                self.use_settings();
                if extra {
                    self.world.festive.greet();
                }
            }
        }
        None
    }

    /// What the settings window shows of the pets, in their order.
    pub fn infos(&self) -> Vec<CatInfo> {
        let one = |(c, name): (&Cat, &String)| {
            let mut info = CatInfo::from_pack(&c.name, name, &c.pack);
            if c.sniffs {
                crate::panel::relabel_sniff(&mut info.tests);
            }
            info
        };
        self.cats.iter().zip(&self.names).map(one).collect()
    }

    pub fn thumbs(&self) -> Vec<Option<Thumb>> {
        self.cats.iter().map(|c| portrait(&c.pack)).collect()
    }

    /// A key as people read it.
    pub fn shown_name(&self, key: &str) -> String {
        self.cats.iter().position(|c| c.name == key).map_or(key, |i| &self.names[i]).to_string()
    }

    pub fn mode(&self) -> &str {
        &self.eff.mode
    }

    /// Nothing is to be seen at the moment.
    pub fn hidden(&self) -> bool {
        self.eff.hidden
    }

    /// The mouse is on something that can be touched: the window takes the clicks, otherwise they go through.
    pub fn touchable(&self) -> bool {
        self.over.is_some() || self.held.is_some() || self.press.is_some()
    }

    pub fn ball_touchable(&self) -> bool {
        self.over_ball || self.ball_held
    }

    /// Something is in the air: more pictures per second.
    pub fn is_lively(&self) -> bool {
        let (x, y) = self.last_cursor;
        let sc = self.sc();
        let coming = self.moving && etkilesim::is_near(&self.cats, x as f32 / sc, (self.h - self.pad() - y) as f32 / sc);
        coming || self.press.is_some() || self.cats.iter().any(Cat::is_nudged) || self.held.is_some() || self.full_height() || self.sky_top() > 0.0 || self.ball.as_ref().is_some_and(Ball::needs_smooth)
    }

    fn full_height(&self) -> bool {
        self.cats.iter().any(|c| c.is_active() && c.needs_full_height())
    }

    fn sky_top(&self) -> f32 {
        self.cats.iter().filter(|c| c.is_active()).map(|c| c.sky().top()).fold(0.0, f32::max)
    }

    fn pad(&self) -> i32 {
        PAD - self.settings.ground_offset
    }

    /// Height of the picture of the floor.
    fn strip_h(&self) -> i32 {
        if self.full_height() {
            return self.h;
        }
        let base = uygula::overlay_h(&self.cats, &self.settings, &self.eff, self.h);
        let top = self.world.top_px(self.scale).max((self.sky_top().max(self.world.air_top()) * self.sc()) as i32);
        let need = if top > 0 { (top + 8 + (-self.settings.ground_offset).max(0) + 15) / 16 * 16 } else { 0 };
        base.max(need).min(self.h)
    }

    pub fn tick(&mut self, dt: u32, i: &Input) {
        self.now_ms += dt as i64;
        self.shock_ms = (self.shock_ms - dt as i32).max(0);
        self.env_ms -= dt as i64;
        if self.env_ms <= 0 {
            self.env_ms = 2000;
            self.look_around(i);
        }
        let sc = self.sc();
        let floor = self.h - self.pad();
        let ((mx, my), down) = (i.cursor, i.down);
        self.travel += (mx - self.last_cursor.0).abs() + (my - self.last_cursor.1).abs();
        self.last_cursor = (mx, my);
        self.travel_ms += dt;
        if self.travel_ms >= 120 {
            self.moving = self.travel >= 5;
            (self.travel, self.travel_ms) = (0, 0);
        }
        let (gx, gh) = (mx as f32 / sc, (floor - my) as f32 / sc);
        for c in self.cats.iter_mut() {
            c.feed_cursor(Some(CursorInfo { x: gx, above: gh, moved: self.moving }));
        }
        let (lo, hi) = self.range();
        let had_ball = self.tryout.owns_ball();
        self.note = self.tryout.tick(&mut self.cats, &mut self.world, &mut self.ball, dt, lo, hi);
        if had_ball && !self.tryout.owns_ball() || matches!(self.note, Some(Note::Over | Note::Failed(_))) {
            self.use_settings(); // the pets get their own settings for the toy back
        }
        for (k, a) in self.tryout.started() {
            if let (true, Some(c)) = (a == "weather" && self.settings.ambient, self.cats.get(k)) {
                let all = crate::ambient::Show::ALL;
                self.world.ambient.request(all[self.now_ms as usize / 37 % all.len()], c.x);
            }
        }
        self.play_with_ball(dt, (gx, gh), down);
        self.world.update(dt, lo, hi);
        let infos = self.world.infos();
        for c in self.cats.iter_mut() {
            c.set_snow(self.world.festive.is_on());
            c.feed_objects(&infos);
        }
        self.hands(dt, (mx, my), (gx, gh), down);
        update_floors(&mut self.cats, &[], dt, lo, hi);
        self.world.air(dt, lo, hi, &self.cats);
        for c in self.cats.iter_mut() {
            for ev in c.take_object_events() {
                match ev {
                    ObjEvent::Consumed(id) => self.world.consume(&id),
                    ObjEvent::Startle(id, x) => self.world.startle(&id, x as f32),
                    ObjEvent::Rise(id, x) => self.world.rise(&id, x as f32),
                    ObjEvent::Ignite(id) => self.world.ignite(&id),
                    ObjEvent::Douse(x) => self.world.douse(x as f32),
                }
            }
        }
        if let Some(b) = self.ball.as_mut() {
            for c in self.cats.iter_mut() {
                if let Some(v) = c.take_kick() {
                    b.kick(v, v.abs());
                }
            }
            b.follow(self.cats.iter().find_map(|c| c.ball_hold()), dt);
        }
        let refs: Vec<&Cat> = self.cats.iter().collect();
        self.over = hit_test(&refs, self.scale, floor, mx, my);
        if self.hover.update(dt, self.over.is_some() && !down, STROKE_MS) {
            if let Some(k) = self.over {
                self.cats[k].pet();
            }
        }
        self.was_down = down;
    }

    /// Clock, battery and the mode that the rules pick now.
    fn look_around(&mut self, i: &Input) {
        let (battery_pct, charging) = i.battery;
        self.world.festive.set_date(i.date.0, i.date.1, i.date.2, i.minute);
        for c in self.cats.iter_mut() {
            c.set_environment(Environment { hour: Some((i.minute / 60) as u8), battery_pct, charging });
        }
        if battery_pct.is_some() && self.charging == Some(false) && charging && self.settings.shock_effect {
            self.shock_ms = crate::efekt::SOK_MS;
            self.cats.iter_mut().for_each(|c| c.start_shock(6000));
        }
        self.charging = Some(charging);
        let eff = self.settings.effective(&Context { minute: i.minute, weekday: i.weekday, app: i.app.clone() });
        if eff != self.eff {
            self.eff = eff;
            self.use_settings();
        }
    }

    fn play_with_ball(&mut self, dt: u32, (gx, gh): (f32, f32), down: bool) {
        let w = self.w as f32 / self.sc();
        let wanted = self.eff.ball_play != Frequency::Off || self.tryout.owns_ball();
        if !wanted {
            self.ball = None;
        } else if self.ball.is_none() {
            self.ball = Some(if self.settings.toy == Toy::Disc { Ball::disc(w / 2.0) } else { Ball::new(w / 2.0) });
        }
        let shown = self.tryout.holds_ball();
        let Some(b) = self.ball.as_mut() else {
            (self.over_ball, self.ball_held) = (false, false);
            self.cats.iter_mut().for_each(|c| c.feed_ball(None, false));
            return;
        };
        let r = objeler::ball_radius(self.settings.ratio(self.settings.ball_size_pct)).unwrap_or(12.0);
        b.set_radius(r);
        self.over_ball = (gx - b.x()).abs() <= r + 2.0 && (gh - b.h() - r).abs() <= r + 2.0;
        if down && !self.was_down && self.over_ball {
            self.ball_held = true;
        }
        if self.ball_held && !shown {
            if down {
                b.hold(gx.clamp(20.0, w - 20.0), (gh - r).max(0.0), dt);
            } else {
                b.release();
                self.ball_held = false;
            }
        }
        b.update(dt, 20.0, (w - 20.0).max(21.0));
        let (x, info) = (b.x(), b.info());
        let near = self.cats.iter().enumerate().filter(|(_, c)| c.is_active()).min_by(|a, c| (a.1.x - x).abs().total_cmp(&(c.1.x - x).abs())).map(|n| n.0);
        for (k, c) in self.cats.iter_mut().enumerate() {
            c.feed_ball(Some(info), Some(k) == near);
        }
    }

    /// Picked up, carried, let go, clicked.
    fn hands(&mut self, dt: u32, (mx, my): (i32, i32), (gx, gh): (f32, f32), down: bool) {
        let sc = self.sc();
        let floor = self.h - self.pad();
        if self.held.is_some_and(|k| k >= self.cats.len() || !self.cats[k].is_held()) {
            self.held = None;
        }
        if down && !self.was_down && !self.ball_held && self.settings.gestures {
            self.press = self.over.filter(|k| *k < self.cats.len()).map(|k| (k, mx, my, 0));
            if let Some((k, ..)) = self.press {
                self.cats[k].nudge();
            }
        }
        if let Some((k, px, py, ms)) = self.press.take().filter(|p| p.0 < self.cats.len()) {
            let ms = ms + dt;
            if !down {
                etkilesim::apply(&mut self.cats[k], self.taps.tap(self.now_ms));
            } else if (mx - px).abs().max((my - py).abs()) >= MOVE_PX || ms >= HOLD_MS {
                self.cats[k].grab(px as f32 / sc, (floor - py) as f32 / sc);
                self.held = Some(k);
            } else {
                self.press = Some((k, px, py, ms));
            }
        }
        if let Some(k) = self.held {
            if down && !self.eff.hidden {
                self.cats[k].drag_to(gx, gh);
            } else {
                self.cats[k].let_go();
                self.held = None;
            }
        }
    }

    /// The floor with everything on it. None: it looks as before.
    pub fn picture(&mut self) -> Option<Picture> {
        let h = self.strip_h();
        let ground = h - self.pad();
        let refs: Vec<&Cat> = self.cats.iter().collect();
        let key = render_key_scene(&refs, Some(&self.world), self.w as u32, h as u32, self.scale, ground, self.eff.opacity);
        if self.shock_ms == 0 && self.last_key == Some(key) && self.last_h == h {
            return None;
        }
        let mut bgra = render_scene_with(&refs, Some(&self.world), self.w as u32, h as u32, self.scale, ground, self.eff.opacity, self.settings.shadow_pct);
        if self.shock_ms > 0 {
            self.frame += 1;
            let xs: Vec<f32> = refs.iter().filter(|c| c.is_active()).map(|c| c.x).collect();
            crate::efekt::sparks(&mut bgra, self.w, h, self.scale, ground, &xs, self.frame, self.shock_ms, true);
        }
        // One clean picture after the last spark.
        (self.last_key, self.last_h) = ((self.shock_ms == 0).then_some(key), h);
        Some(Picture { x: 0, y: self.h - h, w: self.w, h, bgra })
    }

    /// The toy has a small window of its own: it may fly as high as the screen.
    pub fn ball_picture(&self) -> Option<Picture> {
        let b = self.ball.as_ref()?;
        let p = objeler::ball_image(self.scale, self.settings.ratio(self.settings.ball_size_pct), BallLook::of(b))?;
        let (x, up) = ((b.x() * self.sc()) as i32, (b.h() * self.sc()) as i32);
        Some(Picture { x: x - p.w / 2, y: self.h - self.pad() - up - p.h, w: p.w, h: p.h, bgra: p.bgra })
    }
}
