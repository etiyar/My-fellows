//! What the settings window looks like: a list of pages on the left, cards with one setting per row on the right.
//! Sizes are in units (one pixel on a screen at 100 %); `render` draws them at the scale of the screen.
use super::*;
use crate::typo::{fit, width, wrap, Canvas, Face, Rgb};

pub(super) const W: i32 = 900;
pub(super) const H: i32 = 640;
const SIDE: i32 = 212;
/// The cards.
const X: i32 = SIDE + 28;
const RIGHT: i32 = W - 32;
const CARD_W: i32 = RIGHT - X;
/// Text inside a card.
const IX: i32 = X + 18;
const IR: i32 = RIGHT - 18;
pub(super) const TOP: i32 = 84;
const ROW: i32 = 46;
const ROW_TALL: i32 = 58;
pub(super) const CTRL_H: i32 = 28;
/// The picture in the button of a scene.
const ICON: i32 = 32;
const SMALL: f32 = 12.0;
const BODY: f32 = 14.0;

pub(crate) const BG: Rgb = (24, 24, 27);
pub(crate) const SIDE_BG: Rgb = (18, 18, 20);
pub(crate) const CARD: Rgb = (34, 34, 38);
pub(crate) const LINE: Rgb = (50, 50, 56);
pub(crate) const INK: Rgb = (236, 236, 240);
pub(crate) const SOFT: Rgb = (166, 166, 176);
pub(crate) const FAINT: Rgb = (112, 112, 122);
pub(crate) const FIELD: Rgb = (50, 50, 56);
pub(crate) const FIELD_HOVER: Rgb = (66, 66, 74);
pub(crate) const PICK: Rgb = (44, 40, 38);
pub(crate) const ACCENT: Rgb = (242, 140, 40);
pub(crate) const ACCENT_HOVER: Rgb = (255, 160, 72);
/// Dark on orange: white would not be readable (measured in tests/panel.rs).
pub(crate) const ON_ACCENT: Rgb = (28, 20, 12);
const DANGER: Rgb = (236, 104, 96);

/// How a widget is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Look {
    Nav,
    /// A line of the mode list in the side bar.
    Mode,
    Toggle,
    /// One of several choices in a row.
    Choice,
    /// A choice that can be on or off by itself.
    Tag,
    Button,
    Main,
    Danger,
    /// A small round button of a stepper.
    Step,
    Slider,
    /// A pet at the top of its page.
    Pet(usize),
    /// A scene that can be played; `true`: somebody is missing.
    Scene(bool),
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Style {
    Title,
    Head,
    Body,
    Soft,
    Note,
}

impl Style {
    fn font(self) -> (f32, Face, Rgb) {
        match self {
            Style::Title => (24.0, Face::Bold, INK),
            Style::Head => (15.0, Face::Bold, INK),
            Style::Body => (BODY, Face::Regular, INK),
            Style::Soft => (SMALL, Face::Regular, SOFT),
            Style::Note => (SMALL, Face::Regular, ACCENT_HOVER),
        }
    }
}

/// Width of a label on a button, in whole units.
fn tw(s: &str, size: f32, face: Face) -> i32 {
    width(s, size, face).ceil() as i32
}

fn button_w(label: &str) -> i32 {
    tw(t(label), 13.0, Face::Bold) + 28
}

fn choice_w(label: &str) -> i32 {
    (tw(t(label), 13.0, Face::Regular) + 22).max(34)
}

impl Panel {
    // ---- Layout ----

    fn text(&mut self, x: i32, mid: i32, s: &str, style: Style) {
        self.raw_text(x, mid, t(s), style);
    }

