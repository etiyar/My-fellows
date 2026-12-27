//! The windows. Everything runs on the main thread: a timer drives the desk, AppKit hands us the mouse.
use crate::system;
use crate::update::{self, State, Updater};
use kedi_core::desk::{Desk, Input, Picture};
use kedi_core::dil::{set_english, t};
use kedi_core::etkilesim::Button;
use kedi_core::karakter;
use kedi_core::panel::{Panel, PanelEvent, Tab};
use kedi_core::pet::Thumb;
use kedi_core::settings::Settings;
use kedi_core::tiles::{Tile, Tiles, SIDE};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_foundation::{CFData, CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_foundation::*;
use objc2_quartz_core::{kCAFilterNearest, CALayer, CATransaction};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

static PETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/varsayilan_karakterler.zip"));
/// Milliseconds between two ticks: something flies, nothing does.
const TICK: (u32, u32) = (16, 33);
/// Tags of the menu rows. A pet has its place in the list, a mode `MODE` more.
const SETTINGS: isize = -1;
const QUIT: isize = -2;
const AUTO: isize = -3;
const TESTS: isize = -4;
const UPDATE: isize = -5;
const MODE: isize = 1000;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// The left button over the floor and the toy, as it happens.
    static BUTTON: RefCell<Button> = RefCell::new(Button::default());
}

/// Nothing happens when we are already in there (AppKit called us from one of our own calls).
fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            if let Some(a) = a.as_mut() {
                f(a);
            }
        }
    });
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MyFellowsHands"]
    struct Hands;

    impl Hands {
        #[unsafe(method(tick:))]
        fn tick(&self, _t: &AnyObject) {
            with_app(App::tick);
        }

        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            let tag = item.tag();
            if tag == QUIT {
                with_app(|a| a.save());
                NSApplication::sharedApplication(self.mtm()).terminate(None);
                return;
            }
            with_app(|a| a.choose(tag));
        }
    }
);

impl Hands {
    fn new(mtm: MainThreadMarker) -> Retained<Hands> {
        unsafe { msg_send![Hands::alloc(mtm), init] }
    }
}

define_class!(
    /// The inside of the settings window.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "MyFellowsPanel"]
    struct PanelView;

    impl PanelView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first(&self) -> bool {
            true
        }

        /// A click on the window while another program is in front counts at once.
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _e: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, e: &NSEvent) {
            self.mouse(e, Panel::mouse_down);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, e: &NSEvent) {
            self.mouse(e, Panel::mouse_up);
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, e: &NSEvent) {
            self.mouse(e, Panel::mouse_move);
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, e: &NSEvent) {
            self.mouse(e, Panel::mouse_move);
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, e: &NSEvent) {
            let k = if e.hasPreciseScrollingDeltas() { 1.0 } else { 24.0 };
            let dy = (-e.scrollingDeltaY() * k).round() as i32;
            with_app(|a| {
                a.panel.scroll(dy);
                a.show_panel();
            });
        }
    }
);

define_class!(
    /// The inside of the windows over the desktop: tells about the button at once, the timer does the rest.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "MyFellowsFloor"]
    struct FloorView;

    impl FloorView {
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _e: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _e: &NSEvent) {
            BUTTON.with(|b| b.borrow_mut().report(true));
            with_app(App::tick);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, _e: &NSEvent) {
            BUTTON.with(|b| b.borrow_mut().report(false));
        }
    }
);

impl FloorView {
    fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<FloorView> {
        unsafe { msg_send![FloorView::alloc(mtm), initWithFrame: frame] }
    }
}

impl PanelView {
    fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<PanelView> {
        unsafe { msg_send![PanelView::alloc(mtm), initWithFrame: frame] }
    }

    fn mouse(&self, e: &NSEvent, f: fn(&mut Panel, i32, i32) -> Vec<PanelEvent>) {
        let p = self.convertPoint_fromView(e.locationInWindow(), None);
        with_app(|a| {
            let events = f(&mut a.panel, p.x.floor() as i32, p.y.floor() as i32);
            for e in events {
                a.on_panel(e);
            }
            a.show_panel();
        });
    }
}

