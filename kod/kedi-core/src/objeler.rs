//! Masaüstü objeleri: yatak, kutu, mama ve su kabı, tırmalama direği, güneş lekesi, kelebek.
//! Çizimler exe içine gömülüdür (`data/objeler`). Burada yalnız veri ve durum vardır; çizim `scene`,
//! kedi davranışı `behavior`, ayar `settings` içindedir. Koordinatlar oyun pikselidir
//! (kedilerle aynı); `lift` zeminden yüksekliktir (yukarı artı).
use crate::rng::Rng;
use crate::settings::{Settings, MAX_SIZE, MIN_SIZE};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Kedi üstüne yatıp uyur.
    Bed,
    /// Kedi içine girip oturur; ön duvar kedinin üstüne çizilir.
    Box,
    Food,
    Water,
    /// Kedi arka ayaklarında doğrulup tırmalar.
    Scratch,
    /// Zeminde ışık lekesi: kedi üstüne yatar.
    Sun,
    /// Havada dolaşır; kediler izler, bazen atlar.
    Butterfly,
    /// Water to swim in; what stands in it is hidden up to the rim.
    Pool,
    /// Oyun topunun görünüşü (yerleştirilemez; top ayrı çalışır).
    Ball,
}

#[derive(Deserialize)]
struct RawDef {
    id: String,
    label: String,
    role: Role,
    frame_w: u32,
    frame_h: u32,
    frame_count: u32,
    frame_ms: u32,
    scale: f32,
    front_y: Option<u32>,
    #[serde(default)]
    seat: Option<u32>,
}

#[derive(Deserialize)]
struct RawList {
    objects: Vec<RawDef>,
}

/// Bir obje türü: sprite sayfası ve sabit özellikler.
#[derive(Debug)]
pub struct ObjDef {
    pub id: String,
    pub label: String,
    pub role: Role,
    pub frame_w: u32,
    pub frame_h: u32,
    pub frame_count: u32,
    pub frame_ms: u32,
    /// Mantıksal pikselin karakter pikseline oranı (1,0: kedilerle aynı pikselde).
    pub scale: f32,
    /// Bu kare satırından aşağısı karakterin ÜSTÜNE çizilir (kutunun ön duvarı, yatağın ön kenarı).
    pub front_y: Option<u32>,
    /// İçine girilen objede (yatak, kutu) karakterin ayağının bastığı yer: karenin altından yükseklik.
    pub seat: Option<u32>,
    rgba: Vec<u8>,
}

impl ObjDef {
    /// İçine girilen objenin ön kenar yüksekliği (oyun pikseli).
    pub fn rim(&self, size: f32) -> Option<f32> {
        self.seat?;
        Some((self.frame_h - self.front_y?) as f32 * self.scale * size)
    }

    pub fn pixel(&self, frame: u32, x: u32, y: u32) -> [u8; 4] {
        let stride = self.frame_w * self.frame_count;
        let i = ((y * stride + frame * self.frame_w + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }
    /// Yerleştirilebilir mi (top hariç).
    pub fn placeable(&self) -> bool {
        self.role != Role::Ball
    }
}

macro_rules! sheet {
    ($n:literal) => {
        ($n, &include_bytes!(concat!("../data/objeler/", $n, ".png"))[..])
    };
}

static CATALOG: OnceLock<Vec<ObjDef>> = OnceLock::new();

/// Tüm obje türleri (gömülü). Bozuk gömülü veri derleme sınamalarında yakalanır.
pub fn catalog() -> &'static [ObjDef] {
    CATALOG.get_or_init(|| {
        let sheets: [(&str, &[u8]); 9] = [
            sheet!("yatak"),
            sheet!("kutu"),
            sheet!("mama"),
            sheet!("su"),
            sheet!("direk"),
            sheet!("gunes"),
            sheet!("kelebek"),
            sheet!("yumak"),
            sheet!("havuz"),
        ];
        let raw: RawList = serde_json::from_str(include_str!("../data/objeler/objeler.json")).expect("objeler.json");
        let mut out = Vec::new();
        for r in raw.objects {
            let Some((_, bytes)) = sheets.iter().find(|(n, _)| *n == r.id) else { continue };
            let Ok(img) = image::load_from_memory(bytes) else { continue };
            let img = img.to_rgba8();
            if img.width() != r.frame_w * r.frame_count || img.height() != r.frame_h {
                continue;
            }
            out.push(ObjDef {
                id: r.id,
                label: r.label,
                role: r.role,
                frame_w: r.frame_w,
                frame_h: r.frame_h,
                frame_count: r.frame_count,
                frame_ms: r.frame_ms.max(1),
                scale: r.scale,
                front_y: r.front_y,
                seat: r.seat,
                rgba: img.into_raw(),
            });
        }
        out
    })
}

pub fn def(id: &str) -> Option<&'static ObjDef> {
    catalog().iter().find(|d| d.id == id)
}

/// Yerleştirilebilir türler, katalog sırasıyla.
pub fn placeable() -> impl Iterator<Item = &'static ObjDef> {
    catalog().iter().filter(|d| d.placeable())
}

