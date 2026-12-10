//! Pikselli ayarlar paneli: çizim, yerleşim ve fare davranışı, platformdan bağımsız.
//! Panel kendi küçük piksel tuvalinde (sanal piksel) çizilir. Platform kabuğu tuvali tam sayı
//! katıyla büyütüp gösterir, fare konumunu sanal piksele çevirip `mouse_*` işlevlerine verir
//! ve dönen olayları uygulayıp kaydeder.
use crate::font::{draw_text, text_width};
use crate::settings::{Frequency, Profile, Settings};
use crate::temperament::Temperament;

/// Eylem şalterleri: (etiket, eylem adı).
pub const ACTION_LIST: [(&str, &str); 6] = [
    ("Yürüyüş", "walk"),
    ("Koşma", "run"),
    ("Gerinme", "stretch"),
    ("Esneme", "yawn"),
    ("Yuvarlanma", "roll"),
    ("Uyku", "sleep"),
];

pub const SCALE_LIST: [u32; 3] = [2, 3, 4];

const MOUSE_LIST: [(&str, Frequency); 4] = [
    ("Kapalı", Frequency::Off),
    ("Seyrek", Frequency::Rare),
    ("Normal", Frequency::Normal),
    ("Sık", Frequency::Often),
];

/// Panelden çıkan, kabuğun uygulayıp kaydedeceği değişiklikler.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanelEvent {
    Scale(u32),
    /// (kedi sırası, profil)
    Profile(usize, Profile),
    /// (kedi sırası, eylem, açık mı)
    Action(usize, &'static str, bool),
    Autostart(bool),
    MousePlay(Frequency),
    BallPlay(Frequency),
    /// (kedi sırası, sürgü sırası, değer 0 ile 100)
    Trait(usize, usize, u8),
    /// (kedi sırası, masaüstünde görünsün mü)
    Enabled(usize, bool),
    /// Karakteri `.karakter` dosyası olarak dışa aktar (kedi sırası).
    Export(usize),
    /// Karakteri kaldır (kedi sırası). Panel iki tık ister, olay ikinci tıkta gelir.
    Remove(usize),
    /// "Karakter ekle" düğmesi: kabuk `karakterler` klasörünü açar.
    AddCharacter,
}

type Rgb = (u8, u8, u8);
const BG: Rgb = (236, 222, 192);
const CARD: Rgb = (249, 241, 222);
const INK: Rgb = (62, 44, 40);
const INK_SOFT: Rgb = (128, 104, 88);
const CHIP: Rgb = (230, 210, 172);
const CHIP_SHADE: Rgb = (200, 176, 136);
const HOVER: Rgb = (255, 247, 226);
const ACCENT: Rgb = (214, 112, 74);
const ACCENT_DARK: Rgb = (150, 66, 40);
const ACCENT_LIGHT: Rgb = (240, 170, 130);
const TRACK: Rgb = (214, 194, 158);
const CREAM: Rgb = (252, 246, 232);

const PAD: i32 = 8;
const COL_W: i32 = 200;
const CHIP_H: i32 = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    ScaleChip(u32),
    MouseChip(Frequency),
    BallChip(Frequency),
    ProfileChip(usize, Profile),
    Action(usize, usize),
    Autostart,
    Slider(usize, usize),
    /// Hayvanın masaüstünde görünüp görünmeyeceği.
    Enabled(usize),
    /// "Karakter ekle" düğmesi.
    AddCharacter,
    ExportChip(usize),
    RemoveChip(usize),
}

#[derive(Clone, Debug)]
struct Widget {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    kind: Kind,
    label: String,
}

impl Widget {
    fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Clone, Debug)]
struct CatState {
    key: String,
    name: String,
    profile: Profile,
    traits: [u8; Temperament::TRAIT_COUNT],
    actions: [bool; 6],
    enabled: bool,
}

struct Text {
    x: i32,
    y: i32,
    s: String,
    color: Rgb,
    bold: bool,
}