struct App {
    mtm: MainThreadMarker,
    root: PathBuf,
    desk: Desk,
    panel: Panel,
    /// The floor and the toy.
    floor: Retained<NSPanel>,
    toy: Retained<NSPanel>,
    toy_at: Option<Picture>,
    /// The floor lies in layers, so that only what has changed goes to the screen.
    tiles: Tiles,
    layers: HashMap<(i32, i32), Retained<CALayer>>,
    updater: Updater,
    /// Once, a little after the start.
    check_at: Option<Instant>,
    update: State,
    window: Retained<NSWindow>,
    status: Retained<NSStatusItem>,
    hands: Retained<Hands>,
    timer: Option<Retained<NSTimer>>,
    tick_ms: u32,
    last: Instant,
    slow_ms: u32,
    /// When the folder for new characters last changed.
    seen: Option<std::time::SystemTime>,
    /// For the trial run on a machine without anybody: how long it lasts.
    trial: Option<(Instant, u64)>,
    ticks: u64,
    /// Time spent inside the ticks (trial run).
    busy: Duration,
    pictures: u64,
    /// From one tick to the next: (sum, number) after a tick without and with something new on the screen (trial run).
    pace: [(Duration, u32); 2],
    drew: bool,
}

/// (work area in points, pixels per point)
fn work_area(mtm: MainThreadMarker) -> (NSRect, f64) {
    // The first screen is the one with the menu bar; the coordinates start in its lower left corner.
    match NSScreen::screens(mtm).firstObject() {
        Some(s) => (s.visibleFrame(), s.backingScaleFactor()),
        None => (rect(0.0, 0.0, 1280.0, 720.0), 1.0),
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

/// Premultiplied BGRA as a picture for the system.
fn image(bgra: &[u8], w: i32, h: i32) -> Option<CFRetained<CGImage>> {
    let data = CFData::from_bytes(bgra);
    let from = CGDataProvider::with_cf_data(Some(&data))?;
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let info = CGBitmapInfo(CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0);
    let (w, h) = (w as usize, h as usize);
    unsafe {
        CGImage::new(w, h, 8, 32, w * 4, Some(&space), info, Some(&from), std::ptr::null(), false, CGColorRenderingIntent::RenderingIntentDefault)
    }
}

/// A portrait for the menu.
fn picture(t: &Thumb) -> Option<Retained<NSImage>> {
    let bgra: Vec<u8> = t.rgba.chunks(4).flat_map(|p| [2, 1, 0].map(|i| (p[i] as u32 * p[3] as u32 / 255) as u8).into_iter().chain([p[3]])).collect();
    let img = image(&bgra, t.w as i32, t.h as i32)?;
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), &img, CGSize::new(t.w as f64, t.h as f64)))
}

/// The view shows only what `show` gives it: AppKit must not draw over it when the size changes.
fn ours(v: &NSView) {
    v.setWantsLayer(true);
    v.setLayerContentsRedrawPolicy(NSViewLayerContentsRedrawPolicy::Never);
}

/// Puts the picture into the window.
fn show(win: &NSWindow, img: &CGImage) {
    let Some(layer) = win.contentView().and_then(|v| v.layer()) else { return };
    let obj: &AnyObject = img.as_ref();
    unsafe { layer.setContents(Some(obj)) };
}

/// A window without a frame that lies over everything and lets the mouse through.
fn overlay(mtm: MainThreadMarker) -> Retained<NSPanel> {
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let w = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(mtm), rect(0.0, 0.0, 64.0, 64.0), style, NSBackingStoreType::Buffered, false);
    unsafe { w.setReleasedWhenClosed(false) };
    w.setOpaque(false);
    w.setBackgroundColor(Some(&NSColor::clearColor()));
    w.setHasShadow(false);
    w.setIgnoresMouseEvents(true);
    w.setHidesOnDeactivate(false);
    w.setLevel(NSFloatingWindowLevel);
    w.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
    let v = FloorView::new(mtm, rect(0.0, 0.0, 64.0, 64.0));
    ours(&v);
    w.setContentView(Some(&v));
    w
}

fn system_is_turkish() -> bool {
    NSLocale::preferredLanguages().firstObject().is_some_and(|l| l.to_string().starts_with("tr"))
}