/// Bir objenin ayarı (kalıcı). `x`: yürüme aralığının oranı (0 sol, 1 sağ), çözünürlükten bağımsız.
#[derive(Clone, Debug, PartialEq, serde::Serialize, Deserialize)]
#[serde(default)]
pub struct ObjectSettings {
    pub id: String,
    pub enabled: bool,
    pub x: f32,
    /// Zeminden yükseklik (oyun pikseli). Yerdeki objeler 0.
    pub lift: f32,
    /// A size of its own in percent (100: one pixel of the drawing is one of the screen). None: the general size.
    pub size_pct: Option<u16>,
    /// Saydamlık, yüzde (20 ile 100).
    pub opacity: u8,
}

impl Default for ObjectSettings {
    fn default() -> Self {
        ObjectSettings { id: String::new(), enabled: false, x: 0.5, lift: 0.0, size_pct: None, opacity: 100 }
    }
}

impl ObjectSettings {
    /// Türün varsayılanı: yatak, mama ve su kabı açık, ötekiler kapalı; yerleri dağınık.
    pub fn for_def(d: &ObjDef) -> ObjectSettings {
        let (enabled, x, lift, opacity) = match d.role {
            Role::Bed => (true, 0.12, 0.0, 100),
            Role::Food => (true, 0.88, 0.0, 100),
            Role::Water => (true, 0.94, 0.0, 100),
            Role::Box => (false, 0.30, 0.0, 100),
            Role::Scratch => (false, 0.72, 0.0, 100),
            Role::Pool => (true, 0.42, 0.0, 100),
            Role::Sun => (false, 0.50, 0.0, 60),
            Role::Butterfly => (false, 0.5, 60.0, 100),
            Role::Ball => (false, 0.5, 0.0, 100),
        };
        ObjectSettings { id: d.id.clone(), enabled, x, lift, size_pct: None, opacity }
    }
}

/// The highest place for an object (game px): the top of a big screen at the smallest size.
pub const MOST_LIFT: f32 = 2400.0;

impl Settings {
    /// Katalogdaki her yerleştirilebilir tür için ayar yoksa varsayılanıyla ekler; bilinmeyenleri atar.
    pub fn ensure_objects(&mut self) {
        self.objects.retain(|o| def(&o.id).is_some_and(|d| d.placeable()));
        let mut seen = std::collections::HashSet::new();
        self.objects.retain(|o| seen.insert(o.id.clone()));
        for d in placeable() {
            if !self.objects.iter().any(|o| o.id == d.id) {
                self.objects.push(ObjectSettings::for_def(d));
            }
        }
        for o in self.objects.iter_mut() {
            o.x = o.x.clamp(0.0, 1.0);
            o.lift = o.lift.clamp(0.0, MOST_LIFT);
            o.size_pct = o.size_pct.map(|p| p.clamp(MIN_SIZE, MAX_SIZE));
            o.opacity = o.opacity.clamp(20, 100);
        }
        self.ball_size_pct = self.ball_size_pct.map(|p| p.clamp(MIN_SIZE, MAX_SIZE));
    }

    pub fn object_mut(&mut self, id: &str) -> Option<&mut ObjectSettings> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
}

/// Kedilerin gördüğü obje bilgisi.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjInfo {
    pub id: String,
    pub role: Role,
    pub x: f32,
    /// Çizilen genişliğin yarısı (oyun pikseli).
    pub half_w: f32,
    /// Çizilen yükseklik (oyun pikseli).
    pub h: f32,
    pub lift: f32,
    /// Kaplarda 0 dolu, 1 boş.
    pub fill: u8,
    /// Yeni elle dolduruldu: kendiliğinden yenmez/içilmez.
    pub bekle: bool,
    /// İçine girilen objelerde (ön kenarın tepesi, ayağın bastığı yer), zeminden oyun pikseli.
    pub giris: Option<(f32, f32)>,
}

impl ObjInfo {
    /// Zeminde mi (kediler yalnız zemindeki objelerle etkileşir; kelebek hariç).
    pub fn on_ground(&self) -> bool {
        self.lift < 4.0
    }
}

/// Kedinin objeyle yaptığı bir işin sonucu; kabuk dünyaya iletir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObjEvent {
    /// Kedi kabı boşalttı (obje kimliği).
    Consumed(String),
    /// Karakter kelebeğe hamle etti: (kelebek kimliği, karakterin x'i).
    Startle(String, i32),
    /// Fire has reached it. Water: the splash comes from `x`.
    Ignite(String),
    Douse(i32),
    /// A pet jumps at the butterfly: it flutters up over the paws. (id, x)
    Rise(String, i32),
}

/// Boşalan kabın yeniden dolma süresi.
/// Elle doldurulan kabın dokunulmadan kaldığı süre.
pub const DOLU_KALMA_MS: i64 = 3 * 60 * 1000;
pub const REFILL_MS: i64 = 2 * 60 * 1000;