pub struct Panel {
    w: i32,
    h: i32,
    scale: u32,
    mouse: Frequency,
    ball: Frequency,
    autostart: bool,
    cats: Vec<CatState>,
    icons: Vec<crate::pet::IconStyle>,
    thumbs: Vec<Option<crate::pet::Thumb>>,
    widgets: Vec<Widget>,
    texts: Vec<Text>,
    cards: Vec<(i32, i32, i32, i32, usize)>,
    hover: Option<usize>,
    pressed: Option<usize>,
    drag: Option<usize>,
    /// Kaldırma onayı bekleyen karakter.
    confirm_remove: Option<usize>,
    dirty: bool,
    buf: Vec<u8>,
}

impl Panel {
    pub fn new(settings: &Settings, cat_keys: &[String], cat_names: &[String], autostart: bool) -> Panel {
        let mut p = Panel {
            w: 0,
            h: 0,
            scale: settings.scale,
            mouse: settings.mouse_play,
            ball: settings.ball_play,
            autostart,
            cats: Vec::new(),
            icons: Vec::new(),
            thumbs: Vec::new(),
            widgets: Vec::new(),
            texts: Vec::new(),
            cards: Vec::new(),
            hover: None,
            pressed: None,
            drag: None,
            confirm_remove: None,
            dirty: true,
            buf: Vec::new(),
        };
        for (k, n) in cat_keys.iter().zip(cat_names.iter()) {
            p.cats.push(CatState {
                key: k.clone(),
                name: n.clone(),
                profile: Profile::Dengeli,
                traits: [50; Temperament::TRAIT_COUNT],
                actions: [true; 6],
                enabled: true,
            });
        }
        p.layout();
        p.sync(settings, autostart);
        p
    }

    /// Her hayvanın kafa simgesinin renkleri (sırası `cat_keys` ile aynı). Verilmeyenler nötr çizilir.
    pub fn set_icons(&mut self, icons: &[crate::pet::IconStyle]) {
        self.icons = icons.to_vec();
        self.dirty = true;
    }

    /// Sanal piksel olarak panelin boyutu.
    /// Her hayvanın kartının sağ üstündeki küçük önizleme (oturuş karesi). Sırası `cat_keys` ile aynı.
    pub fn set_thumbs(&mut self, thumbs: &[Option<crate::pet::Thumb>]) {
        self.thumbs = thumbs.to_vec();
        self.dirty = true;
    }

    /// Önizleme kutusunun boyutu (panel pikseli).
    pub const THUMB_W: u32 = 44;
    pub const THUMB_H: u32 = 28;

    pub fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    /// Ayarlardaki değerleri panele yansıtır (boyut, fare oyunları, karakterler, eylemler).
    pub fn sync(&mut self, settings: &Settings, autostart: bool) {
        self.scale = settings.scale;
        self.mouse = settings.mouse_play;
        self.ball = settings.ball_play;
        self.autostart = autostart;
        for c in self.cats.iter_mut() {
            let cs = settings.cat(&c.key);
            c.profile = cs.profile;
            c.enabled = cs.enabled;
            let t = cs.effective_temperament();
            for i in 0..Temperament::TRAIT_COUNT {
                c.traits[i] = t.get(i);
            }
            for (i, (_, a)) in ACTION_LIST.iter().enumerate() {
                c.actions[i] = cs.actions.is_enabled(a);
            }
        }
        self.dirty = true;
    }

