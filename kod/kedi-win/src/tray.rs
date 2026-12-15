//! Sistem tepsisi simgesi ve menüsü. Ayarlar ayrı bir pencerede (settings_win.rs).
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, CheckMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCmd {
    TogglePause,
    ToggleHide,
    OpenSettings,
    /// Test modunu aç/kapat (hızlı süreler ve klip günlüğü).
    ToggleTest,
    /// Mod seçimi: `None` otomatik (kurallara göre), `Some(sıra)` elle seçilen modun sırası.
    Mode(Option<usize>),
    /// (kedi sırası, eylem): eylemi hemen başlat.
    Trigger(usize, &'static str),
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    pause: MenuItem,
    hide: MenuItem,
    settings: MenuItem,
    test: CheckMenuItem,
    /// Otomatik + her mod: (öğe, mod sırası).
    modes: Vec<(CheckMenuItem, Option<usize>)>,
    triggers: Vec<(MenuItem, usize, &'static str)>,
    quit: MenuItem,
}

impl Tray {
    /// `rgba`: simge görüntüsü (genişlik x yükseklik x 4 bayt).
    /// `cat_names`: Test menüsünde görünen adlar ("Hanım").
    pub fn new(rgba: Vec<u8>, w: u32, h: u32, cat_names: &[String], mode_names: &[String]) -> Result<Tray, String> {
        let icon = Icon::from_rgba(rgba, w, h).map_err(|e| e.to_string())?;
        let pause = MenuItem::new("Duraklat", true, None);
        let hide = MenuItem::new("Gizle", true, None);
        let settings = MenuItem::new("Ayarlar...", true, None);

        // Test: geliştirme araçları.
        let test = CheckMenuItem::new("Test modu", true, false, None);
        let test_menu = Submenu::new("Eylem başlat", true);
        let mut triggers: Vec<(MenuItem, usize, &'static str)> = Vec::new();
        for (i, name) in cat_names.iter().enumerate() {
            let sub = Submenu::new(name, true);
            for (label, action) in [
                ("Yürü", "walk"),
                ("Koş", "run"),
                ("Pati vur", "swat"),
                ("Gerin", "stretch"),
                ("Esne", "yawn"),
                ("Yuvarlan", "roll"),
                ("Uyu", "sleep"),
                ("Uyandır / okşa", "wake"),
                ("Uç", "fly"),
                ("Ateş püskürt", "fire"),
                ("Kanat çırp", "flap"),
            ] {
                let item = MenuItem::new(label, true, None);
                sub.append(&item).map_err(|e| e.to_string())?;
                triggers.push((item, i, action));
            }
            test_menu.append(&sub).map_err(|e| e.to_string())?;
        }

        // Mod: Otomatik (kurallara göre) ya da elle seçilen mod.
        let mode_menu = Submenu::new("Mod", true);
        let mut modes: Vec<(CheckMenuItem, Option<usize>)> = Vec::new();
        let auto = CheckMenuItem::new("Otomatik", true, true, None);
        mode_menu.append(&auto).map_err(|e| e.to_string())?;
        modes.push((auto, None));
        for (i, n) in mode_names.iter().enumerate() {
            let it = CheckMenuItem::new(n, true, false, None);
            mode_menu.append(&it).map_err(|e| e.to_string())?;
            modes.push((it, Some(i)));
        }

        let quit = MenuItem::new("Çıkış", true, None);
        let menu = Menu::new();
        menu.append_items(&[
            &settings,
            &PredefinedMenuItem::separator(),
            &mode_menu,
            &pause,
            &hide,
            &PredefinedMenuItem::separator(),
            &test,
            &test_menu,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .map_err(|e| e.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Kedi Masaüstü")
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Tray {
            _icon: tray,
            pause,
            hide,
            settings,
            test,
            modes,
            triggers,
            quit,
        })
    }

    pub fn set_paused_label(&self, paused: bool) {
        self.pause
            .set_text(if paused { "Devam" } else { "Duraklat" });
    }

    pub fn set_hidden_label(&self, hidden: bool) {
        self.hide.set_text(if hidden { "Göster" } else { "Gizle" });
    }

    /// Seçili modu işaretler (`None`: Otomatik).
    pub fn set_mode_checked(&self, sel: Option<usize>) {
        for (item, idx) in &self.modes {
            item.set_checked(*idx == sel);
        }
    }

    pub fn poll(&self) -> Option<TrayCmd> {
        let ev = MenuEvent::receiver().try_recv().ok()?;
        let id = ev.id;
        if id == *self.pause.id() {
            Some(TrayCmd::TogglePause)
        } else if id == *self.hide.id() {
            Some(TrayCmd::ToggleHide)
        } else if id == *self.settings.id() {
            Some(TrayCmd::OpenSettings)
        } else if id == *self.test.id() {
            Some(TrayCmd::ToggleTest)
        } else if let Some((_, idx)) = self.modes.iter().find(|(m, _)| id == *m.id()) {
            Some(TrayCmd::Mode(*idx))
        } else if let Some((_, i, a)) = self.triggers.iter().find(|(m, _, _)| id == *m.id()) {
            Some(TrayCmd::Trigger(*i, *a))
        } else if id == *self.quit.id() {
            Some(TrayCmd::Quit)
        } else {
            None
        }
    }

    pub fn test_checked(&self) -> bool {
        self.test.is_checked()
    }
}