#[derive(Clone, Debug)]
pub struct Obj {
    pub id: String,
    def: &'static ObjDef,
    pub x: f32,
    pub lift: f32,
    /// How big it is beside the world (1: the general size).
    pub size: f32,
    pub opacity: u8,
    /// 0 dolu, 1 boş (kaplar).
    pub fill: u8,
    refill_ms: i64,
    /// Elle doldurulan kap bir süre dolu kalır: kediler kendiliğinden gitmez.
    hold_ms: i64,
    anim_ms: i64,
    // Kelebek yolu.
    bx: f32,
    by: f32,
    tx: f32,
    ty: f32,
    retarget_ms: i64,
    // Kelebeğin hızı (piksel/sn), dinlenme ve ürkme süreleri, sola mı baktığı.
    vx: f32,
    vy: f32,
    pause_ms: i64,
    startle_ms: i64,
    /// Somebody calls it (`lure`): it hurries.
    called_ms: i64,
    /// Peşinden dolandığı kelebek (sırası) ve kalan süre.
    friend: Option<usize>,
    friend_ms: i64,
    pub left: bool,
    /// It burns, has burnt, or comes anew.
    pub blaze: Option<crate::blaze::Blaze>,
    /// Renk: 0 asıl, sonrakiler ek kelebekler.
    pub variant: u8,
    rng: Rng,
}

impl Obj {
    pub fn def(&self) -> &'static ObjDef {
        self.def
    }
    /// Ekrandaki çizim ölçeği, dünya ölçeğinin katı (kesirli).
    pub fn draw_scale(&self, world_scale: f32) -> f32 {
        world_scale * self.def.scale * self.size
    }
    /// Çizilecek piksel: ek kelebeklerde kanat rengi değişir, koyu çizgiler kalır.
    pub fn pixel(&self, frame: u32, x: u32, y: u32) -> [u8; 4] {
        let [r, g, b, a] = self.def.pixel(frame, x, y);
        let luma = (r as u32 * 30 + g as u32 * 59 + b as u32 * 11) / 100;
        if self.variant == 0 || a == 0 || luma < 90 {
            return [r, g, b, a];
        }
        let tint = BUTTERFLY_TINTS[(self.variant as usize - 1) % BUTTERFLY_TINTS.len()];
        // Açıklık korunur: orta tonlar renge, açık benekler beyaza yaklaşır.
        let ton = |c: u8| {
            let v = if luma < 180 { c as u32 * luma / 180 } else { c as u32 + (255 - c as u32) * (luma - 180) / 90 };
            v.min(255) as u8
        };
        [ton(tint[0]), ton(tint[1]), ton(tint[2]), a]
    }
    /// Gösterilecek kare.
    pub fn frame(&self) -> u32 {
        match self.def.role {
            Role::Food | Role::Water => (self.fill as u32).min(self.def.frame_count - 1),
            Role::Scratch => self.blaze.as_ref().map_or(0, |b| b.stage() as u32),
            Role::Pool => ((self.anim_ms / self.def.frame_ms as i64) as u32) % self.def.frame_count,
            Role::Butterfly => (((self.anim_ms + self.variant as i64 * 170) / self.def.frame_ms as i64) as u32) % self.def.frame_count,
            _ => 0,
        }
    }
    /// Oyun pikseli cinsinden çizilen genişlik ve yükseklik.
    pub fn size_game(&self) -> (f32, f32) {
        let k = self.def.scale * self.size;
        (self.def.frame_w as f32 * k, self.def.frame_h as f32 * k)
    }
    pub fn info(&self) -> ObjInfo {
        let (w, h) = self.size_game();
        let k = self.def.scale * self.size;
        let giris = self.def.front_y.zip(self.def.seat).map(|(f, s)| ((self.def.frame_h - f) as f32 * k, s as f32 * k));
        // A post that burns (2, after a while 3), or that is no use at the moment (1).
        let fill = self.blaze.as_ref().map_or(self.fill, |b| if !b.burning() { 1 } else if b.age() < 8_000 { 2 } else { 3 });
        ObjInfo { giris, id: self.id.clone(), role: self.def.role, x: self.x, half_w: w / 2.0, h, lift: self.lift, fill, bekle: self.hold_ms > 0 }
    }
}

/// Kelebeğin uçuş yüksekliği (oyun pikseli) ve hızları (piksel/sn).
const BUTTERFLY_LOW: f32 = 24.0;
const BUTTERFLY_HIGH: f32 = 92.0;
const BUTTERFLY_CRUISE: f32 = 26.0;
const BUTTERFLY_FLEE: f32 = 75.0;
/// En çok kelebek sayısı.
pub const MAX_BUTTERFLIES: u8 = 5;
/// Ek kelebeklerin renkleri: mavi, sarı, leylak, yeşil.
const BUTTERFLY_TINTS: [[u8; 3]; 4] = [[120, 176, 240], [244, 204, 72], [184, 140, 232], [128, 204, 140]];