    /// Çizimin yenilenmesi gerekiyor mu? Çağrı bayrağı sıfırlar.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    fn text(&mut self, x: i32, y: i32, s: &str, color: Rgb, bold: bool) {
        self.texts.push(Text {
            x,
            y,
            s: s.to_string(),
            color,
            bold,
        });
    }

    fn add(&mut self, x: i32, y: i32, w: i32, h: i32, kind: Kind, label: &str) {
        self.widgets.push(Widget {
            x,
            y,
            w,
            h,
            kind,
            label: label.to_string(),
        });
    }

    fn chip_w(label: &str) -> i32 {
        text_width(label) + 10
    }

    fn layout(&mut self) {
        self.widgets.clear();
        self.texts.clear();
        self.cards.clear();
        let n = self.cats.len().max(1) as i32;
        self.w = PAD + n * (COL_W + PAD);

        // Üst satırlar: boyut ve fare oyunları.
        let chips_x = PAD + 90;
        self.text(PAD, 8 + 3, "Boyut", INK_SOFT, false);
        let mut x = chips_x;
        for s in SCALE_LIST {
            let label = format!("{s}x");
            let w = Self::chip_w(&label);
            self.add(x, 8, w, CHIP_H, Kind::ScaleChip(s), &label);
            x += w + 4;
        }
        self.text(PAD, 26 + 3, "Fare oyunları", INK_SOFT, false);
        let mut x = chips_x;
        for (label, f) in MOUSE_LIST {
            let w = Self::chip_w(label);
            self.add(x, 26, w, CHIP_H, Kind::MouseChip(f), label);
            x += w + 4;
        }

        self.text(PAD, 44 + 3, "Oyun topu", INK_SOFT, false);
        let mut x = chips_x;
        for (label, f) in MOUSE_LIST {
            let w = Self::chip_w(label);
            self.add(x, 44, w, CHIP_H, Kind::BallChip(f), label);
            x += w + 4;
        }

        // Kedi kartları.
        let card_y = 64;
        let mut card_h = 0;
        for ci in 0..self.cats.len() {
            let cx = PAD + ci as i32 * (COL_W + PAD);
            let ix = cx + 8;
            let mut cy = card_y + 6;
            let name = self.cats[ci].name.clone();
            self.text(ix + 16, cy + 1, &name, ACCENT_DARK, false);
            cy += 16;
            self.text(ix, cy + 3, "Mizaç", INK_SOFT, false);
            cy += 12;
            // Hazır profiller, sığmayınca alt satıra sarar.
            let (mut px, mut py) = (ix, cy);
            for p in Profile::PRESETS {
                let w = Self::chip_w(p.label());
                if px + w > cx + COL_W - 8 {
                    px = ix;
                    py += CHIP_H + 3;
                }
                self.add(px, py, w, CHIP_H, Kind::ProfileChip(ci, p), p.label());
                px += w + 4;
            }
            cy = py + CHIP_H + 8;
            // Sürgüler.
            for k in 0..Temperament::TRAIT_COUNT {
                self.text(ix, cy + 3, Temperament::TRAIT_LABELS[k], INK, false);
                self.add(ix + 68, cy, 96, 12, Kind::Slider(ci, k), "");
                cy += 12;
            }
            cy += 6;
            // Eylem şalterleri: iki sütun, üçer satır.
            for (k, (label, _)) in ACTION_LIST.iter().enumerate() {
                let col = (k / 3) as i32;
                let row = (k % 3) as i32;
                let w = 13 + text_width(label);
                self.add(ix + col * 92, cy + row * 12, w, 11, Kind::Action(ci, k), label);
            }
            cy += 36;
            let ew = 13 + text_width("Masaüstünde göster");
            self.add(ix, cy + 2, ew, 11, Kind::Enabled(ci), "Masaüstünde göster");
            cy += 16;
            let ex = Self::chip_w("Dışa aktar");
            self.add(ix, cy, ex, CHIP_H, Kind::ExportChip(ci), "Dışa aktar");
            let rl = if self.confirm_remove == Some(ci) { "Emin misin?" } else { "Kaldır" };
            self.add(ix + ex + 6, cy, Self::chip_w(rl), CHIP_H, Kind::RemoveChip(ci), rl);
            cy += CHIP_H + 4;
            card_h = cy + 6 - card_y;
            self.cards.push((cx, card_y, COL_W, card_h, ci));
        }
        let yb = card_y + card_h + 8;
        let w = 13 + text_width("Windows ile başlat");
        self.add(PAD, yb, w, 11, Kind::Autostart, "Windows ile başlat");
        let bw = Self::chip_w("Karakter ekle");
        self.add(self.w - PAD - bw, yb - 2, bw, CHIP_H, Kind::AddCharacter, "Karakter ekle");
        self.h = yb + 11 + 8;
        self.buf = vec![0; (self.w * self.h * 4) as usize];
        self.dirty = true;
    }

    // ---- Durum sorguları ----

    fn is_on(&self, w: &Widget) -> bool {
        match w.kind {
            Kind::ScaleChip(s) => self.scale == s,
            Kind::MouseChip(f) => self.mouse == f,
            Kind::BallChip(f) => self.ball == f,
            Kind::ProfileChip(c, p) => self.cats[c].profile == p,
            Kind::Action(c, k) => self.cats[c].actions[k],
            Kind::Autostart => self.autostart,
            Kind::Enabled(c) => self.cats[c].enabled,
            Kind::AddCharacter | Kind::ExportChip(_) | Kind::RemoveChip(_) => false,
            Kind::Slider(..) => false,
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        self.widgets.iter().position(|w| w.contains(x, y))
    }

    fn slider_geometry(w: &Widget) -> (i32, i32) {
        // Sürgü yolunun sol ucu ve genişliği.
        (w.x + 3, w.w - 6)
    }

    fn slider_value_at(w: &Widget, x: i32) -> u8 {
        let (tx, tw) = Self::slider_geometry(w);
        let span = (tw - 5).max(1);
        let v = ((x - tx - 2) * 100 + span / 2) / span;
        v.clamp(0, 100) as u8
    }

    fn set_slider(&mut self, idx: usize, x: i32, out: &mut Vec<PanelEvent>) {
        let w = self.widgets[idx].clone();
        let Kind::Slider(c, k) = w.kind else {
            return;
        };
        let v = Self::slider_value_at(&w, x);
        let changed = self.cats[c].traits[k] != v || self.cats[c].profile != Profile::Ozel;
        if changed {
            self.cats[c].traits[k] = v;
            self.cats[c].profile = Profile::Ozel;
            self.dirty = true;
            out.push(PanelEvent::Trait(c, k, v));
        }
    }

    // ---- Fare ----

    pub fn mouse_move(&mut self, x: i32, y: i32) -> Vec<PanelEvent> {
        let mut out = Vec::new();
        if let Some(d) = self.drag {
            self.set_slider(d, x, &mut out);
            return out;
        }
        let h = self.hit(x, y);
        if h != self.hover {
            self.hover = h;
            self.dirty = true;
        }
        out
    }

    pub fn mouse_leave(&mut self) {
        if self.hover.is_some() || self.pressed.is_some() {
            self.hover = None;
            self.pressed = None;
            self.dirty = true;
        }
    }

    pub fn mouse_down(&mut self, x: i32, y: i32) -> Vec<PanelEvent> {
        let mut out = Vec::new();
        let Some(i) = self.hit(x, y) else {
            return out;
        };
        self.hover = Some(i);
        if matches!(self.widgets[i].kind, Kind::Slider(..)) {
            self.drag = Some(i);
            self.set_slider(i, x, &mut out);
        } else {
            self.pressed = Some(i);
        }
        self.dirty = true;
        out
    }

    pub fn mouse_up(&mut self, x: i32, y: i32) -> Vec<PanelEvent> {
        let mut out = Vec::new();
        self.drag = None;
        let pressed = self.pressed.take();
        self.dirty = true;
        let Some(i) = pressed else {
            return out;
        };
        if self.hit(x, y) != Some(i) {
            return out;
        }
        let kind = self.widgets[i].kind;
        // Başka bir yere tıklamak kaldırma onayını iptal eder.
        if let Some(c) = self.confirm_remove {
            if kind != Kind::RemoveChip(c) {
                self.confirm_remove = None;
                self.layout();
            }
        }
        match kind {
            Kind::ScaleChip(s) => {
                self.scale = s;
                out.push(PanelEvent::Scale(s));
            }
            Kind::MouseChip(f) => {
                self.mouse = f;
                out.push(PanelEvent::MousePlay(f));
            }
            Kind::BallChip(f) => {
                self.ball = f;
                out.push(PanelEvent::BallPlay(f));
            }
            Kind::ProfileChip(c, p) => {
                self.cats[c].profile = p;
                if let Some(t) = p.preset() {
                    for k in 0..Temperament::TRAIT_COUNT {
                        self.cats[c].traits[k] = t.get(k);
                    }
                }
                out.push(PanelEvent::Profile(c, p));
            }
            Kind::Action(c, k) => {
                let on = !self.cats[c].actions[k];
                self.cats[c].actions[k] = on;
                out.push(PanelEvent::Action(c, ACTION_LIST[k].1, on));
            }
            Kind::Autostart => {
                self.autostart = !self.autostart;
                out.push(PanelEvent::Autostart(self.autostart));
            }
            Kind::Enabled(c) => {
                let on = !self.cats[c].enabled;
                self.cats[c].enabled = on;
                out.push(PanelEvent::Enabled(c, on));
            }
            Kind::AddCharacter => out.push(PanelEvent::AddCharacter),
            Kind::ExportChip(c) => out.push(PanelEvent::Export(c)),
            Kind::RemoveChip(c) => {
                if self.confirm_remove == Some(c) {
                    self.confirm_remove = None;
                    self.layout();
                    out.push(PanelEvent::Remove(c));
                } else {
                    self.confirm_remove = Some(c);
                    self.layout();
                }
            }
            Kind::Slider(..) => {}
        }
        out
    }

    // ---- Çizim ----

    fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let o = ((y * self.w + x) * 4) as usize;
        self.buf[o] = c.2;
        self.buf[o + 1] = c.1;
        self.buf[o + 2] = c.0;
        self.buf[o + 3] = 255;
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }

    /// Köşeleri kesik, 1 piksel çerçeveli kutu.
    fn pixel_box(&mut self, x: i32, y: i32, w: i32, h: i32, border: Rgb, fill: Rgb) {
        self.fill(x + 1, y, w - 2, h, border);
        self.fill(x, y + 1, w, h - 2, border);
        self.fill(x + 1, y + 1, w - 2, h - 2, fill);
    }

    fn text_at(&mut self, x: i32, y: i32, s: &str, c: Rgb, bold: bool) {
        let mut px: Vec<(i32, i32)> = Vec::new();
        draw_text(s, x, y - 2, |a, b| px.push((a, b)));
        for (a, b) in px {
            self.put(a, b, c);
            if bold {
                self.put(a + 1, b, c);
            }
        }
    }

    fn cat_icon(&mut self, x: i32, y: i32, key: &str) {
        const ROWS: [&str; 8] = [
            ".O.......O.",
            ".OO.....OO.",
            ".ObOOOOObO.",
            ".ObbbbbbbO.",
            ".ObebbbebO.",
            ".ObbbnbbbO.",
            "..ObbbbbO..",
            "...OOOOO...",
        ];
        let style = self
            .cats
            .iter()
            .position(|c| c.key == key)
            .and_then(|i| self.icons.get(i))
            .cloned()
            .unwrap_or_default();
        let (body, mark) = (style.body, style.mark);
        let marks: &[(i32, i32)] = &style.marks;
        for (r, row) in ROWS.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                let col = match ch {
                    'O' => Some(INK),
                    'b' => Some(body),
                    'e' => Some(INK),
                    'n' => Some((226, 140, 150)),
                    _ => None,
                };
                if let Some(col) = col {
                    let col = if ch == 'b' && marks.contains(&(c as i32, r as i32)) {
                        mark
                    } else {
                        col
                    };
                    self.put(x + c as i32, y + r as i32, col);
                }
            }
        }
    }

    /// Kartın sağ üst köşesine hayvanın küçük resmi: kutunun altına ortalı. Kapalıysa soluk.
    fn draw_thumb(&mut self, ci: usize, bx: i32, by: i32) {
        let Some(t) = self.thumbs.get(ci).and_then(|t| t.clone()) else {
            return;
        };
        let off = !self.cats[ci].enabled;
        let ox = bx + (Self::THUMB_W as i32 - t.w as i32) / 2;
        let oy = by + Self::THUMB_H as i32 - t.h as i32;
        for y in 0..t.h as i32 {
            for x in 0..t.w as i32 {
                let o = ((y as u32 * t.w + x as u32) * 4) as usize;
                if t.rgba[o + 3] == 0 {
                    continue;
                }
                let mut c = (t.rgba[o], t.rgba[o + 1], t.rgba[o + 2]);
                if off {
                    // soluk: kart rengine karıştır
                    let mix = |a: u8, b: u8| ((a as u32 * 45 + b as u32 * 55) / 100) as u8;
                    c = (mix(c.0, CARD.0), mix(c.1, CARD.1), mix(c.2, CARD.2));
                }
                self.put(ox + x, oy + y, c);
            }
        }
    }

    fn draw_chip(&mut self, w: &Widget, on: bool, hover: bool, pressed: bool) {
        let fill = if on {
            ACCENT
        } else if hover {
            HOVER
        } else {
            CHIP
        };
        let border = if on { ACCENT_DARK } else { INK };
        self.pixel_box(w.x, w.y, w.w, w.h, border, fill);
        if !on && !pressed {
            self.fill(w.x + 1, w.y + w.h - 2, w.w - 2, 1, CHIP_SHADE);
        }
        let tw = text_width(&w.label);
        let tx = w.x + (w.w - tw) / 2;
        let ty = w.y + 3 + pressed as i32;
        let col = if on { CREAM } else { INK };
        let label = w.label.clone();
        self.text_at(tx, ty, &label, col, false);
    }

    fn draw_check(&mut self, w: &Widget, on: bool, hover: bool) {
        let fill = if hover { HOVER } else { CREAM };
        self.pixel_box(w.x, w.y, 9, 9, INK, fill);
        if on {
            for &(dx, dy) in &[(2, 4), (3, 5), (4, 6), (5, 5), (6, 4), (7, 3), (2, 3), (3, 4), (4, 5), (5, 4), (6, 3)] {
                self.put(w.x + dx, w.y + dy, ACCENT_DARK);
            }
        }
        let label = w.label.clone();
        self.text_at(w.x + 13, w.y + 1, &label, INK, false);
    }

    fn draw_slider(&mut self, w: &Widget, value: u8, hover: bool, dragging: bool) {
        let (tx, tw) = Self::slider_geometry(w);
        let ty = w.y + 4;
        self.pixel_box(tx, ty, tw, 5, INK, TRACK);
        let span = tw - 5;
        let hx = tx + (span * value as i32 + 50) / 100;
        if hx > tx + 1 {
            self.fill(tx + 1, ty + 1, hx - tx, 3, ACCENT);
        }
        let hc = if dragging {
            ACCENT_LIGHT
        } else if hover {
            HOVER
        } else {
            CREAM
        };
        self.pixel_box(hx, w.y, 5, 12, INK, hc);
        self.put(hx + 2, w.y + 4, INK_SOFT);
        self.put(hx + 2, w.y + 6, INK_SOFT);
        self.put(hx + 2, w.y + 8, INK_SOFT);
        let s = format!("{value}");
        let vx = w.x + w.w + 4 + (3 - s.len() as i32) * 6;
        self.text_at(vx, w.y + 3, &s, INK_SOFT, false);
    }

    /// Tüm paneli çizer ve BGRA piksellerini (`size` boyutunda) döndürür.
    pub fn render(&mut self) -> &[u8] {
        self.fill(0, 0, self.w, self.h, BG);
        for (x, y, w, h, ci) in self.cards.clone() {
            self.pixel_box(x, y, w, h, INK, CARD);
            let key = self.cats[ci].key.clone();
            self.cat_icon(x + 8, y + 7, &key);
            self.draw_thumb(ci, x + w - 8 - Self::THUMB_W as i32, y + 5);
        }
        for t in std::mem::take(&mut self.texts) {
            self.text_at(t.x, t.y, &t.s, t.color, t.bold);
            self.texts.push(t);
        }
        for i in 0..self.widgets.len() {
            let w = self.widgets[i].clone();
            let hover = self.hover == Some(i);
            let pressed = self.pressed == Some(i) && hover;
            let on = self.is_on(&w);
            match w.kind {
                Kind::ScaleChip(_) | Kind::MouseChip(_) | Kind::BallChip(_) | Kind::ProfileChip(..)
                | Kind::AddCharacter
                | Kind::ExportChip(_)
                | Kind::RemoveChip(_) => {
                    self.draw_chip(&w, on, hover, pressed)
                }
                Kind::Action(..) | Kind::Autostart | Kind::Enabled(_) => self.draw_check(&w, on, hover),
                Kind::Slider(c, k) => {
                    let v = self.cats[c].traits[k];
                    self.draw_slider(&w, v, hover, self.drag == Some(i));
                }
            }
        }
        &self.buf
    }
}