    /// Not translated: names, numbers.
    fn raw_text(&mut self, x: i32, mid: i32, s: &str, style: Style) {
        self.texts.push(Text { x, mid, s: s.to_string(), style, fixed: self.fixed });
    }

    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, x: i32, y: i32, w: i32, h: i32, look: Look, kind: Kind, label: &str) {
        self.widgets.push(Widget { x, y, w, h, look, kind, label: t(label).to_string(), sub: String::new(), fixed: self.fixed });
    }

    fn paragraph(&mut self, x: i32, y: i32, s: &str, style: Style, most: i32) -> i32 {
        let (size, face, _) = style.font();
        let mut y = y;
        for l in wrap(t(s), size, face, most as f32) {
            self.raw_text(x, y + 9, &l, style);
            y += 18;
        }
        y
    }

    /// Opens a card with a heading (none: ""). Returns where its rows begin.
    fn card(&mut self, y: i32, head: &str) -> i32 {
        self.cards.push(Card { y, h: 0 });
        self.first_row = true;
        if head.is_empty() {
            return y + 4;
        }
        self.text(IX, y + 24, head, Style::Head);
        y + 42
    }

    fn card_end(&mut self, y: i32) -> i32 {
        if let Some(c) = self.cards.last_mut() {
            c.h = y + 4 - c.y;
        }
        y + 4 + 14
    }

    /// A new row: its line, its name and what it does. Returns (middle of the row, next row).
    fn row(&mut self, y: i32, name: &str, about: &str) -> (i32, i32) {
        if !std::mem::take(&mut self.first_row) {
            self.lines.push(y);
        }
        let h = if about.is_empty() { ROW } else { ROW_TALL };
        if about.is_empty() {
            self.text(IX, y + h / 2, name, Style::Body);
        } else {
            self.text(IX, y + h / 2 - 10, name, Style::Body);
            self.text(IX, y + h / 2 + 10, about, Style::Soft);
        }
        (y + h / 2, y + h)
    }

    fn toggle_row(&mut self, y: i32, name: &str, about: &str, kind: Kind) -> i32 {
        let (mid, next) = self.row(y, name, about);
        // The whole row can be pressed.
        self.add(IX - 8, y + 3, IR - IX + 16, next - y - 6, Look::Toggle, kind, "");
        let _ = mid;
        next
    }

    fn button_row(&mut self, y: i32, name: &str, about: &str, look: Look, kind: Kind, label: &str) -> i32 {
        let (mid, next) = self.row(y, name, about);
        let w = button_w(label);
        self.add(IR - w, mid - CTRL_H / 2, w, CTRL_H, look, kind, label);
        next
    }

    /// Choices next to the name, or below it when they need more room.
    fn choice_row(&mut self, y: i32, name: &str, about: &str, items: &[(Kind, String)]) -> i32 {
        let (mid, next) = self.row(y, name, about);
        let all: i32 = items.iter().map(|i| choice_w(&i.1)).sum();
        let (size, face, _) = Style::Body.font();
        let taken = tw(t(name), size, face).max(if about.is_empty() { 0 } else { tw(t(about), SMALL, Face::Regular) });
        if all <= IR - IX - taken - 24 {
            self.choices(IR - all, mid - CTRL_H / 2, IR, Look::Choice, items);
            return next;
        }
        self.choices(IX, next - 6, IR, Look::Choice, items) + 12
    }

    /// Lays them in a row (with a gap for buttons and tags), breaks at `right`. Returns the lower edge.
    fn choices(&mut self, x0: i32, y: i32, right: i32, look: Look, items: &[(Kind, String)]) -> i32 {
        let gap = if look == Look::Choice { 0 } else { 8 };
        let (mut x, mut y) = (x0, y);
        for (kind, label) in items {
            let w = if look == Look::Choice { choice_w(label) } else { button_w(label) };
            if x + w > right && x > x0 {
                (x, y) = (x0, y + CTRL_H + 8);
            }
            self.add(x, y, w, CTRL_H, look, kind.clone(), label);
            x += w + gap;
        }
        y + CTRL_H
    }

    /// `-` value `+`, its right end at `right`. Returns its left end.
    fn stepper(&mut self, right: i32, mid: i32, minus: Kind, plus: Kind, value: &str) -> i32 {
        let x = right - 112;
        self.add(x, mid - CTRL_H / 2, 30, CTRL_H, Look::Step, minus, "-");
        self.add(right - 30, mid - CTRL_H / 2, 30, CTRL_H, Look::Step, plus, "+");
        let (size, face, _) = Style::Body.font();
        self.raw_text(x + 56 - tw(value, size, face) / 2, mid, value, Style::Body);
        x
    }

    fn step_row(&mut self, y: i32, name: &str, about: &str, minus: Kind, plus: Kind, value: &str) -> i32 {
        let (mid, next) = self.row(y, name, about);
        self.stepper(IR, mid, minus, plus, value);
        next
    }

    fn freq_items(mk: impl Fn(Frequency) -> Kind) -> Vec<(Kind, String)> {
        FREQ_LIST.iter().map(|(l, f)| (mk(*f), l.to_string())).collect()
    }

    /// Follows the general size, or has one of its own.
    fn size_items(mk: impl Fn(Option<u16>) -> Kind) -> Vec<(Kind, String)> {
        std::iter::once((mk(None), "Genel".to_string())).chain(SIZE_STEPS.iter().map(|p| (mk(Some(*p)), format!("{p}%")))).collect()
    }

    pub(super) fn relayout(&mut self) {
        self.widgets.clear();
        self.texts.clear();
        self.cards.clear();
        self.lines.clear();
        self.sel = self.sel.min(self.cats.len().saturating_sub(1));

        self.fixed = true;
        self.raw_text(24, 34, "My Fellows", Style::Head);
        let mut y = 62;
        for t in Tab::ALL {
            self.add(12, y, SIDE - 24, 36, Look::Nav, Kind::Tab(t), t.label());
            y += 40;
        }
        // The mode is needed on every page.
        let modes = self.settings.modes.clone();
        // Many modes of one's own: the rows move closer together.
        let rows = (modes.len() as i32 + 1).min(17);
        let row = (300 / rows).min(28);
        let mut y = H - 20 - row * rows;
        self.text(24, y - 34, "Mod", Style::Head);
        let now = tf("Şu an: {}", &[t(&self.active_mode)]);
        self.raw_text(24, y - 14, &fit(&now, SMALL, Face::Regular, (SIDE - 48) as f32), Style::Note);
        for m in std::iter::once(None).chain(modes.iter().map(|m| Some(m.name.clone()))).take(rows as usize) {
            let l = m.clone().unwrap_or_else(|| "Otomatik".to_string());
            self.add(12, y, SIDE - 24, row, Look::Mode, Kind::QuickMode(m), &l);
            y += row;
        }
        self.text(X, 34, self.tab.label(), Style::Title);
        self.text(X, 62, self.tab.about(), Style::Soft);

        // From here on everything scrolls; 0 is the top of the page.
        self.fixed = false;
        self.content_h = match self.tab {
            Tab::Karakterler => self.pets_page(),
            Tab::Sahneler => self.scenes_page(),
            Tab::Ortam => self.world_page(),
            Tab::Modlar => self.modes_page(),
            Tab::Genel => self.general_page(),
        };
        self.scroll = self.scroll.clamp(0, self.max_scroll());
        self.dirty = true;
    }

    fn pets_page(&mut self) -> i32 {
        let mut y = 0;
        for (key, name) in self.char_updates.clone() {
            let ry = self.card(y, "");
            let ask = tf("{}: farklı bir sürüm geldi. Güncellensin mi?", &[&name]);
            let ry = self.paragraph(IX, ry + 8, &ask, Style::Body, IR - IX) + 8;
            self.add(IX, ry, button_w("Güncelle"), CTRL_H, Look::Main, Kind::CharacterUpdate(key.clone(), true), "Güncelle");
            self.add(IX + button_w("Güncelle") + 8, ry, button_w("Şimdi değil"), CTRL_H, Look::Button, Kind::CharacterUpdate(key, false), "Şimdi değil");
            y = self.card_end(ry + CTRL_H + 8);
        }
        let ry = self.card(y, "");
        let items: Vec<_> = SIZE_STEPS.iter().map(|p| (Kind::GeneralSize(*p), format!("{p}%"))).collect();
        let mut ry = self.choice_row(ry, "Genel boyut", "Karakterler, objeler, oyuncak ve hava buna uyar", &items);
        // Only while something has a size of its own.
        if self.settings.has_own_sizes() {
            ry = self.button_row(ry, "Hepsi genel boyuta dönsün", "", Look::Button, Kind::FollowSize, "Eşitle");
        }
        y = self.card_end(ry);
        // The pets, and a place to add one.
        let (tile, gap, per) = (118, 10, 5);
        for i in 0..=self.cats.len() {
            let (x, ty) = (X + (i as i32 % per) * (tile + gap), y + (i as i32 / per) * 112);
            if i < self.cats.len() {
                self.add(x, ty, tile, 102, Look::Pet(i), Kind::CatPick(i), "");
                let name = self.cats[i].name.clone(); // a name is never translated
                if let Some(w) = self.widgets.last_mut() {
                    w.label = fit(&name, 13.0, Face::Bold, (tile - 16) as f32);
                }
            } else {
                self.add(x, ty, tile, 102, Look::Pet(usize::MAX), Kind::AddCharacter, "Karakter ekle");
            }
        }
        y += (self.cats.len() as i32 / per + 1) * 112 + 4;
        for part in self.add_status.clone().lines() {
            y = self.paragraph(X, y, part, Style::Note, CARD_W) + 6;
        }
        if self.cats.is_empty() {
            self.text(X, y + 10, "Hiç karakter yok.", Style::Soft);
            y += 32;
        } else {
            y = self.pet_cards(self.sel, y);
        }
        let ry = self.card(y, "Ekle ve geri al");
        let mut ry = self.paragraph(IX, ry - 6, ADD_HINT, Style::Soft, IR - IX) + 6;
        if self.removed.is_empty() {
            self.text(IX, ry + 8, "Kaldırılan karakter yok.", Style::Soft);
            ry += 26;
        } else {
            self.first_row = false;
        }
        for name in self.removed.clone() {
            ry = self.button_row(ry, &name, "", Look::Button, Kind::Restore(name.clone()), "Geri al");
        }
        self.card_end(ry)
    }

    fn pet_cards(&mut self, ci: usize, y: i32) -> i32 {
        let cat = self.cats[ci].clone();
        let shown = self.cat_settings(ci).enabled;
        let mut ry = self.card(y, "");
        self.raw_text(IX, y + 24, &cat.name, Style::Head);
        ry += 38;
        ry = self.toggle_row(ry, "Masaüstünde göster", "", Kind::Enabled(ci));
        let items = Self::size_items(|p| Kind::Size(ci, p));
        ry = self.choice_row(ry, "Boyut", "", &items);
        if cat.can_fly {
            let items: Vec<_> = FlightArea::ALL.iter().map(|a| (Kind::Area(ci, *a), a.label().to_string())).collect();
            ry = self.choice_row(ry, "Hareket alanı", "Ne kadar yükseğe uçabilir", &items);
        }
        let y = self.card_end(ry);

        // Everything it can do, to try at once.
        let mut ry = self.card(y, "Dene");
        if shown {
            let items: Vec<_> = self.test_actions().into_iter().map(|(l, a)| (Kind::TestRun(a), l.to_string())).collect();
            ry = self.choices(IX, ry + 4, IR, Look::Button, &items) + 12;
            let l = if self.cycling { "Durdur" } else { "Hepsini sırayla dene" };
            self.add(IX, ry, button_w(l), CTRL_H, Look::Main, Kind::TestCycle, l);
            let said = fit(&self.together_status, SMALL, Face::Regular, (IR - IX - button_w(l) - 14) as f32);
            self.raw_text(IX + button_w(l) + 14, ry + CTRL_H / 2, &said, Style::Note);
            ry += CTRL_H + 10;
        } else {
            self.text(IX, ry + 12, "Denemek için önce masaüstünde göster.", Style::Soft);
            ry += 32;
        }
        let y = self.card_end(ry);

        let mut ry = self.card(y, "Huyu");
        let mut items: Vec<_> = Profile::PRESETS.iter().map(|p| (Kind::Profile(ci, *p), p.label().to_string())).collect();
        // Moving a slider makes the temperament "Özel": the choice stays visible.
        if self.cat_settings(ci).profile == Profile::Ozel {
            items.push((Kind::Profile(ci, Profile::Ozel), Profile::Ozel.label().to_string()));
        }
        ry = self.choice_row(ry, "Mizaç", "", &items);
        let key = format!("kedi:{}", cat.key);
        let open = self.details_open(&key);
        ry = self.button_row(ry, "İnce ayar", "Huyunu ve kendiliğinden yaptıklarını tek tek seç", Look::Button, Kind::Details(key), if open { "Kapat" } else { "Aç" });
        if open {
            for k in 0..Temperament::TRAIT_COUNT {
                self.text(IX, ry + 14, Temperament::TRAIT_LABELS[k], Style::Body);
                self.add(IX + 170, ry, IR - IX - 170 - 40, 28, Look::Slider, Kind::Slider(ci, k), "");
                ry += 32;
            }
            self.text(IX, ry + 16, "Kendiliğinden yaptıkları", Style::Soft);
            let items: Vec<_> = ACTION_LIST.iter().chain(ACTION_EXTRA.iter()).filter(|(_, a)| cat.can(a)).map(|(l, a)| (Kind::Action(ci, a), l.to_string())).collect();
            ry = self.choices(IX, ry + 32, IR, Look::Tag, &items) + 12;
        }
        let y = self.card_end(ry);

        let mut ry = self.card(y, "Dosyası");
        ry = self.button_row(ry, "Dışa aktar", "Paylaşmak için .karakter dosyası olarak kaydeder", Look::Button, Kind::Export(ci), "Kaydet");
        let l = if self.confirm == Some(Kind::Remove(ci)) { "Emin misin?" } else { "Kaldır" };
        ry = self.button_row(ry, "Karakteri kaldır", "Bu sayfanın altından geri alabilirsin", Look::Danger, Kind::Remove(ci), l);
        self.card_end(ry)
    }

    /// Scenes with their cast: (what a press asks for, name, who, somebody is missing).
    fn playable(&self) -> Vec<(Kind, String, String, bool)> {
        let on = |k: &str| self.cats.iter().any(|c| c.key == k && self.settings.cat(k).enabled);
        let name = |k: &str| self.cats.iter().find(|c| c.key == k).map_or(k.to_string(), |c| c.name.clone());
        let mut roots: Vec<&str> = self.cats.iter().flat_map(|c| c.together.iter().map(|o| o.root.as_str())).collect();
        roots.sort();
        roots.dedup();
        let mut out = Vec::new();
        for r in roots {
            let hosts: Vec<_> = self.cats.iter().filter_map(|c| Some((c.key.as_str(), c.together.iter().find(|o| o.root == r)?))).collect();
            let o = hosts[0].1;
            let missing = !hosts.iter().any(|h| on(h.0)) || o.guests.iter().any(|g| !on(g));
            let who: Vec<String> = hosts.iter().map(|h| h.0).chain(o.guests.iter().map(|g| g.as_str())).map(name).collect();
            out.push((Kind::Together(r.to_string()), o.label.clone(), who.join(", "), missing));
        }
        for (i, c) in self.cats.iter().enumerate().filter(|(_, c)| c.tests.iter().any(|t| t.1 == "tease")) {
            let Some(f) = self.cats.iter().filter(|f| f.strafe).min_by_key(|f| !on(&f.key)) else { continue };
            out.push((Kind::Tease(i), "Kızdır".to_string(), format!("{}, {}", c.name, f.name), !on(&c.key) || !on(&f.key)));
        }
        out.sort_by_key(|o| o.3); // what can be played comes first
        out
    }

    fn scenes_page(&mut self) -> i32 {
        let mut y = 0;
        let list = self.playable();
        if !list.is_empty() {
            let ry = self.card(y, "Şimdi oynat");
            let said = if self.together_status.is_empty() { t("Dokun, herkes yerine gelip oynasın.").to_string() } else { self.together_status.clone() };
            self.raw_text(IX, ry + 2, &fit(&said, SMALL, Face::Regular, (IR - IX) as f32), if self.together_status.is_empty() { Style::Soft } else { Style::Note });
            let (per, gap) = (3, 10);
            let w = (IR - IX - gap * (per - 1)) / per;
            for (i, (kind, label, who, missing)) in list.iter().enumerate() {
                let i = i as i32;
                self.add(IX + (i % per) * (w + gap), ry + 20 + (i / per) * 60, w, 52, Look::Scene(*missing), kind.clone(), label);
                if let Some(x) = self.widgets.last_mut() {
                    x.sub = fit(who, SMALL, Face::Regular, (w - 24 - ICON) as f32);
                }
            }
            let rows = (list.len() as i32 + per - 1) / per;
            y = self.card_end(ry + 20 + rows * 60 + 4);
        }
        let mut ry = self.card(y, "Ne sıklıkta");
        ry = self.choice_row(ry, "Fareyle oyun", "", &Self::freq_items(Kind::Mouse));
        ry = self.choice_row(ry, "Oyuncakla oyun", "", &Self::freq_items(Kind::Ball));
        if self.settings.ball_play != Frequency::Off {
            ry = self.choice_row(ry, "Oyuncak", "", &[(Kind::Toy(Toy::Yarn), "Yumak".to_string()), (Kind::Toy(Toy::Disc), "Frizbi".to_string())]);
        }
        // Only when there is somebody who can do it.
        if self.cats.iter().any(|c| c.strafe) {
            ry = self.choice_row(ry, "Ateş geçişi", "", &Self::freq_items(Kind::Strafe));
        }
        y = self.card_end(ry);
        let mut ry = self.card(y, "Kendiliğinden olanlar");
        for x in [Extra::Pairs, Extra::Scenes, Extra::Care, Extra::Gestures, Extra::Greet, Extra::Clock, Extra::Shock] {
            ry = self.toggle_row(ry, x.label(), x.about(), Kind::Extra(x));
        }
        self.card_end(ry)
    }

    fn world_page(&mut self) -> i32 {
        let mut ry = self.card(0, "Görüntü");
        let items: Vec<_> = (2..=10).map(|i| (Kind::Opacity(i * 10), format!("{}%", i * 10))).collect();
        ry = self.choice_row(ry, "Görünürlük", "", &items);
        let v = if self.settings.ground_offset == 0 { "0".to_string() } else { format!("{:+}", self.settings.ground_offset) };
        ry = self.step_row(ry, "Zemin", "Eksi değer çizgiyi yukarı kaydırır.", Kind::GroundStep(-5), Kind::GroundStep(5), &v);
        for x in [Extra::Shadow, Extra::Effects, Extra::Moods, Extra::Ambient, Extra::Screens, Extra::Windows] {
            ry = self.toggle_row(ry, x.label(), x.about(), Kind::Extra(x));
        }
        ry = self.toggle_row(ry, Extra::Festive.label(), Extra::Festive.about(), Kind::Extra(Extra::Festive));
        if self.settings.festive {
            ry = self.button_row(ry, "Kutlama", "", Look::Button, Kind::Celebrate, "Şimdi kutla");
        }
        if let Some(i) = self.shown_cats().first().copied().filter(|_| self.settings.ambient) {
            ry = self.button_row(ry, "Hava olayı", "Yağmur, kar, yaprak ya da ateş böcekleri", Look::Button, Kind::Weather(i), "Dene");
        }
        let y = self.card_end(ry);

        let mut ry = self.card(y, "Objeler");
        ry = self.button_row(ry, "Yerleri", "Masaüstünde sürükleyerek taşı", Look::Main, Kind::EditObjects, "Objeleri düzenle");
        for d in objeler::placeable() {
            let o = self.obj_settings(&d.id);
            ry = self.toggle_row(ry, &d.label, "", Kind::ObjEnabled(d.id.clone()));
            if !o.enabled {
                continue;
            }
            self.text(IX, ry + 8, "Boyut", Style::Soft);
            ry = self.choices(IX, ry + 20, IR, Look::Choice, &Self::size_items(|p| Kind::ObjSize(d.id.clone(), p))) + 10;
            let mid = ry + CTRL_H / 2 - 2;
            self.text(IX, mid, "Görünürlük", Style::Soft);
            self.stepper(IX + 190, mid, Kind::ObjOpacityStep(d.id.clone(), -1), Kind::ObjOpacityStep(d.id.clone(), 1), &format!("{}%", o.opacity));
            let l = "Konumu sıfırla";
            self.add(IR - button_w(l), mid - CTRL_H / 2, button_w(l), CTRL_H, Look::Button, Kind::ObjReset(d.id.clone()), l);
            ry += CTRL_H + 10;
            if d.role == objeler::Role::Butterfly {
                let mid = ry + CTRL_H / 2 - 2;
                self.text(IX, mid, "Sayı", Style::Soft);
                let n = self.settings.butterflies.to_string();
                self.stepper(IX + 190, mid, Kind::ButterflyStep(-1), Kind::ButterflyStep(1), &n);
                ry += CTRL_H + 10;
            }
        }
        ry = self.choice_row(ry, "Oyuncak boyutu", "", &Self::size_items(Kind::BallSize));
        self.card_end(ry)
    }

    fn modes_page(&mut self) -> i32 {
        let names: Vec<String> = self.settings.modes.iter().map(|m| m.name.clone()).collect();
        let mut ry = self.card(0, "Modu düzenle");
        let items: Vec<_> = names.iter().map(|n| (Kind::ModeEdit(n.clone()), n.clone())).collect();
        ry = self.choices(IX, ry - 4, IR, Look::Choice, &items) + 10;
        self.first_row = false;
        ry = self.toggle_row(ry, "Gizli", "Karakterler görünmez", Kind::ModeFlag(0));
        ry = self.toggle_row(ry, "Uyku", "Herkes yatıp uyur", Kind::ModeFlag(1));
        ry = self.toggle_row(ry, "Kaçış", "İmleçten koşarak kaçarlar", Kind::ModeFlag(2));
        ry = self.toggle_row(ry, "Objeler görünsün", "", Kind::ModeObjects);
        let mut items = vec![(Kind::ModeOpacity(None), "Genel".to_string())];
        items.extend((2..=10).map(|i| (Kind::ModeOpacity(Some(i * 10)), format!("{}%", i * 10))));
        ry = self.choice_row(ry, "Görünürlük", "", &items);
        let items: Vec<_> = SIZE_PCT.iter().map(|p| (Kind::ModeSize(*p), format!("{p}%"))).collect();
        ry = self.choice_row(ry, "Boyut", "", &items);
        for (label, mouse) in [("Fareyle oyun", true), ("Oyuncakla oyun", false)] {
            let mk = |f| if mouse { Kind::ModeMouse(f) } else { Kind::ModeBall(f) };
            let items: Vec<_> = std::iter::once((mk(None), "Genel".to_string())).chain(FREQ_LIST.iter().map(|(l, f)| (mk(Some(*f)), l.to_string()))).collect();
            ry = self.choice_row(ry, label, "", &items);
        }
        self.lines.push(ry);
        let mut x = IX;
        self.add(x, ry + 10, button_w("Yeni mod"), CTRL_H, Look::Button, Kind::ModeNew, "Yeni mod");
        x += button_w("Yeni mod") + 8;
        if self.edit_mode != NORMAL {
            let l = if self.confirm == Some(Kind::ModeDelete) { "Emin misin?" } else { "Sil" };
            self.add(x, ry + 10, button_w(l), CTRL_H, Look::Danger, Kind::ModeDelete, l);
        }
        let y = self.card_end(ry + CTRL_H + 16);

        let mut ry = self.card(y, "Kurallar");
        self.text(IX, ry, "Otomatikte kurallar karar verir.", Style::Soft);
        ry += 14;
        if self.settings.rules.is_empty() {
            self.text(IX, ry + 14, "Kural yok.", Style::Soft);
            ry += 32;
        }
        for i in 0..self.settings.rules.len() {
            let r = self.settings.rules[i].clone();
            let mid = ry + ROW / 2;
            self.lines.push(ry);
            self.add(IX - 8, mid - 14, 56, 28, Look::Toggle, Kind::RuleSwitch(i), "");
            let dw = button_w("Sil");
            self.add(IR - dw, mid - CTRL_H / 2, dw, CTRL_H, Look::Danger, Kind::RuleDelete(i), "Sil");
            let mw = button_w(&r.mode);
            let mx = IR - dw - 8 - mw;
            self.add(mx, mid - CTRL_H / 2, mw, CTRL_H, Look::Button, Kind::RuleMode(i), &r.mode);
            // The mode is on the button next to it.
            let full = rule_summary(&r);
            let s = fit(full.rsplit_once(" -> ").map_or(full.as_str(), |x| x.0), BODY, Face::Regular, (mx - IX - 72) as f32);
            let w = tw(&s, BODY, Face::Regular);
            let time = matches!(r.when, When::Time { .. });
            self.widgets.push(Widget { x: IX + 58, y: mid - 12, w, h: 24, look: Look::Link, kind: Kind::RuleSelect(i), label: s, sub: String::new(), fixed: false });
            ry += ROW;
            if self.sel_rule == Some(i) && time {
                if let When::Time { from, to, .. } = r.when {
                    ry = self.time_editor(ry, i, from, to);
                }
            }
        }
        let a = "Saat kuralı ekle";
        let b = "Uygulama kuralı ekle";
        ry += 6;
        self.add(IX, ry, button_w(a), CTRL_H, Look::Button, Kind::AddTimeRule, a);
        self.add(IX + button_w(a) + 8, ry, button_w(b), CTRL_H, Look::Tag, Kind::AddAppRule, b);
        ry += CTRL_H + 10;
        if self.app_list_open {
            let none = self.apps.is_empty();
            self.text(IX, ry + 8, if none { "Çalışan program bulunamadı." } else { "Çalışan programlar:" }, Style::Soft);
            ry += 24;
            let items: Vec<_> = self.apps.iter().map(|a| (Kind::AppPick(a.clone()), fit(a, 13.0, Face::Bold, 220.0))).collect();
            if !none {
                ry = self.choices(IX, ry, IR, Look::Button, &items) + 10;
            }
        }
        self.card_end(ry)
    }

    /// From, to and the days of a rule.
    fn time_editor(&mut self, mut y: i32, i: usize, from: u16, to: u16) -> i32 {
        for (row, label, v) in [(0u8, "Başlangıç", from), (2u8, "Bitiş", to)] {
            let mid = y + CTRL_H / 2;
            self.text(IX + 58, mid, label, Style::Soft);
            self.stepper(IX + 270, mid, Kind::RuleTime(i, row, -1), Kind::RuleTime(i, row, 1), &format!("{:02}", v / 60 % 24));
            self.raw_text(IX + 279, mid, ":", Style::Body);
            self.stepper(IX + 402, mid, Kind::RuleTime(i, row + 1, -1), Kind::RuleTime(i, row + 1, 1), &format!("{:02}", v % 60));
            y += CTRL_H + 8;
        }
        let items: Vec<_> = (0..7u8).map(|d| (Kind::RuleDay(i, d), DAY_LABELS[d as usize].to_string())).collect();
        self.choices(IX + 58, y, IR, Look::Tag, &items) + 12
    }

    fn general_page(&mut self) -> i32 {
        let mut ry = self.card(0, "Sistem");
        let items: Vec<_> = Language::ALL.iter().map(|l| (Kind::Language(*l), l.label().to_string())).collect();
        ry = self.choice_row(ry, "Dil", "", &items);
        ry = self.toggle_row(ry, "Windows ile başlat", "", Kind::Autostart);
        let y = self.card_end(ry);
        let mut ry = self.card(y, "Güncelleme");
        ry = self.toggle_row(ry, "Güncellemeleri denetle", "Açılışta bir kez bakar", Kind::UpdateCheck);
        let st = if self.update_status.is_empty() { "Henüz denetlenmedi.".to_string() } else { self.update_status.clone() };
        let st = fit(t(&st), SMALL, Face::Regular, (IR - IX - 170) as f32);
        ry = self.button_row(ry, "Yeni sürüm", &st, Look::Main, Kind::UpdateNow, "Şimdi denetle");
        let y = self.card_end(ry);
        let mut ry = self.card(y, "Hata ararken");
        ry = self.toggle_row(ry, "Test günlüğünü dosyaya yaz", "Süreleri de kısaltır", Kind::TestMode);
        self.card_end(ry)
    }

    // ---- Drawing ----

    /// The sitting pet in the middle of the tile, pale when it is switched off.
    fn thumb(&self, c: &mut Canvas, ci: usize, x: f32, y: f32, w: f32, back: Rgb) {
        let Some(t) = self.thumbs.get(ci).and_then(|t| t.as_ref()) else { return };
        let (bw, bh) = (Self::THUMB_W as f32, Self::THUMB_H as f32);
        c.portrait(t, (x + (w - bw) / 2.0, y, bw, bh), (!self.cat_settings(ci).enabled).then_some(back));
    }

    fn draw_widget(&self, c: &mut Canvas, w: &Widget, y: i32) {
        let hover = self.hover.as_ref() == Some(&w.kind);
        let down = hover && self.pressed.as_ref() == Some(&w.kind);
        let on = self.is_on(&w.kind);
        let (x, y, ww, h) = (w.x as f32, y as f32, w.w as f32, w.h as f32);
        let mid = y + h / 2.0;
        let centred = |c: &mut Canvas, face: Face, col: Rgb| c.text(&w.label, x + (ww - width(&w.label, 13.0, face)) / 2.0, mid, 13.0, face, col);
        match w.look {
            Look::Nav => {
                if on || hover {
                    c.round(x, y, ww, h, 8.0, if on { CARD } else { (28, 28, 31) });
                }
                if on {
                    c.round(x, y + 9.0, 3.0, h - 18.0, 1.5, ACCENT);
                }
                c.text(&w.label, x + 14.0, mid, BODY, if on { Face::Bold } else { Face::Regular }, if on { INK } else { SOFT });
            }
            Look::Mode => {
                if hover {
                    c.round(x, y, ww, h, 7.0, (28, 28, 31));
                }
                c.frame(x + 13.0, mid - 6.0, 12.0, 12.0, 6.0, if on { ACCENT } else { FAINT }, SIDE_BG, 1.5);
                if on {
                    c.round(x + 16.0, mid - 3.0, 6.0, 6.0, 3.0, ACCENT);
                }
                c.text(&fit(&w.label, 13.0, Face::Regular, ww - 44.0), x + 34.0, mid, 13.0, Face::Regular, if on { INK } else { SOFT });
            }
            Look::Toggle => {
                let (tx, ty) = (x + ww - 8.0 - 38.0, mid - 10.0);
                let fill = match (on, hover) {
                    (true, false) => ACCENT,
                    (true, true) => ACCENT_HOVER,
                    (false, true) => FIELD_HOVER,
                    _ => FIELD,
                };
                c.switch(tx, ty, on, fill, if on { ON_ACCENT } else { SOFT });
            }
            Look::Choice => {
                // Neighbours touch: only the picked one is a box of its own.
                c.round(x + 1.0, y, ww - 2.0, h, 7.0, if on { ACCENT } else if hover && !down { FIELD_HOVER } else { FIELD });
                centred(c, Face::Regular, if on { ON_ACCENT } else { INK });
            }
            Look::Tag => {
                let (line, fill) = if on { (ACCENT, PICK) } else { (if hover { FAINT } else { FIELD_HOVER }, CARD) };
                c.frame(x, y, ww, h, 14.0, line, fill, 1.2);
                centred(c, Face::Bold, if on { ACCENT_HOVER } else { SOFT });
            }
            Look::Button | Look::Step | Look::Main | Look::Danger => {
                let fill = match (w.look, hover && !down) {
                    (Look::Main, false) => ACCENT,
                    (Look::Main, true) => ACCENT_HOVER,
                    (_, true) => FIELD_HOVER,
                    _ => FIELD,
                };
                c.round(x, y, ww, h, 7.0, fill);
                if w.look == Look::Step {
                    let (cx, col) = (x + ww / 2.0, INK);
                    c.stroke((cx - 4.5, mid), (cx + 4.5, mid), 1.8, col);
                    if w.label == "+" {
                        c.stroke((cx, mid - 4.5), (cx, mid + 4.5), 1.8, col);
                    }
                    return;
                }
                centred(c, Face::Bold, match w.look {
                    Look::Main => ON_ACCENT,
                    Look::Danger => DANGER,
                    _ => INK,
                });
            }
            Look::Slider => {
                let Kind::Slider(ci, k) = w.kind else { return };
                let v = self.cat_settings(ci).effective_temperament().get(k);
                let (sx, sw) = Self::slider_geometry(w);
                let at = sx as f32 + sw as f32 * v as f32 / 100.0;
                c.round(sx as f32, mid - 2.0, sw as f32, 4.0, 2.0, FIELD_HOVER);
                c.round(sx as f32, mid - 2.0, at - sx as f32, 4.0, 2.0, ACCENT);
                let r = if hover || self.drag.as_ref() == Some(&w.kind) { 8.0 } else { 7.0 };
                c.round(at - r, mid - r, 2.0 * r, 2.0 * r, r, INK);
                c.text(&v.to_string(), x + ww + 12.0, mid, SMALL, Face::Regular, SOFT);
            }
            Look::Pet(ci) => {
                let fill = if on { PICK } else if hover { FIELD } else { CARD };
                c.frame(x, y, ww, h, 10.0, if on { ACCENT } else { LINE }, fill, if on { 2.0 } else { 1.0 });
                if ci == usize::MAX {
                    c.stroke((x + ww / 2.0 - 9.0, y + 38.0), (x + ww / 2.0 + 9.0, y + 38.0), 2.0, SOFT);
                    c.stroke((x + ww / 2.0, y + 29.0), (x + ww / 2.0, y + 47.0), 2.0, SOFT);
                    c.text(&w.label, x + (ww - width(&w.label, 13.0, Face::Regular)) / 2.0, y + 84.0, 13.0, Face::Regular, SOFT);
                    return;
                }
                self.thumb(c, ci, x, y + 10.0, ww, fill);
                let col = if self.cat_settings(ci).enabled { INK } else { FAINT };
                c.text(&w.label, x + (ww - width(&w.label, 13.0, Face::Bold)) / 2.0, y + 84.0, 13.0, Face::Bold, col);
            }
            Look::Scene(missing) => {
                c.frame(x, y, ww, h, 9.0, if hover && !missing { ACCENT } else { LINE }, if hover { FIELD } else { (40, 40, 45) }, 1.0);
                c.text(&fit(&w.label, 13.0, Face::Bold, ww - 24.0 - ICON as f32), x + 12.0, y + 18.0, 13.0, Face::Bold, if missing { FAINT } else { INK });
                c.text(&w.sub, x + 12.0, y + 36.0, SMALL, Face::Regular, if missing { FAINT } else { SOFT });
                let scene = match &w.kind {
                    Kind::Together(root) => root,
                    _ => "tease",
                };
                if let Some(icon) = crate::scene_icons::icon(scene) {
                    let side = ICON as f32;
                    c.portrait(icon, (x + ww - 10.0 - side, y + (h - side) / 2.0, side, side), missing.then_some((40, 40, 45)));
                }
            }
            Look::Link => {
                let col = if on || hover { ACCENT_HOVER } else { INK };
                c.text(&w.label, x, mid, BODY, Face::Regular, col);
                if on || hover {
                    c.round(x, mid + 9.0, ww, 1.0, 0.0, col);
                }
            }
        }
    }

    /// The whole window as opaque BGRA pixels: (pixels, width, height). `s`: pixels per unit.
    pub fn render(&mut self, s: f32) -> (&[u8], i32, i32) {
        let mut c = std::mem::take(&mut self.canvas);
        c.start(W as f32, H as f32, s, BG);
        c.clip(TOP as f32, H as f32);
        let off = TOP - self.scroll;
        for card in &self.cards {
            c.frame(X as f32, (card.y + off) as f32, CARD_W as f32, card.h as f32, 10.0, LINE, CARD, 1.0);
        }
        for y in &self.lines {
            c.round(IX as f32, (y + off) as f32, (IR - IX) as f32, 1.0 / s.max(1.0), 0.0, LINE);
        }
        for w in self.widgets.iter().filter(|w| !w.fixed) {
            self.draw_widget(&mut c, w, w.y + off);
        }
        let write = |c: &mut Canvas, t: &Text, off: i32| {
            let (size, face, col) = t.style.font();
            c.text(&t.s, t.x as f32, (t.mid + off) as f32, size, face, col);
        };
        self.texts.iter().filter(|t| !t.fixed).for_each(|t| write(&mut c, t, off));
        if let Some((x, y, w, h)) = self.scrollbar_rect() {
            let col = if self.scroll_drag { SOFT } else { FIELD_HOVER };
            c.round(x as f32, y as f32, w as f32, h as f32, w as f32 / 2.0, col);
        }
        c.clip(0.0, H as f32);
        c.round(0.0, 0.0, SIDE as f32, H as f32, 0.0, SIDE_BG);
        self.texts.iter().filter(|t| t.fixed).for_each(|t| write(&mut c, t, 0));
        for w in self.widgets.iter().filter(|w| w.fixed) {
            self.draw_widget(&mut c, w, w.y);
        }
        self.canvas = c;
        (&self.canvas.buf, self.canvas.w, self.canvas.h)
    }

    /// Texts that do not fit into their button or the page (test).
    pub fn misfits(&self) -> Vec<String> {
        let mut out = Vec::new();
        for w in self.widgets.iter().filter(|w| !w.label.is_empty() && !matches!(w.look, Look::Step | Look::Scene(_) | Look::Mode)) {
            let (size, face) = if w.look == Look::Nav { (BODY, Face::Bold) } else { (13.0, Face::Bold) };
            if width(&w.label, size, face) > w.w as f32 && w.look != Look::Link || w.x + w.w > W {
                out.push(w.label.clone());
            }
        }
        for t in &self.texts {
            let (size, face, _) = t.style.font();
            let right = t.x as f32 + width(&t.s, size, face);
            if right > if t.fixed && t.x < SIDE { SIDE } else { IR + 18 } as f32 {
                out.push(t.s.clone());
            }
            // Text under a control in the same row.
            let hit = |w: &&Widget| !t.fixed && !w.fixed && w.look != Look::Toggle && !matches!(w.look, Look::Pet(_)) && (w.y..w.y + w.h).contains(&t.mid) && (w.x as f32) < right - 1.0 && w.x + w.w > t.x;
            if let Some(w) = self.widgets.iter().find(hit) {
                out.push(format!("{} / {}", t.s, w.label));
            }
            if !t.fixed && self.widgets.iter().any(|w| w.look == Look::Toggle && !w.fixed && (w.y..w.y + w.h).contains(&t.mid) && (w.x + w.w - 50) as f32 <= right && t.x < w.x + w.w - 50) {
                out.push(format!("{} / toggle", t.s));
            }
        }
        out
    }
}