impl Obj {
    /// Bir uçuş adımı. Hız sınırlı ve yumuşak değişir; uzak hedefe de aynı hızla gidilir.
    fn fly(&mut self, me: usize, dt_ms: u32, min_x: f32, max_x: f32, others: &[Option<(f32, f32)>]) {
        let dt = dt_ms as i64;
        let sec = dt_ms as f32 / 1000.0;
        let (lo, hi) = (min_x + 16.0, (max_x - 16.0).max(min_x + 17.0));
        self.retarget_ms -= dt;
        self.pause_ms = (self.pause_ms - dt).max(0);
        self.startle_ms = (self.startle_ms - dt).max(0);
        self.called_ms = (self.called_ms - dt).max(0);
        self.friend_ms = (self.friend_ms - dt).max(0);
        if self.friend_ms == 0 {
            self.friend = None;
        }
        // Arkadaşının çevresinde dolanır: karşılıklı yarım tur.
        if let Some((fx, fy)) = self.friend.and_then(|j| others.get(j).copied().flatten()) {
            let t = self.anim_ms as f32 / 520.0 + me as f32 * std::f32::consts::PI;
            self.tx = fx + t.cos() * 18.0;
            self.ty = fy + t.sin() * 11.0;
        } else if self.retarget_ms <= 0 || ((self.tx - self.bx).abs() < 6.0 && (self.ty - self.by).abs() < 6.0 && self.pause_ms == 0) {
            let arrived = self.retarget_ms > 0;
            self.retarget_ms = self.rng.range_u32(3500, 8000) as i64;
            if arrived && self.rng.next_f32() < 0.35 {
                self.pause_ms = self.rng.range_u32(700, 1800) as i64;
            }
            let near: Vec<usize> = others
                .iter()
                .enumerate()
                .filter(|(j, p)| *j != me && p.is_some_and(|(x, _)| (x - self.bx).abs() < 220.0))
                .map(|(j, _)| j)
                .collect();
            if !near.is_empty() && self.rng.next_f32() < 0.35 {
                self.friend = Some(near[self.rng.range_u32(0, near.len() as u32 - 1) as usize]);
                self.friend_ms = self.rng.range_u32(2500, 5500) as i64;
            }
            // Yakın bir nokta; kenara yaklaşınca içeri döner.
            let step = 45.0 + self.rng.next_f32() * 140.0;
            let mut dir = if self.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
            if self.bx + dir * step < lo || self.bx + dir * step > hi {
                dir = -dir;
            }
            self.tx = self.bx + dir * step;
            self.ty = BUTTERFLY_LOW + self.rng.next_f32() * (BUTTERFLY_HIGH - BUTTERFLY_LOW);
        }
        self.tx = self.tx.clamp(lo, hi);
        let (dx, dy) = (self.tx - self.bx, self.ty - self.by);
        let dist = (dx * dx + dy * dy).sqrt().max(0.001);
        let speed = if self.startle_ms > 0 {
            BUTTERFLY_FLEE
        } else if self.called_ms > 0 {
            // Called from far away on a wide screen it hurries more.
            BUTTERFLY_FLEE * (dist / 20.0).clamp(0.25, 1.0) * (dist / 400.0).clamp(1.0, 4.0)
        } else if self.pause_ms > 0 {
            3.0
        } else {
            // Arkadaşını kovalarken biraz hızlanır; hedefe yaklaşırken yavaşlar.
            let c = if self.friend.is_some() { BUTTERFLY_CRUISE * 1.4 } else { BUTTERFLY_CRUISE };
            c * (dist / 20.0).clamp(0.25, 1.0)
        };
        let ease = (sec * if self.startle_ms > 0 { 6.0 } else { 2.0 }).min(1.0);
        self.vx += (dx / dist * speed - self.vx) * ease;
        self.vy += (dy / dist * speed - self.vy) * ease;
        self.bx = (self.bx + self.vx * sec).clamp(min_x, max_x.max(min_x));
        self.by = (self.by + self.vy * sec).clamp(BUTTERFLY_LOW - 6.0, BUTTERFLY_HIGH + 14.0);
        // Baktığı yön gittiği yön; küçük salınımda dönüp durmaz.
        if self.vx > 5.0 {
            self.left = false;
        } else if self.vx < -5.0 {
            self.left = true;
        }
        self.x = self.bx;
        // Kanat çırpışıyla hafif iniş çıkış.
        self.lift = self.by + (self.anim_ms as f32 / 240.0 + me as f32 * 1.7).sin() * 2.0;
    }
}

/// So far water flies out of the pool.
pub const DOUSE_FAR: f32 = 700.0;

/// Çalışma anındaki objeler. Ayarlardan `sync` ile kurulur; kap doluluğu ve kelebek yolu korunur.
#[derive(Clone, Debug, Default)]
pub struct World {
    pub objs: Vec<Obj>,
    /// Mod objeleri gizliyorsa false.
    pub visible: bool,
    /// Düzenleme modu: objeler çerçeveli çizilir ve sürüklenebilir (kabuk yönetir).
    pub edit: bool,
    /// Boşalan kabın kendiliğinden dolma süresi.
    pub refill_after_ms: i64,
    /// Weather and night (`ambient.rs`). The shell calls `air` once per tick.
    pub ambient: crate::ambient::Ambient,
    /// The festive mode (`festive.rs`).
    pub festive: crate::festive::Festive,
    /// A butterfly that is only here for a while.
    visitor: Option<(Obj, i64)>,
}

impl World {
    pub fn new() -> World {
        World { visible: true, refill_after_ms: REFILL_MS, ..World::default() }
    }