impl App {
    fn new(mtm: MainThreadMarker) -> App {
        let home = system::home_dir();
        let root = home.join("kediler");
        let _ = std::fs::create_dir_all(&root);
        let r = kedi_core::gomulu::seed(PETS, &root, env!("CARGO_PKG_VERSION"));
        for (k, why) in &r.failed {
            system::log(&format!("character {k} could not be set up: {why}"));
        }
        let (area, px) = work_area(mtm);
        let file = home.join("ayarlar.json");
        let first = !file.exists();
        let (mut settings, warn) = Settings::load(&file);
        if let Some(w) = warn {
            system::log(&w);
        }
        settings.screen = px as f32; // the pixels of a Retina screen are half as big
        set_english(settings.language.is_english(system_is_turkish()));
        let desk = App::desk(&root, settings, area, px);
        let mut panel = Panel::new(&desk.settings, &desk.infos(), system::starts_at_login());
        panel.set_thumbs(&desk.thumbs());
        panel.set_removed(karakter::list_removed(&home.join("kaldirilan")));

        let (pw, ph) = panel.size();
        let frame = rect(0.0, 0.0, pw as f64, ph as f64);
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable;
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false)
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(t("My Fellows, Ayarlar")));
        window.setAcceptsMouseMovedEvents(true);
        let view = PanelView::new(mtm, frame);
        ours(&view);
        window.setContentView(Some(&view));
        window.makeFirstResponder(Some(&view));
        window.center();

        let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        if let Some(b) = status.button(mtm) {
            let png = NSData::with_bytes(include_bytes!("../ikon/icon.png"));
            if let Some(i) = NSImage::initWithData(NSImage::alloc(), &png) {
                i.setSize(CGSize::new(18.0, 18.0));
                b.setImage(Some(&i));
            }
        }
        let trial = std::env::var("MY_FELLOWS_TRIAL").ok().and_then(|s| s.parse().ok()).map(|s| (Instant::now(), s));
        let check_at = (desk.settings.update_check && trial.is_none()).then(|| Instant::now() + Duration::from_secs(20));
        let mut a = App {
            mtm,
            root,
            desk,
            panel,
            floor: overlay(mtm),
            toy: overlay(mtm),
            toy_at: None,
            tiles: Tiles::default(),
            layers: HashMap::new(),
            updater: Updater::new(),
            check_at,
            update: State::Idle,
            window,
            status,
            hands: Hands::new(mtm),
            timer: None,
            tick_ms: 0,
            last: Instant::now(),
            slow_ms: 0,
            seen: None,
            trial,
            ticks: 0,
            busy: Duration::ZERO,
            pictures: 0,
            pace: Default::default(),
            drew: false,
        };
        a.build_menu();
        a.beat(TICK.1);
        if first && trial.is_none() {
            a.open_settings();
        }
        a
    }

    fn desk(root: &std::path::Path, settings: Settings, area: NSRect, px: f64) -> Desk {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs());
        Desk::new(root, settings, (area.size.width * px) as i32, (area.size.height * px) as i32, seed)
    }

    /// The timer. It also runs while a menu is open or a window is dragged.
    fn beat(&mut self, ms: u32) {
        if self.tick_ms == ms {
            return;
        }
        if let Some(t) = self.timer.take() {
            t.invalidate();
        }
        self.tick_ms = ms;
        unsafe {
            let t = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(ms as f64 / 1000.0, &self.hands, sel!(tick:), None, true);
            NSRunLoop::currentRunLoop().addTimer_forMode(&t, NSRunLoopCommonModes);
            self.timer = Some(t);
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_millis().min(100) as u32;
        let (sum, n) = &mut self.pace[self.drew as usize];
        *sum += now.duration_since(self.last);
        *n += 1;
        self.drew = false;
        self.last = now;
        self.ticks += 1;
        let (area, px) = work_area(self.mtm);
        self.desk.set_screen_scale(px as f32);
        self.desk.resize((area.size.width * px) as i32, (area.size.height * px) as i32);
        let m = NSEvent::mouseLocation();
        let top = area.origin.y + area.size.height;
        let (minute, weekday, date) = system::clock();
        let input = Input {
            cursor: (((m.x - area.origin.x) * px) as i32, ((top - m.y) * px) as i32),
            down: BUTTON.with(|b| b.borrow_mut().look(NSEvent::pressedMouseButtons() & 1 == 1)),
            minute,
            weekday,
            date,
            battery: system::battery(),
            app: None,
        };
        self.desk.tick(dt, &input);
        if let Some(n) = self.desk.note.take() {
            let said = n.text(|k| self.desk.shown_name(k));
            self.panel.set_together_status(&said);
        }
        if self.desk.tryout.cycle_ended() {
            self.panel.set_cycling(false);
        }
        self.panel.set_active_mode(self.desk.mode());

        // A picture and its window have to change in the same moment.
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        let place = |p: &Picture| {
            let (w, h) = (p.w as f64 / px, p.h as f64 / px);
            rect(area.origin.x + p.x as f64 / px, top - p.y as f64 / px - h, w, h)
        };
        let hidden = self.desk.hidden();
        if hidden {
            self.floor.orderOut(None);
        } else if let Some(p) = self.desk.picture() {
            if self.floor.frame() != area {
                self.floor.setFrame_display(area, false);
                self.tiles.forget();
                self.layers.drain().for_each(|(_, l)| l.removeFromSuperlayer());
            }
            for tile in self.tiles.changed(p) {
                self.lay(tile, px);
                self.drew = true;
            }
            self.pictures += self.drew as u64;
        }
        if !hidden && !self.floor.isVisible() {
            self.floor.orderFrontRegardless();
        }
        let toy = self.desk.ball_picture().filter(|_| !hidden);
        if toy != self.toy_at {
            match &toy {
                Some(p) => {
                    self.toy.setFrame_display(place(p), false);
                    if let Some(i) = image(&p.bgra, p.w, p.h) {
                        show(&self.toy, &i);
                    }
                    self.toy.orderFrontRegardless();
                }
                None => self.toy.orderOut(None),
            }
            self.toy_at = toy;
        }
        CATransaction::commit();
        self.floor.setIgnoresMouseEvents(!self.desk.touchable());
        self.toy.setIgnoresMouseEvents(!self.desk.ball_touchable());

        self.show_panel();
        self.beat(if self.desk.is_lively() { TICK.0 } else { TICK.1 });
        self.slow_ms += dt;
        if self.slow_ms >= 3000 {
            self.slow_ms = 0;
            self.look_for_characters();
        }
        self.look_for_update();
        if self.check_at.is_some_and(|t| now >= t) {
            self.check_at = None;
            self.updater.go();
        }
        self.busy += now.elapsed();
        if let Some((start, secs)) = self.trial {
            if start.elapsed() > Duration::from_secs(secs / 2) && !self.window.isVisible() {
                self.open_settings();
            }
            if start.elapsed() > Duration::from_secs(secs) {
                system::log(&format!("trial over: {} ticks of {} ms ({} ms of work), {} pictures; from tick to tick {} ms with nothing new, {} ms after a picture; floor {:?}, screen {area:?} at {px}", self.ticks, start.elapsed().as_millis() as u64 / self.ticks, self.busy.as_millis() as u64 / self.ticks, self.pictures, pace(self.pace[0]), pace(self.pace[1]), self.floor.frame()));
                std::process::exit(if self.pictures > 0 && self.floor.isVisible() { 0 } else { 1 });
            }
        }
    }

    /// One piece of the floor.
    fn lay(&mut self, tile: Tile, px: f64) {
        let key = (tile.col, tile.row);
        let Some(bgra) = tile.bgra else {
            if let Some(l) = self.layers.remove(&key) {
                l.removeFromSuperlayer();
            }
            return;
        };
        let Some(img) = image(&bgra, tile.w, tile.h) else { return };
        let Some(floor) = self.floor.contentView().and_then(|v| v.layer()) else { return };
        let layer = self.layers.entry(key).or_insert_with(|| {
            let l = CALayer::new();
            let side = SIDE as f64 / px;
            l.setFrame(rect(tile.col as f64 * side, tile.row as f64 * side, tile.w as f64 / px, tile.h as f64 / px));
            l.setMagnificationFilter(unsafe { kCAFilterNearest });
            floor.addSublayer(&l);
            l
        });
        let obj: &AnyObject = (*img).as_ref();
        unsafe { layer.setContents(Some(obj)) };
    }

    /// The updater works in the background; here its news come to the window and the menu.
    fn look_for_update(&mut self) {
        let now = self.updater.state();
        if now == self.update {
            return;
        }
        if let State::Failed(why) = &now {
            system::log(why);
        }
        self.panel.set_update_status(&now.text());
        self.update = now.clone();
        self.build_menu();
        if let State::Ready(app) = now {
            self.save();
            update::open_after_us(&app);
            NSApplication::sharedApplication(self.mtm).terminate(None);
        }
    }

    fn show_panel(&mut self) {
        if !self.window.isVisible() || !self.panel.take_dirty() {
            return;
        }
        let (buf, w, h) = self.panel.render(self.window.backingScaleFactor() as f32);
        if let Some(i) = image(buf, w, h) {
            show(&self.window, &i);
        }
    }

    fn open_settings(&mut self) {
        self.panel.sync(&self.desk.settings, system::starts_at_login()); // and it is drawn anew
        #[allow(deprecated)]
        NSApplication::sharedApplication(self.mtm).activateIgnoringOtherApps(true);
        self.window.makeKeyAndOrderFront(None);
        self.show_panel();
    }

    fn save(&self) {
        if let Err(e) = self.desk.settings.save(&system::home_dir().join("ayarlar.json")) {
            system::log(&format!("the settings could not be saved: {e}"));
        }
    }

    fn on_panel(&mut self, e: PanelEvent) {
        let settings = self.panel.settings().clone();
        let language = settings.language != self.desk.settings.language;
        match self.desk.on_event(e, &settings) {
            None => {
                self.save();
                if language {
                    set_english(settings.language.is_english(system_is_turkish()));
                    self.window.setTitle(&NSString::from_str(t("My Fellows, Ayarlar")));
                    self.panel.set_cats(&self.desk.infos());
                    self.panel.set_thumbs(&self.desk.thumbs());
                    self.panel.sync(&settings, system::starts_at_login());
                }
                self.build_menu();
            }
            Some(e) => self.on_files(e),
        }
    }

    /// What needs more than the desk.
    fn on_files(&mut self, e: PanelEvent) {
        let home = system::home_dir();
        let key = |i: usize| self.desk.cats.get(i).map(|c| c.name.clone());
        let done = match e {
            PanelEvent::Autostart(on) => {
                if let Err(e) = system::start_at_login(on) {
                    system::log(&format!("start at login: {e}"));
                }
                self.panel.sync(&self.desk.settings, system::starts_at_login());
                return;
            }
            PanelEvent::UpdateNow => {
                self.updater.go();
                return;
            }
            PanelEvent::AddCharacter => {
                let dir = home.join("karakterler");
                let _ = std::fs::create_dir_all(&dir);
                system::open(dir.as_os_str());
                return;
            }
            PanelEvent::Export(i) => {
                let Some(k) = key(i) else { return };
                let dir = home.join("disa-aktarilan");
                let _ = std::fs::create_dir_all(&dir);
                let r = karakter::export(&self.root, &k, &dir.join(format!("{k}.karakter")));
                system::open(dir.as_os_str());
                r.map(|_| false)
            }
            PanelEvent::Remove(i) => {
                let Some(k) = key(i) else { return };
                karakter::move_export_aside(&home.join("karakterler"), &k, &home.join("kaldirilan"));
                karakter::remove(&self.root, &k, &home.join("kaldirilan")).map(|_| true)
            }
            PanelEvent::Restore(name) => karakter::restore(&home.join("kaldirilan"), &name, &self.root).map(|_| true),
            // Not here yet: placing objects by hand.
            _ => return,
        };
        match done {
            Ok(true) => self.reload(),
            Ok(false) => {}
            Err(e) => self.panel.set_add_status(&e),
        }
    }

    /// New files in the folder for characters are taken in.
    fn look_for_characters(&mut self) {
        let dir = system::home_dir().join("karakterler");
        let changed = std::fs::metadata(&dir).and_then(|m| m.modified()).ok();
        if changed == self.seen {
            return;
        }
        self.seen = changed;
        let r = karakter::import_dir(&dir, &self.root);
        if r.iter().any(|r| matches!(r.status, karakter::ImportStatus::Imported)) {
            self.reload();
        }
        if let Some(remark) = r.iter().find_map(|r| r.remark()) {
            self.panel.set_add_status(&remark);
        }
        if let Some(why) = r.iter().find_map(|r| if let karakter::ImportStatus::Rejected(w) = &r.status { Some(w) } else { None }) {
            self.panel.set_add_status(why);
            self.seen = None; // perhaps it was still being copied
        }
    }

    /// The characters have changed: everybody starts again.
    fn reload(&mut self) {
        let (area, px) = work_area(self.mtm);
        self.desk = App::desk(&self.root, self.desk.settings.clone(), area, px);
        self.panel.set_cats(&self.desk.infos());
        self.panel.set_thumbs(&self.desk.thumbs());
        self.panel.set_removed(karakter::list_removed(&system::home_dir().join("kaldirilan")));
        self.panel.sync(&self.desk.settings, system::starts_at_login());
        self.save();
        self.build_menu();
    }

    fn choose(&mut self, tag: isize) {
        match tag {
            SETTINGS => return self.open_settings(),
            TESTS => {
                self.panel.set_tab(Tab::Sahneler);
                return self.open_settings();
            }
            UPDATE => return self.updater.go(),
            _ => {}
        }
        let mut s = self.desk.settings.clone();
        match tag {
            AUTO => s.mode = None,
            k if k >= MODE => s.mode = s.modes.get((k - MODE) as usize).map(|m| m.name.clone()),
            k => {
                let Some(c) = self.desk.cats.get(k as usize) else { return };
                let on = s.cat(&c.name).enabled;
                s.cat_mut(&c.name.clone()).enabled = !on;
            }
        }
        self.panel.sync(&s, system::starts_at_login());
        self.on_panel(PanelEvent::ModeSelect(s.mode.clone()));
    }

    fn build_menu(&self) {
        let menu = NSMenu::new(self.mtm);
        let add = |text: &str, tag: isize, on: bool, face: Option<Thumb>| {
            let i = NSMenuItem::new(self.mtm);
            i.setTitle(&NSString::from_str(text));
            i.setTag(tag);
            i.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
            if let Some(p) = face.and_then(|f| picture(&f.square())) {
                p.setSize(CGSize::new(22.0, 22.0));
                i.setImage(Some(&p));
            }
            unsafe {
                i.setTarget(Some(&self.hands));
                i.setAction(Some(sel!(choose:)));
            }
            menu.addItem(&i);
        };
        let line = || menu.addItem(&NSMenuItem::separatorItem(self.mtm));
        let s = &self.desk.settings;
        for ((i, c), face) in self.desk.cats.iter().enumerate().zip(self.desk.thumbs()) {
            add(&self.desk.names[i], i as isize, s.cat(&c.name).enabled, face);
        }
        line();
        add(t("Otomatik"), AUTO, s.mode.is_none(), None);
        for (i, m) in s.modes.iter().enumerate() {
            add(t(&m.name), MODE + i as isize, s.mode.as_ref() == Some(&m.name), None);
        }
        line();
        add(t("Ayarlar..."), SETTINGS, false, None);
        add(t("Sahne oynat..."), TESTS, false, None);
        line();
        match &self.update {
            State::Idle | State::UpToDate | State::Failed(_) => add(t("Güncellemeleri denetle"), UPDATE, false, None),
            s => add(&s.text(), UPDATE, false, None),
        }
        add(t("Çıkış"), QUIT, false, None);
        self.status.setMenu(Some(&menu));
    }
}

