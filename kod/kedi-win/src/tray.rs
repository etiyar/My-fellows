//! The icon in the system tray. A left click opens the settings window, a right click the small dark menu (tray_menu.rs).
use crate::tray_menu;
use kedi_core::menu::Row;
use kedi_core::dil::t;
use kedi_core::pet::Thumb;
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// The second half of a double click opens nothing again.
const SAME_CLICK: Duration = Duration::from_millis(700);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCmd {
    TogglePause,
    ToggleHide,
    OpenSettings,
    /// Ayar penceresini "Dene" sekmesinde aç.
    OpenTests,
    /// Obje düzenleme kipini aç/kapat.
    ToggleEditObjects,
    /// Güncelleme öğesi: yeni sürüm bulunduysa indirip kurar, yoksa denetler.
    Update,
    Quit,
    /// Karakteri (ayar panelindeki sırasıyla) aç/kapat.
    Cat(usize),
    /// Mod seç; `None` otomatik.
    Mode(Option<usize>),
}

pub struct Tray {
    _icon: TrayIcon,
    /// The last left click.
    clicked: Cell<Option<Instant>>,
    paused: Cell<bool>,
    hidden: Cell<bool>,
    edit: Cell<bool>,
    /// Güncelleme satırının yazısı; boşsa varsayılan.
    update: RefCell<String>,
    /// Son açılan menünün satır sırasına karşılık gelen komutlar.
    komutlar: RefCell<Vec<Vec<TrayCmd>>>,
    /// The pets: (portrait, name, on).
    cats: RefCell<Vec<(Option<Thumb>, String, bool)>>,
    /// Mod adları ve seçili olan (`None` otomatik).
    modes: RefCell<(Vec<String>, Option<usize>)>,
}

impl Tray {
    /// `rgba`: simge görüntüsü (genişlik x yükseklik x 4 bayt).
    pub fn new(rgba: Vec<u8>, w: u32, h: u32) -> Result<Tray, String> {
        let icon = Icon::from_rgba(rgba, w, h).map_err(|e| e.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("My Fellows")
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Tray {
            _icon: tray,
            clicked: Cell::new(None),
            paused: Cell::new(false),
            hidden: Cell::new(false),
            edit: Cell::new(false),
            update: RefCell::new(String::new()),
            komutlar: RefCell::new(Vec::new()),
            cats: RefCell::new(Vec::new()),
            modes: RefCell::new((Vec::new(), None)),
        })
    }

    fn satirlar(&self) -> (Vec<Row>, Vec<Vec<TrayCmd>>) {
        let guncelle = self.update.borrow().clone();
        let guncelle = if guncelle.is_empty() { t("Güncellemeleri denetle").to_string() } else { guncelle };
        let oge = |s: &str, c: TrayCmd| (Row::Item(s.to_string()), vec![c]);
        let ayirici = || (Row::Line, Vec::new());
        let cats = self.cats.borrow();
        let (adlar, secili) = &*self.modes.borrow();
        let mut modlar = vec![(t("Otomatik").to_string(), secili.is_none())];
        modlar.extend(adlar.iter().enumerate().map(|(i, m)| (t(m).to_string(), *secili == Some(i))));
        let mod_komut = std::iter::once(None).chain((0..adlar.len()).map(Some)).map(TrayCmd::Mode).collect();
        [
            (Row::Pets(cats.clone()), (0..cats.len()).map(TrayCmd::Cat).collect()),
            (Row::Pick("Mod", modlar), mod_komut),
            ayirici(),
            oge(t("Ayarlar..."), TrayCmd::OpenSettings),
            oge(t("Sahne oynat..."), TrayCmd::OpenTests),
            (Row::Switch(t("Objeleri düzenle").to_string(), self.edit.get()), vec![TrayCmd::ToggleEditObjects]),
            ayirici(),
            oge(t(if self.paused.get() { "Devam" } else { "Duraklat" }), TrayCmd::TogglePause),
            oge(t(if self.hidden.get() { "Göster" } else { "Gizle" }), TrayCmd::ToggleHide),
            ayirici(),
            oge(&guncelle, TrayCmd::Update),
            oge(t("Çıkış"), TrayCmd::Quit),
        ]
        .into_iter()
        .unzip()
    }

    /// Karakter ve mod düğmelerinin durumu; açık menü de yenilenir.
    pub fn set_state(&self, cats: Vec<(Option<Thumb>, String, bool)>, modes: Vec<String>, secili: Option<usize>) {
        *self.cats.borrow_mut() = cats;
        *self.modes.borrow_mut() = (modes, secili);
        let (satirlar, komutlar) = self.satirlar();
        *self.komutlar.borrow_mut() = komutlar;
        tray_menu::guncelle(satirlar);
    }

    fn menu_ac(&self) {
        let (satirlar, komutlar) = self.satirlar();
        *self.komutlar.borrow_mut() = komutlar;
        tray_menu::ac(satirlar);
    }

    pub fn set_paused_label(&self, paused: bool) {
        self.paused.set(paused);
    }

    pub fn set_hidden_label(&self, hidden: bool) {
        self.hidden.set(hidden);
    }

    /// Güncelleme satırının yazısı ("Yeni sürüm var: v0.3.1 (indir ve kur)").
    pub fn set_update_label(&self, text: &str) {
        *self.update.borrow_mut() = text.to_string();
    }

    /// Obje düzenleme işareti (panelden açılınca menü de eşlensin).
    pub fn set_edit_objects_checked(&self, on: bool) {
        self.edit.set(on);
    }

    pub fn poll(&self) -> Option<TrayCmd> {
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            match e {
                TrayIconEvent::Click { button: MouseButton::Right, button_state: MouseButtonState::Up, .. } => self.menu_ac(),
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                    if self.clicked.replace(Some(Instant::now())).is_none_or(|t| t.elapsed() > SAME_CLICK) {
                        return Some(TrayCmd::OpenSettings);
                    }
                }
                _ => {}
            }
        }
        let (i, j) = tray_menu::poll()?;
        let c = self.komutlar.borrow().get(i).and_then(|k| k.get(j)).copied();
        if c == Some(TrayCmd::ToggleEditObjects) {
            self.edit.set(!self.edit.get());
        }
        c
    }
}