    /// Ayarlardaki açık objeleri kurar. `min_x`, `max_x`: kedilerin yürüme aralığı (oyun pikseli).
    pub fn sync(&mut self, s: &Settings, visible: bool, min_x: f32, max_x: f32) {
        self.visible = visible;
        self.ambient.set_on(s.ambient && visible);
        self.festive.set_on(s.festive && visible, min_x, max_x);
        let mut next = Vec::new();
        for os in s.objects.iter().filter(|o| o.enabled) {
            let Some(d) = def(&os.id) else { continue };
            let count = if d.role == Role::Butterfly { s.butterflies.clamp(1, MAX_BUTTERFLIES) } else { 1 };
            for n in 0..count {
            let id = if n == 0 { os.id.clone() } else { format!("{}{}", os.id, n + 1) };
            // Ek kelebekler aralığa dağılarak gelir.
            let oran = (os.x.clamp(0.0, 1.0) + n as f32 * 0.23).fract();
            let oran = if n == 0 { os.x.clamp(0.0, 1.0) } else { oran };
            let x = min_x + oran * (max_x - min_x).max(0.0);
            let lift = if d.role == Role::Butterfly { os.lift.clamp(BUTTERFLY_LOW, BUTTERFLY_HIGH) } else { os.lift };
            if let Some(mut old) = self.objs.iter().find(|o| o.id == id).cloned() {
                if d.role != Role::Butterfly {
                    old.x = x;
                }
                if d.role != Role::Butterfly {
                    old.lift = os.lift;
                }
                old.friend = None;
                old.size = s.ratio(os.size_pct);
                old.opacity = os.opacity;
                next.push(old);
            } else {
                let seed = id.bytes().fold(7u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
                next.push(Obj {
                    id: id.clone(),
                    def: d,
                    x,
                    lift,
                    size: s.ratio(os.size_pct),
                    opacity: os.opacity,
                    fill: 0,
                    refill_ms: 0,
                    hold_ms: 0,
                    anim_ms: 0,
                    bx: x,
                    by: lift,
                    tx: x,
                    ty: lift,
                    retarget_ms: 0,
                    vx: 0.0,
                    vy: 0.0,
                    pause_ms: 0,
                    startle_ms: 0,
                    called_ms: 0,
                    friend: None,
                    friend_ms: 0,
                    left: n % 2 == 1,
                    blaze: None,
                    variant: n,
                    rng: Rng::new(seed),
                });
            }
            }
        }
        // Somebody who switches the butterfly on keeps that one.
        if self.visitor.as_ref().is_some_and(|v| next.iter().any(|o| o.id == v.0.id)) {
            self.visitor = None;
        }
        if let Some(o) = self.visitor.as_ref().and_then(|v| self.objs.iter().find(|o| o.id == v.0.id)) {
            next.push(o.clone());
        }
        self.objs = next;
    }

    /// Room that weather and decorations need over the floor (game px).
    pub fn air_top(&self) -> f32 {
        self.ambient.top().max(self.festive.top())
    }

    /// Weather, night and decorations, after the pets have moved.
    pub fn air(&mut self, dt_ms: u32, min_x: f32, max_x: f32, cats: &[crate::behavior::Cat]) {
        self.ambient.update(dt_ms, min_x, max_x, cats);
        self.festive.update(dt_ms, cats);
    }

    /// One game pixel is something else on the screen from now on (`k`: old by new). `sync` puts the objects right,
    /// what flies or lies about stays where it is on the screen.
    pub fn rescale(&mut self, k: f32) {
        for o in &mut self.objs {
            for v in [&mut o.x, &mut o.bx, &mut o.tx] {
                *v *= k;
            }
        }
        self.ambient.scale_x(k);
        self.festive.scale_x(k);
    }

    /// Zamanı ilerletir: kap dolumu, kelebek uçuşu.
    pub fn update(&mut self, dt_ms: u32, min_x: f32, max_x: f32) {
        let dt = dt_ms as i64;
        let edit = self.edit;
        if let Some((o, left)) = &mut self.visitor {
            *left -= dt;
            if *left <= 0 {
                let id = o.id.clone();
                self.objs.retain(|o| o.id != id);
                self.visitor = None;
            }
        }
        let raining = self.ambient.showing() == Some(crate::ambient::Show::Rain);
        for o in self.objs.iter_mut() {
            if let Some(b) = &mut o.blaze {
                let before = b.age();
                if b.tick(dt) {
                    o.blaze = None;
                } else if b.burning() && b.age() > 12_000 {
                    // Now and then the sky helps.
                    if before <= 12_000 && self.ambient.is_quiet() && o.rng.next_f32() < 0.35 {
                        self.ambient.request(crate::ambient::Show::Rain, o.x);
                    }
                    if raining && b.age() > 21_000 {
                        b.douse();
                    }
                }
            }
            o.anim_ms += dt;
            o.hold_ms = (o.hold_ms - dt).max(0);
            if o.fill == 1 {
                o.refill_ms -= dt;
                if o.refill_ms <= 0 {
                    o.fill = 0;
                }
            }
        }
        if edit {
            return;
        }
        // Kelebekler birbirini görür: konumlar adım başında alınır.
        let others: Vec<Option<(f32, f32)>> = self.objs.iter().map(|o| (o.def.role == Role::Butterfly).then_some((o.bx, o.by))).collect();
        for (i, o) in self.objs.iter_mut().enumerate() {
            if o.def.role == Role::Butterfly {
                o.fly(i, dt_ms.min(100), min_x, max_x, &others);
            }
        }
    }

    /// Makes sure that there is a butterfly: a visitor comes for `ms` if the user has none.
    pub fn invite_butterfly(&mut self, x: f32, ms: i64) {
        if self.objs.iter().any(|o| o.def.role == Role::Butterfly) {
            return;
        }
        let Some(d) = placeable().find(|d| d.role == Role::Butterfly) else { return };
        let mut s = Settings::default();
        s.objects = vec![ObjectSettings { enabled: true, lift: BUTTERFLY_HIGH, ..ObjectSettings::for_def(d) }];
        let mut w = World::new();
        w.sync(&s, true, x, x);
        if let Some(o) = w.objs.pop() {
            self.objs.push(o.clone());
            self.visitor = Some((o, ms));
        }
    }

    /// The nearest butterfly flies there next. True: it is there.
    pub fn lure(&mut self, x: f32, lift: f32) -> bool {
        let near = self.objs.iter_mut().filter(|o| o.def.role == Role::Butterfly && o.startle_ms == 0).min_by(|a, b| (a.bx - x).abs().total_cmp(&(b.bx - x).abs()));
        if let Some(o) = near {
            (o.tx, o.ty, o.friend, o.pause_ms) = (x, lift.clamp(BUTTERFLY_LOW, BUTTERFLY_HIGH), None, 0);
            (o.retarget_ms, o.called_ms) = (1000, 300);
            return (o.bx - x).abs() < 30.0 && (o.by - o.ty).abs() < 14.0;
        }
        false
    }

    /// A pet jumps at it: the butterfly goes up over the paws at `x`.
    pub fn rise(&mut self, id: &str, x: f32) {
        if let Some(o) = self.objs.iter_mut().find(|o| o.id == id && o.def.role == Role::Butterfly) {
            o.startle_ms = 700;
            o.pause_ms = 0;
            o.friend = None;
            (o.tx, o.ty) = (x, BUTTERFLY_HIGH + 14.0);
            o.retarget_ms = 2500;
        }
    }

    /// The pet has reached it: the butterfly flees up and away.
    pub fn startle(&mut self, id: &str, from_x: f32) {
        if let Some(o) = self.objs.iter_mut().find(|o| o.id == id && o.def.role == Role::Butterfly) {
            let dir = if o.bx >= from_x { 1.0 } else { -1.0 };
            o.startle_ms = 1600;
            o.pause_ms = 0;
            o.friend = None;
            o.tx = o.bx + dir * 130.0;
            o.ty = BUTTERFLY_HIGH + 10.0;
            o.retarget_ms = 2500;
        }
    }

    /// Kediye bildirilecek objeler (gizliyse boş).
    pub fn infos(&self) -> Vec<ObjInfo> {
        if !self.visible {
            return Vec::new();
        }
        self.objs.iter().map(|o| o.info()).collect()
    }

    /// Kedi kabı boşalttı: yeniden dolma sayacı başlar.
    /// Fire has reached this object. Only a scratching post burns.
    pub fn ignite(&mut self, id: &str) {
        if let Some(o) = self.objs.iter_mut().find(|o| o.id == id && o.def.role == Role::Scratch && o.blaze.is_none() && o.lift < 4.0) {
            o.blaze = Some(crate::blaze::Blaze::default());
        }
    }

    /// Somebody splashes water about: what burns within reach goes out.
    pub fn douse(&mut self, x: f32) {
        for o in self.objs.iter_mut().filter(|o| (o.x - x).abs() < DOUSE_FAR) {
            if let Some(b) = &mut o.blaze {
                b.douse();
            }
        }
    }

    pub fn consume(&mut self, id: &str) {
        let sure = self.refill_after_ms;
        if let Some(o) = self.objs.iter_mut().find(|o| o.id == id) {
            if matches!(o.def.role, Role::Food | Role::Water) {
                o.fill = 1;
                o.refill_ms = sure;
            }
        }
    }

    /// Kabı hemen doldurur (düzenleme modunda tıklayınca).
    pub fn refill(&mut self, id: &str) {
        if let Some(o) = self.objs.iter_mut().find(|o| o.id == id) {
            o.fill = 0;
            o.hold_ms = DOLU_KALMA_MS;
        }
    }

    /// Dolu kaba dokunuldu: bekleme biter, kediler gidebilir.
    pub fn release(&mut self, id: &str) {
        if let Some(o) = self.objs.iter_mut().find(|o| o.id == id) {
            o.hold_ms = 0;
        }
    }

    /// Bütün kapları doldurur (test modu).
    /// Somebody wants the post now: a burnt one is replaced at once. True: it stands there and can be used.
    pub fn fresh_post(&mut self) -> bool {
        let mut ready = true;
        for b in self.objs.iter_mut().filter_map(|o| o.blaze.as_mut()) {
            b.renew();
            ready = false;
        }
        ready
    }

    pub fn fill_all(&mut self) {
        for o in self.objs.iter_mut() {
            o.fill = 0;
            o.hold_ms = 0;
        }
    }

    /// Objeyi taşır (düzenleme modu). Zemine yakınsa zemine oturtur; döndürülen değer yeni yükseklik.
    pub fn move_to(&mut self, id: &str, x: f32, lift: f32) -> Option<f32> {
        let o = self.objs.iter_mut().find(|o| o.id == id)?;
        o.x = x;
        o.lift = if lift < 8.0 { 0.0 } else { lift };
        if o.def.role == Role::Butterfly {
            o.bx = o.x;
            o.by = o.lift;
            o.tx = o.x;
            o.ty = o.lift;
        }
        Some(o.lift)
    }

    pub fn get(&self, id: &str) -> Option<&Obj> {
        self.objs.iter().find(|o| o.id == id)
    }

    /// Objelerin zeminden en yüksek noktası (ekran pikseli, `scale` dünya ölçeği); pencere yüksekliği için.
    pub fn top_px(&self, scale: f32) -> i32 {
        if !self.visible {
            return 0;
        }
        let ws = scale;
        self.objs
            .iter()
            .map(|o| {
                // Kelebek 100'e kadar uçar (+ sallanma): pencere her kare boyut değiştirmesin.
                let lift = if o.def.role == Role::Butterfly { o.lift.max(110.0) } else { o.lift };
                // Flames, smoke, and the new post on its way down.
                let lift = lift + o.blaze.as_ref().map_or(0.0, |b| b.coming.map_or(100.0, |h| h + 60.0));
                (lift * ws + o.def.frame_h as f32 * o.draw_scale(scale)).ceil() as i32
            })
            .max()
            .unwrap_or(0)
            .max((self.air_top() * ws).ceil() as i32)
    }

    /// Sahnenin değişip değişmediğini anlamak için özet.
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.visible.hash(&mut h);
        self.edit.hash(&mut h);
        self.ambient.key().hash(&mut h);
        self.festive.key().hash(&mut h);
        if self.visible {
            for o in &self.objs {
                o.id.hash(&mut h);
                (o.x.round() as i32, o.lift.round() as i32, o.size.to_bits(), o.opacity, o.frame(), o.left).hash(&mut h);
                o.blaze.as_ref().map(|b| b.key()).hash(&mut h);
            }
        }
        h.finish()
    }
}