fn pace(p: (Duration, u32)) -> u128 {
    p.0.as_millis() / p.1.max(1) as u128
}

/// `MY_FELLOWS_TRY_UPDATE`: puts the app of this zip into the place of the running one, as an update does (mac.yml).
fn try_update(zip: &std::ffi::OsStr) {
    use sha2::{Digest, Sha256};
    let done = std::fs::read(zip).map_err(|e| e.to_string()).and_then(|z| {
        let sum: String = Sha256::digest(&z).iter().map(|b| format!("{b:02x}")).collect();
        let app = update::bundle(&std::env::current_exe().map_err(|e| e.to_string())?)?;
        update::install(&z, &sum, &app).map(|()| app)
    });
    match done {
        Ok(app) => update::open_after_us(&app),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

pub fn run() {
    if let Some(zip) = std::env::var_os("MY_FELLOWS_TRY_UPDATE") {
        std::env::remove_var("MY_FELLOWS_TRY_UPDATE");
        return try_update(&zip);
    }
    let mtm = MainThreadMarker::new().expect("main thread");
    let _ = std::fs::create_dir_all(system::home_dir());
    let Some(_lock) = system::only_one() else { return };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.finishLaunching();
    system::watch_battery();
    // We are never in front, and macOS slows the timers of such programs down to a stutter.
    let _awake = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep | NSActivityOptions::LatencyCritical,
        &NSString::from_str("The pets move"),
    );
    let a = App::new(mtm);
    if a.trial.is_some() {
        // A busy machine wakes everybody late: without this number a slow trial run says nothing about the app.
        std::thread::spawn(|| {
            let start = Instant::now();
            (0..100).for_each(|_| std::thread::sleep(Duration::from_millis(33)));
            system::log(&format!("this machine sleeps {} ms when asked for 33", start.elapsed().as_millis() / 100));
        });
    }
    APP.with(|slot| *slot.borrow_mut() = Some(a));
    app.run();
}