/// Yuvarlanabilir topun görünüşü (yumak) ve ölçeği.
pub fn ball_def() -> Option<&'static ObjDef> {
    catalog().iter().find(|d| d.role == Role::Ball)
}

/// Yumak topunun ekran resmi.
pub struct BallImage {
    /// BGRA, önceden çarpılmış alfa.
    pub bgra: Vec<u8>,
    pub w: i32,
    pub h: i32,
}

/// Yumağın gövdesi kare içinde bu dairedir; dışında kalan her şey iptir.
const YUMAK_MERKEZ: f32 = 10.5;
const YUMAK_YARICAP: f32 = 11.1;
/// Bir turda kaç ayrı dönme resmi var (her birinin pikselleri yerine oturur).
pub const BALL_STEPS: u32 = 24;

/// Çizilen yumağın yarıçapı (oyun pikseli). `size`: beside the world.
pub fn ball_radius(size: f32) -> Option<f32> {
    Some(YUMAK_MERKEZ * ball_def()?.scale * size)
}

/// Yumağın bir andaki görünüşü. Aynı değer aynı resimdir (önbellek anahtarı).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallLook {
    /// 0 ile BALL_STEPS arası dönme adımı.
    pub step: u32,
    /// İp solda mı (yumak sağa gidiyor).
    pub tail_left: bool,
    /// Yükseklik yüzdesi: 100 yuvarlak, düşünce azalır.
    pub squash_pct: u32,
    /// The flying disc, and how far it leans: -1, 0, 1.
    pub disc: Option<i8>,
}

impl BallLook {
    pub const DURGUN: BallLook = BallLook { step: 0, tail_left: false, squash_pct: 100, disc: None };

    pub fn of(b: &crate::ball::Ball) -> BallLook {
        if b.is_disc() {
            let lean = if b.is_held() || b.h() <= 0.0 { 0 } else if b.info().vh > 25.0 { 1 } else if b.info().vh < -70.0 { -1 } else { 0 };
            let lean = if b.vx() < 0.0 { -lean } else { lean };
            return BallLook { step: (b.angle() / std::f32::consts::TAU * DISC_STEPS as f32) as u32 % DISC_STEPS, tail_left: false, squash_pct: 100, disc: Some(lean) };
        }
        BallLook {
            disc: None,
            step: (b.angle() / std::f32::consts::TAU * BALL_STEPS as f32).round() as u32 % BALL_STEPS,
            tail_left: b.tail() < 0.0,
            squash_pct: ((b.squash() * 25.0).round() as u32) * 4,
        }
    }
}

const DISC_STEPS: u32 = 4;
/// The flying disc from the side: o outline, # red, + light, w cream, d dark.
const DISC: [&str; 6] = [
    ".......oooooooooooo.......",
    "...oooo++++++######oooo...",
    ".oo++++wwwwwwwwwwww####oo.",
    "o#########################",
    "oddddddddddddddddddddddddo",
    ".oooooooooooooooooooooooo.",
];

/// Less than one screen pixel per pixel of the drawing: painted `n` times as big first, then every `n` by `n` pixels become
/// one. The picture keeps its lower edge and its middle.
fn reduced(k: f32, paint: impl Fn(f32) -> BallImage) -> BallImage {
    if k >= 0.995 {
        return paint(k);
    }
    let n = (1.0 / k.max(0.05)).ceil() as i32;
    let big = paint(k * n as f32);
    let (w, h) = ((big.w + n - 1) / n, (big.h + n - 1) / n);
    let (left, top) = ((w * n - big.w) / 2, h * n - big.h);
    let mut sum = vec![0u32; (w * h * 4) as usize];
    for y in 0..big.h {
        for x in 0..big.w {
            let (to, from) = (((y + top) / n * w + (x + left) / n) as usize * 4, (y * big.w + x) as usize * 4);
            (0..4).for_each(|i| sum[to + i] += big.bgra[from + i] as u32);
        }
    }
    BallImage { bgra: sum.into_iter().map(|v| (v / (n * n) as u32) as u8).collect(), w, h }
}

fn disc_image(k: f32, look: BallLook, lean: i8) -> BallImage {
    // Two rows of room above and below for a leaning disc.
    let (cols, rows) = (DISC[0].len(), DISC.len() + 4);
    let at = |x: usize, y: i32| -> Option<(u32, u32, u32)> {
        let row = DISC.get(usize::try_from(y).ok()?)?.as_bytes();
        // The spin: a light spot travels along the middle rows.
        let spot = (look.step as usize * 6 + 3, look.step as usize * 6 + 6);
        Some(match row[x] {
            b'.' => return None,
            b'o' => (74, 26, 32),
            b'+' => (246, 118, 100),
            b'w' => (252, 238, 214),
            b'd' => (150, 34, 44),
            _ if y == 3 && (x == 0 || x + 1 == cols) => (74, 26, 32),
            _ if y == 3 && (spot.0..spot.1).contains(&x) => (252, 238, 214),
            _ => (222, 58, 58),
        })
    };
    let (w, h) = (((cols as f32 * k).round() as i32).max(1), ((rows as f32 * k).round() as i32).max(1));
    let mut bgra = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = (((x as f32 + 0.5) / k) as usize, ((y as f32 + 0.5) / k) as i32);
            let cx = cx.min(cols - 1);
            // Leaning: whole columns move up or down in pixels of the picture. The picture stands on its last row.
            let up = (lean as f32 * (cx as f32 / (cols - 1) as f32 * 4.0 - 2.0)).round() as i32;
            let base = if lean == 0 { 4 } else { 2 };
            if let Some((r, g, b)) = at(cx, cy - base + up) {
                bgra[((y * w + x) * 4) as usize..][..4].copy_from_slice(&[b as u8, g as u8, r as u8, 255]);
            }
        }
    }
    BallImage { bgra, w, h }
}

/// Yumağın resmi: `scale` dünya ölçeği, `size` topun dünyaya oranı; en yakın komşu büyütülmüş, 1 altında alan ortalaması.
/// Gövde döner, ip dönmez: hep yerde ve gidişin arkasındadır. Gövde resmin yatay ortasındadır, ip yer
/// değiştirince yumak zıplamaz.
pub fn ball_image(scale: f32, size: f32, look: BallLook) -> Option<BallImage> {
    let d = ball_def()?;
    if let Some(lean) = look.disc {
        return Some(reduced(scale * size, |k| disc_image(k, look, lean)));
    }
    Some(reduced(scale * d.scale * size, |k| toy_image(d, k, look)))
}

fn toy_image(d: &ObjDef, k: f32, look: BallLook) -> BallImage {
    let half = d.frame_w as f32 - YUMAK_MERKEZ;
    let w = ((2.0 * half * k).round() as i32).max(1);
    let h = ((d.frame_h as f32 * k).round() as i32).max(1);
    let (sin, cos) = (look.step as f32 * std::f32::consts::TAU / BALL_STEPS as f32).sin_cos();
    let sq = look.squash_pct.clamp(50, 100) as f32 / 100.0;
    let bottom = 2.0 * YUMAK_MERKEZ;
    let govde = |x: f32, y: f32| (x * x + y * y).sqrt() <= YUMAK_YARICAP;
    let oku = |x: f32, y: f32| -> [u8; 4] {
        if x < 0.0 || y < 0.0 || x >= d.frame_w as f32 || y >= d.frame_h as f32 {
            return [0; 4];
        }
        d.pixel(0, x as u32, y as u32)
    };
    let mut bgra = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        // Çizim pikseline oturt: dönen gövdenin pikselleri de ötekilerle aynı büyüklükte kalır.
        let py = ((y as f32 + 0.5) / k).floor() + 0.5;
        for x in 0..w {
            let px = ((x as f32 + 0.5) / k).floor() + 0.5 - half;
            // Ezilme: alt kenar sabit, boy kısalır, en genişler.
            let (gx, gy) = (px * sq, bottom - (bottom - py) / sq - YUMAK_MERKEZ);
            let mut c = [0; 4];
            if govde(gx, gy) {
                let (rx, ry) = (gx * cos + gy * sin, -gx * sin + gy * cos);
                c = oku(rx + YUMAK_MERKEZ, ry + YUMAK_MERKEZ);
            }
            if c[3] == 0 {
                let tx = if look.tail_left { -px } else { px };
                if !govde(tx, py - YUMAK_MERKEZ) {
                    c = oku(tx + YUMAK_MERKEZ, py);
                }
            }
            let [r, g, b, a] = c;
            let o = ((y * w + x) * 4) as usize;
            bgra[o] = (b as u32 * a as u32 / 255) as u8;
            bgra[o + 1] = (g as u32 * a as u32 / 255) as u8;
            bgra[o + 2] = (r as u32 * a as u32 / 255) as u8;
            bgra[o + 3] = a;
        }
    }
    BallImage { bgra, w, h }
}
