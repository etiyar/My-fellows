//! Pikselli ayarlar paneli: çizim, yerleşim ve fare davranışı, platformdan bağımsız.
//! Panel kendi küçük piksel tuvalinde (sanal piksel) çizilir. Platform kabuğu tuvali tam sayı
//! katıyla büyütüp gösterir, fare konumunu sanal piksele çevirip `mouse_*` işlevlerine verir
//! ve dönen olayları uygulayıp kaydeder.
//!
//! Yerleşim: üstte hep görünen "Şu an: <mod>" satırı ile hızlı mod düğmeleri, altında sekmeler
//! (Karakterler, Davranış, Görünüm, Objeler, Modlar, Genel), sekmenin içeriği sığmazsa dikey kayar.
//! Panel `Settings` değerini kendisi değiştirmez: olay üretir, kabuk uygular ve `sync` çağırır.
//! (Panel yalnızca kendi kopyasını hemen günceller ki arayüz tık anında yanıt versin.)
use crate::dil::{t, tf, Language};
use crate::font::draw_text;
use crate::modlar::{Mode, Rule, When, ALL_DAYS, NORMAL};
use crate::objeler::{self, ObjectSettings};
use crate::pack::Pack;
use crate::settings::{snap_size, FlightArea, Frequency, Profile, Settings, Toy, SIZE_STEPS};
use crate::temperament::Temperament;

/// Yazının ekrandaki genişliği, seçili dilde. Yerleşim Türkçe yazıyla çağrılır, ölçü ve çizim çeviriyle yapılır.
fn text_width(s: &str) -> i32 {
    crate::font::text_width(t(s))
}

/// Eylem şalterleri: (etiket, eylem adı). Yalnız ilgili klibi olan karakterlerde görünür.
pub const ACTION_LIST: [(&str, &str); 6] = [
    ("Yürüyüş", "walk"),
    ("Koşma", "run"),
    ("Gerinme", "stretch"),
    ("Esneme", "yawn"),
    ("Yuvarlanma", "roll"),
    ("Uyku", "sleep"),
];

/// Yalnız ilgili klibi olan karakterlerde görünen eylemler.
pub const ACTION_EXTRA: [(&str, &str); 3] = [("Uçuş", "fly"), ("Kanat çırpma", "flap"), ("Ateş", "fire")];

/// Tepsideki "Eylem başlat" öğeleri: (etiket, eylem adı).
pub const TRIGGER_LIST: [(&str, &str); 27] = [
    ("Yürü", "walk"),
    ("Koş", "run"),
    ("Pati vur", "swat"),
    ("Gerin", "stretch"),
    ("Esne", "yawn"),
    ("Yuvarlan", "roll"),
    ("Yalan", "lick"),
    ("Kuyruk salla", "tail"),
    ("Kulak oynat", "ear"),
    ("Uyu", "sleep"),
    ("Yerini ısıtıp uyu", "warmbed"),
    ("Uyandır / okşa", "wake"),
    ("Uç", "fly"),
    ("Ateş püskürt", "fire"),
    ("Ateş geçişi", "strafe"),
    ("Kanat çırp", "flap"),
    ("Ye", "eat"),
    ("İç", "drink"),
    ("Tırmala", "scratch"),
    ("Yatakta uyu", "bed"),
    ("Kutuya gir", "box"),
    ("Güneşlen", "sun"),
    ("Kelebeği izle", "butterfly"),
    ("Sahne oynat", "scene"),
    ("Kızdır", "tease"),
    ("Sırtta uçuş", "ride"),
    ("Hava olayı", "weather"),
];

/// Paketteki klipler bu eylemi oynatmaya yetiyor mu? (Motorun eylem seçme koşullarıyla aynı.)
pub fn can_do(pack: &Pack, action: &str) -> bool {
    const SIDES: [&str; 2] = ["left", "right"];
    let has = |base: &str| SIDES.iter().any(|s| pack.has(&format!("{base}_{s}")));
    let can_sleep = || {
        SIDES.iter().any(|s| {
            pack.has(&format!("lie_{s}"))
                && ["", "_flop", "_head"]
                    .iter()
                    .any(|st| pack.has(&format!("sleepin{st}_{s}")) && pack.has(&format!("sleep{st}_{s}")))
        })
    };
    match action {
        "sleep" | "bed" | "sun" => can_sleep(),
        "fly" => has("takeoff") && has("fly") && has("land"),
        "fire" => has("breath"),
        "warmbed" => can_sleep() && SIDES.iter().all(|s| ["warmbed", "beddown", "turn", "stand"].iter().all(|c| pack.has(&format!("{c}_{s}")))),
        "strafe" => can_do(pack, "fly") && SIDES.iter().any(|s| crate::gecis::var(pack, s)),
        "box" => pack.has("sit_breath"),
        "butterfly" => has("turn") || (has("stalk") && has("pounce")),
        // Only scenes the pet starts by itself: object scenes are tried through their object.
        "scene" => pack.clips.values().any(|c| c.scene.as_ref().is_some_and(|s| s.object.is_none() && s.weight > 0.0)),
        // The pet that annoys also needs its panic run, on both sides.
        "tease" => {
            pack.clips.values().any(|c| c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some("tease")))
                && SIDES.iter().all(|s| ["panic", "brake", "look"].iter().all(|c| pack.has(&format!("{c}_{s}"))))
        }
        "ride" => crate::dene::ride_scene(pack).is_some(),
        // The sky belongs to nobody, so every pet offers it.
        "wake" | "weather" => true,
        a => has(a),
    }
}

/// Some pets sniff the ground where others lick a paw (`koklama` in `kedi.json`).
pub fn relabel_sniff(tests: &mut [(&'static str, &'static str)]) {
    for test in tests.iter_mut().filter(|t| t.1 == "lick") {
        test.0 = "Yeri kokla";
    }
}

/// Bir karakterin tepsiden başlatılabilecek eylemleri.
pub fn triggers_for(pack: &Pack) -> Vec<(&'static str, &'static str)> {
    TRIGGER_LIST.iter().copied().filter(|(_, a)| can_do(pack, a)).collect()
}

const FREQ_LIST: [(&str, Frequency); 4] = [
    ("Kapalı", Frequency::Off),
    ("Seyrek", Frequency::Rare),
    ("Normal", Frequency::Normal),
    ("Sık", Frequency::Often),
];

const DAY_LABELS: [&str; 7] = ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"];
const SIZE_PCT: [u8; 5] = [100, 90, 80, 67, 50];
/// Obje ve top boyutu adımları (yüzde).
const OBJ_SIZE_STEPS: [u16; 6] = [50, 75, 100, 150, 200, 300];
/// Ayarlayıcı (stepper) düğmelerinin başladığı sütun (kart içi).
const STEP_X: i32 = 72;

/// Panele verilen karakter bilgisi (kabuk `PetInfo`dan doldurur).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatInfo {
    pub key: String,
    pub name: String,
    pub can_walk: bool,
    pub can_run: bool,
    pub can_stretch: bool,
    pub can_yawn: bool,
    pub can_roll: bool,
    pub can_sleep: bool,
    pub can_fly: bool,
    pub can_flap: bool,
    pub can_fire: bool,
    /// Ateş geçişi çizimi var.
    pub strafe: bool,
    /// Pets this one can take on its back (guests of its `ride` scene).
    pub riders: Vec<String>,
    /// Scenes with a button of their own in the test menu.
    pub together: Vec<crate::behavior::together::Offer>,
    /// Denenebilen eylemler: (etiket, eylem adı).
    pub tests: Vec<(&'static str, &'static str)>,
}

impl CatInfo {
    /// Yetenekler paketteki kliplerden okunur.
    pub fn from_pack(key: &str, name: &str, pack: &Pack) -> CatInfo {
        CatInfo {
            key: key.to_string(),
            name: name.to_string(),
            can_walk: can_do(pack, "walk"),
            can_run: can_do(pack, "run"),
            can_stretch: can_do(pack, "stretch"),
            can_yawn: can_do(pack, "yawn"),
            can_roll: can_do(pack, "roll"),
            can_sleep: can_do(pack, "sleep"),
            can_fly: can_do(pack, "fly"),
            can_flap: can_do(pack, "flap"),
            can_fire: can_do(pack, "fire"),
            strafe: can_do(pack, "strafe"),
            riders: pack.clips.values().filter_map(|c| c.scene.as_ref()).filter(|s| s.role.as_deref() == Some("ride")).flat_map(|s| s.guests.iter().map(|g| g.pet.clone())).collect(),
            together: crate::behavior::together::offers(pack),
            tests: {
                let buyuk = crate::behavior::Cat::new(key, std::sync::Arc::new(pack.clone()), crate::temperament::Params::from_temperament(&crate::temperament::Temperament::dengeli()), crate::rng::Rng::new(1), 0.0).buyuk();
                triggers_for(pack).into_iter().filter(|t| !(buyuk && matches!(t.1, "bed" | "box"))).collect()
            },
        }
    }

    fn can(&self, action: &str) -> bool {
        match action {
            "walk" => self.can_walk,
            "run" => self.can_run,
            "stretch" => self.can_stretch,
            "yawn" => self.can_yawn,
            "roll" => self.can_roll,
            "sleep" => self.can_sleep,
            "fly" => self.can_fly,
            "flap" => self.can_flap,
            "fire" => self.can_fire,
            _ => false,
        }
    }
}

/// Panelden çıkan, kabuğun uygulayıp kaydedeceği değişiklikler.
#[derive(Debug, Clone, PartialEq)]
pub enum PanelEvent {
    /// (kedi sırası, profil)
    Profile(usize, Profile),
    /// (kedi sırası, eylem, açık mı)
    Action(usize, &'static str, bool),
    Autostart(bool),
    MousePlay(Frequency),
    BallPlay(Frequency),
    Toy(Toy),
    Strafe(Frequency),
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
    /// (kedi sırası, boyut onda bir birim: 15 = 1,5x)
    Size(usize, u8),
    /// (kedi sırası, hareket alanı)
    Area(usize, FlightArea),
    /// Genel opaklık, yüzde.
    Opacity(u8),
    /// Zemin kayması (ekran pikseli).
    GroundOffset(i32),
    /// Elle mod seçimi; `None` otomatik (kurallar karar verir).
    ModeSelect(Option<String>),
    /// Adı aynı olan modun tümüyle yeni hali.
    ModeSet(Mode),
    ModeAdd(String),
    ModeRemove(String),
    /// (kural sırası, yeni kural)
    RuleSet(usize, Rule),
    RuleAdd(Rule),
    RuleRemove(usize),
    /// Kaldırılmış karakterin klasör adı: geri al.
    Restore(String),
    /// Bekleyen karakter güncellemesi (anahtar): `true` güncelle, `false` şimdi değil.
    CharacterUpdate(String, bool),
    /// (obje kimliği, açık mı)
    ObjectEnabled(String, bool),
    /// (obje kimliği, boyut yüzdesi 30 ile 300)
    ObjectSize(String, u16),
    /// (obje kimliği, görünürlük yüzdesi 20 ile 100; 100 tam görünür)
    ObjectOpacity(String, u8),
    /// Objeyi varsayılan konuma döndür (obje kimliği). Panel kendi kopyasında x ve lift'i sıfırlar;
    /// kabuk dünyayı ayrıca senkronlar.
    ObjectReset(String),
    /// Oyun topunun boyutu, yüzde (50 ile 300).
    BallSize(u16),
    /// Uçan kelebek sayısı.
    Butterflies(u8),
    /// "Objeleri düzenle" düğmesi: kabuk sürükleyerek yerleştirme kipini açar.
    EditObjects,
    /// "Güncellemeleri denetle (açılışta bir kez)" anahtarı.
    UpdateCheck(bool),
    /// Arayüz dili.
    Language(Language),
    /// "Şimdi denetle" düğmesi.
    UpdateNow,
    /// The festive show, now.
    Celebrate,
    /// "Hareketler" kartındaki aç/kapa.
    Extra(Extra, bool),
    /// Dene sekmesi: bu eylemleri hemen başlat.
    Test(crate::dene::Adim),
    /// Bring the pets of this scene together and play it (clip without its side).
    Together(String),
    /// Sırayla dene; boş liste durdurur.
    TestCycle(Vec<crate::dene::Adim>),
    /// Test günlüğü ve hızlı süreler.
    TestMode(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    Shadow,
    Shock,
    Clock,
    Gestures,
    Greet,
    Pairs,
    Care,
    Scenes,
    Effects,
    Ambient,
    Festive,
    Moods,
    Screens,
    Windows,
}

impl Extra {
    pub const ALL: [(Extra, &'static str); 14] = [
        (Extra::Festive, "Yılbaşı modu"),
        (Extra::Shadow, "Zemin gölgesi"),
        (Extra::Shock, "Şarja takınca elektrik çarpsın"),
        (Extra::Clock, "Saate ve pile uysunlar"),
        (Extra::Gestures, "İki ve üç tıkla oynasınlar"),
        (Extra::Greet, "Dönünce karşılasınlar"),
        (Extra::Pairs, "Birlikte oynasınlar"),
        (Extra::Care, "Kendi bakımları"),
        (Extra::Scenes, "Çizili sahneler"),
        (Extra::Effects, "Toz ve duman efektleri"),
        (Extra::Ambient, "Hava ve gece"),
        (Extra::Moods, "Duygu işaretleri"),
        (Extra::Screens, "Yan ekranlarda da dolaşsınlar"),
        (Extra::Windows, "Pencerelerin üstünde dursunlar"),
    ];

    pub fn get(self, s: &Settings) -> bool {
        match self {
            Extra::Shadow => s.shadow_pct > 0,
            Extra::Shock => s.shock_effect,
            Extra::Clock => s.clock_behaviour,
            Extra::Gestures => s.gestures,
            Extra::Greet => s.greet,
            Extra::Pairs => s.pair_play,
            Extra::Care => s.self_care,
            Extra::Scenes => s.scenes,
            Extra::Effects => s.effects,
            Extra::Ambient => s.ambient,
            Extra::Festive => s.festive,
            Extra::Moods => s.mood_signs,
            Extra::Screens => s.side_screens,
            Extra::Windows => s.windows,
        }
    }

    pub fn set(self, s: &mut Settings, on: bool) {
        match self {
            Extra::Shadow => s.shadow_pct = if on { 35 } else { 0 },
            Extra::Shock => s.shock_effect = on,
            Extra::Clock => s.clock_behaviour = on,
            Extra::Gestures => s.gestures = on,
            Extra::Greet => s.greet = on,
            Extra::Pairs => s.pair_play = on,
            Extra::Care => s.self_care = on,
            Extra::Scenes => s.scenes = on,
            Extra::Effects => s.effects = on,
            Extra::Ambient => s.ambient = on,
            Extra::Festive => s.festive = on,
            Extra::Moods => s.mood_signs = on,
            Extra::Screens => s.side_screens = on,
            Extra::Windows => s.windows = on,
        }
    }
}

/// Sekmeler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Karakterler,
    Davranis,
    Gorunum,
    Objeler,
    Modlar,
    Genel,
    Dene,
}

impl Tab {
    pub const ALL: [Tab; 7] = [Tab::Karakterler, Tab::Davranis, Tab::Gorunum, Tab::Objeler, Tab::Modlar, Tab::Genel, Tab::Dene];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Karakterler => "Karakterler",
            Tab::Davranis => "Davranış",
            Tab::Gorunum => "Görünüm",
            Tab::Objeler => "Objeler",
            Tab::Modlar => "Modlar",
            Tab::Genel => "Genel",
            Tab::Dene => "Dene",
        }
    }
}

/// Şu an görünen ve tıklanabilir bir parça (test ve önizleme yardımcısı).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    /// Parçanın türü ve parametreleri (`Debug` metni), ör. `Size(0, 15)`.
    pub id: String,
    pub label: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

type Rgb = (u8, u8, u8);
const BG: Rgb = (26, 25, 24);
const CARD: Rgb = (37, 35, 33);
const INK: Rgb = (208, 204, 198);
const INK_SOFT: Rgb = (152, 146, 138);
const CHIP: Rgb = (56, 52, 48);
const CHIP_SHADE: Rgb = (18, 17, 16);
const HOVER: Rgb = (86, 78, 70);
// ACCENT üstünde ON_ACCENT yazı en az 4,5 karşıtlık verir (ölçüm: tests/panel.rs).
const ACCENT: Rgb = (242, 140, 40);
const ACCENT_DARK: Rgb = (255, 166, 77);
const ACCENT_LIGHT: Rgb = (255, 190, 120);
const TRACK: Rgb = (18, 17, 16);
const CREAM: Rgb = (255, 255, 255);
/// Kutu kenarları.
const EDGE: Rgb = (74, 68, 62);
/// Turuncu dolgu üstündeki yazı (beyaz okunmaz).
const ON_ACCENT: Rgb = (28, 20, 12);
/// Çizim dış çizgisi (karakter simgeleri).
const OUTLINE: Rgb = (62, 44, 40);

const W: i32 = 340;
const H: i32 = 344;
const PAD: i32 = 8;
/// Kaydırma çubuğunun ayırdığı sağ boşluk.
const SB_W: i32 = 8;
const RIGHT: i32 = W - PAD - SB_W;
const CARD_W: i32 = RIGHT - PAD;
const CHIP_H: i32 = 14;
const TAB_H: i32 = 16;
/// Etiketli satırlarda düğmelerin başladığı sütun (kart içi).
const LABEL_W: i32 = 64;

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Tab(Tab),
    QuickMode(Option<String>),
    ModeEdit(String),
    /// 0 gizli, 1 uyku, 2 kaçış.
    ModeFlag(u8),
    ModeOpacity(Option<u8>),
    ModeSize(u8),
    ModeMouse(Option<Frequency>),
    ModeBall(Option<Frequency>),
    /// Modun "Objeler görünsün" anahtarı.
    ModeObjects,
    ModeDelete,
    ModeNew,
    RuleSwitch(usize),
    RuleSelect(usize),
    RuleMode(usize),
    RuleDelete(usize),
    /// (kural, alan: 0 başlangıç saati, 1 başlangıç dakikası, 2 bitiş saati, 3 bitiş dakikası, yön)
    RuleTime(usize, u8, i8),
    RuleDay(usize, u8),
    AddTimeRule,
    AddAppRule,
    AppPick(String),
    Size(usize, u8),
    Area(usize, FlightArea),
    Enabled(usize),
    Export(usize),
    Remove(usize),
    AddCharacter,
    Restore(String),
    CharacterUpdate(String, bool),
    Profile(usize, Profile),
    Slider(usize, usize),
    Action(usize, &'static str),
    Mouse(Frequency),
    Ball(Frequency),
    Toy(Toy),
    Strafe(Frequency),
    Opacity(u8),
    GroundStep(i32),
    Autostart,
    ObjEnabled(String),
    /// (obje kimliği, yön: -1 küçült, 1 büyüt)
    ObjSizeStep(String, i8),
    ButterflyStep(i8),
    ObjOpacityStep(String, i8),
    ObjReset(String),
    BallStep(i8),
    EditObjects,
    UpdateCheck,
    UpdateNow,
    Language(Language),
    Extra(Extra),
    Celebrate,
    /// Dene: kimin deneneceği (`None` hepsi).
    TestWho(Option<usize>),
    TestRun(&'static str),
    Together(String),
    TestCycle,
    TestMode,
    /// "Ayrıntı" aç/kapa; anahtar "kedi:<anahtar>", "obje:<kimlik>" ya da "mod".
    Details(String),
}

#[derive(Clone, Debug)]
struct Widget {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    kind: Kind,
    label: String,
    /// Kaymayan üst bölüm (başlık ve sekmeler).
    fixed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CardKind {
    Plain,
    /// Simge, ad yanında; sağ üstte küçük resim.
    Thumb(usize),
    /// Yalnız simge.
    Icon(usize),
}

#[derive(Clone, Debug)]
struct Card {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    kind: CardKind,
}

#[derive(Clone, Debug)]
struct Text {
    x: i32,
    y: i32,
    s: String,
    color: Rgb,
    fixed: bool,
}

#[derive(Clone)]
pub struct Panel {
    settings: Settings,
    autostart: bool,
    cats: Vec<CatInfo>,
    removed: Vec<String>,
    apps: Vec<String>,
    active_mode: String,
    icons: Vec<crate::pet::IconStyle>,
    thumbs: Vec<Option<crate::pet::Thumb>>,
    tab: Tab,
    scroll: i32,
    content_h: i32,
    /// İçerik görünümünün üst kenarı (tuval pikseli).
    vy0: i32,
    widgets: Vec<Widget>,
    texts: Vec<Text>,
    cards: Vec<Card>,
    /// Yerleşim kurulurken: eklenenler kaymayan bölümden mi?
    fixed: bool,
    hover: Option<Kind>,
    pressed: Option<Kind>,
    drag: Option<Kind>,
    scroll_drag: bool,
    /// İkinci tık bekleyen tehlikeli düğme (kaldır, mod sil).
    confirm: Option<Kind>,
    /// Modlar sekmesinde düzenlenen mod.
    edit_mode: String,
    sel_rule: Option<usize>,
    app_list_open: bool,
    /// Güncelleme denetimi durum metni (Genel sekmesi).
    update_status: String,
    /// Karakter ekleme sonucu (Karakterler sekmesi); satırlar '\n' ile ayrılır.
    add_status: String,
    /// Kararı bekleyen karakter güncellemeleri: (anahtar, ad).
    char_updates: Vec<(String, String)>,
    /// Dene sekmesi: seçili karakter (`None` hepsi), döngü ve test günlüğü.
    test_who: Option<usize>,
    cycling: bool,
    /// How the scene that was asked for is getting on.
    together_status: String,
    test_mode: bool,
    /// Açık "Ayrıntı" bölümleri.
    open_details: Vec<String>,
    dirty: bool,
    buf: Vec<u8>,
}

impl Panel {
    pub fn new(settings: &Settings, cats: &[CatInfo], autostart: bool) -> Panel {
        let mut p = Panel {
            settings: settings.clone(),
            autostart,
            cats: cats.to_vec(),
            removed: Vec::new(),
            apps: Vec::new(),
            active_mode: NORMAL.to_string(),
            icons: Vec::new(),
            thumbs: Vec::new(),
            tab: Tab::Karakterler,
            scroll: 0,
            content_h: 0,
            vy0: 0,
            widgets: Vec::new(),
            texts: Vec::new(),
            cards: Vec::new(),
            fixed: false,
            hover: None,
            pressed: None,
            drag: None,
            scroll_drag: false,
            confirm: None,
            edit_mode: NORMAL.to_string(),
            sel_rule: None,
            app_list_open: false,
            update_status: String::new(),
            add_status: String::new(),
            char_updates: Vec::new(),
            test_who: None,
            cycling: false,
            together_status: String::new(),
            test_mode: false,
            open_details: Vec::new(),
            dirty: true,
            buf: vec![0; (W * H * 4) as usize],
        };
        Mode::ensure_defaults(&mut p.settings.modes);
        p.settings.ensure_objects();
        if let Some(m) = &p.settings.mode {
            p.active_mode = m.clone();
        }
        p.layout();
        p
    }

    /// Her hayvanın kafa simgesinin renkleri (sırası `cats` ile aynı). Verilmeyenler nötr çizilir.
    pub fn set_icons(&mut self, icons: &[crate::pet::IconStyle]) {
        self.icons = icons.to_vec();
        self.dirty = true;
    }

    /// Her hayvanın kartının sağ üstündeki küçük önizleme (oturuş karesi). Sırası `cats` ile aynı.
    pub fn set_thumbs(&mut self, thumbs: &[Option<crate::pet::Thumb>]) {
        self.thumbs = thumbs.to_vec();
        self.dirty = true;
    }

    /// Önizleme kutusunun boyutu (panel pikseli).
    pub const THUMB_W: u32 = 44;
    pub const THUMB_H: u32 = 28;

    /// Sanal piksel olarak panelin boyutu (sabit).
    pub fn size(&self) -> (i32, i32) {
        (W, H)
    }

    /// Karakter listesini baştan kurar (kaldırma, ekleme sonrası). Eski simge ve küçük resimler
    /// anahtara göre yeni sıraya taşınır; bayat kart ya da sıra kalmaz.
    pub fn set_cats(&mut self, cats: &[CatInfo]) {
        let old = std::mem::take(&mut self.cats);
        let pick_icon = |k: &str, me: &Panel| old.iter().position(|c| c.key == k).and_then(|i| me.icons.get(i).cloned());
        let icons: Vec<_> = cats.iter().map(|c| pick_icon(&c.key, self).unwrap_or_default()).collect();
        let thumbs: Vec<_> = cats
            .iter()
            .map(|c| old.iter().position(|o| o.key == c.key).and_then(|i| self.thumbs.get(i).cloned().flatten()))
            .collect();
        self.icons = icons;
        self.thumbs = thumbs;
        self.cats = cats.to_vec();
        self.confirm = None;
        self.test_who = None;
        self.cycling = false;
        self.relayout();
    }

    /// Sırayla deneme bitti ya da durdu.
    pub fn set_cycling(&mut self, on: bool) {
        if self.cycling != on {
            self.cycling = on;
            self.relayout();
        }
    }

    /// One line under the "Together" buttons, already translated.
    pub fn set_together_status(&mut self, s: &str) {
        if self.together_status != s {
            self.together_status = s.to_string();
            self.relayout();
        }
    }

    /// The pet that is picked in the test menu.
    pub fn tested_key(&self) -> Option<String> {
        self.test_who.and_then(|i| self.cats.get(i)).map(|c| c.key.clone())
    }

    /// Kaldırılmış (geri alınabilir) karakterlerin görünen adları; `Restore` bu adı geri verir.
    pub fn set_removed(&mut self, names: Vec<String>) {
        self.removed = names;
        self.relayout();
    }

    /// "Uygulama kuralı ekle" için çalışan programların exe adları.
    pub fn set_running_apps(&mut self, apps: Vec<String>) {
        let mut v: Vec<String> = Vec::new();
        for a in apps {
            let a = a.trim().to_string();
            if !a.is_empty() && !v.iter().any(|x| x.eq_ignore_ascii_case(&a)) {
                v.push(a);
            }
        }
        v.sort_by_key(|a| a.to_lowercase());
        self.apps = v;
        self.relayout();
    }

    /// Güncelleme denetiminin durum metni (ör. "Güncel (0.3.0)", "Yeni sürüm var: v0.3.1",
    /// "Denetlenemedi"). Genel sekmesinde "Şimdi denetle" düğmesinin altında görünür.
    pub fn set_update_status(&mut self, s: &str) {
        if self.update_status != s {
            self.update_status = s.to_string();
            self.relayout();
        }
    }

    /// Karakter ekleme sonucu (ör. dosyanın neden reddedildiği). Boş metin yazıyı kaldırır.
    pub fn set_add_status(&mut self, s: &str) {
        // Panel yazı tipinde alt çizgi yok; "?" çıkmasın.
        let s = s.replace(" _ ve - ", " alt çizgi ve tire ").replace(" _ and -", " underscore and dash").replace('_', " ");
        let s = s.as_str();
        if self.add_status != s {
            self.add_status = s.to_string();
            self.relayout();
        }
    }

    /// Kurulu karakterlerin bekleyen başka sürümleri: (anahtar, ad). Karakterler sekmesinin başında sorulur.
    pub fn set_character_updates(&mut self, v: Vec<(String, String)>) {
        if self.char_updates != v {
            self.char_updates = v;
            self.relayout();
        }
    }

    /// Şu an geçerli modun adı (üstteki "Şu an: ..." satırı).
    pub fn set_active_mode(&mut self, name: &str) {
        if self.active_mode != name {
            self.active_mode = name.to_string();
            self.relayout();
        }
    }

    /// Ayarlardaki değerleri panele yansıtır (karakterler, modlar, kurallar, genel ayarlar).
    pub fn sync(&mut self, settings: &Settings, autostart: bool) {
        self.settings = settings.clone();
        Mode::ensure_defaults(&mut self.settings.modes);
        self.settings.ensure_objects();
        self.autostart = autostart;
        if !self.settings.modes.iter().any(|m| m.name == self.edit_mode) {
            self.edit_mode = NORMAL.to_string();
        }
        if self.sel_rule.is_some_and(|i| i >= self.settings.rules.len()) {
            self.sel_rule = None;
        }
        self.relayout();
    }

    /// İçeriği `dy` sanal piksel aşağı kaydırır (eksi: yukarı). Fare tekerleği için.
    pub fn scroll(&mut self, dy: i32) {
        let before = self.scroll;
        self.scroll = (self.scroll + dy).clamp(0, self.max_scroll());
        if before != self.scroll {
            self.dirty = true;
        }
    }

    /// Panelin ayar kopyası (olaylar anında uygulanmış). Kabuk mod, kural, opaklık gibi toplu alanları buradan alır.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn set_tab(&mut self, tab: Tab) {
        if self.tab != tab {
            self.tab = tab;
            self.scroll = 0;
            self.confirm = None;
            self.relayout();
        }
    }

    /// Geçerli kaydırma konumu ve en büyük değeri.
    pub fn scroll_pos(&self) -> (i32, i32) {
        (self.scroll, self.max_scroll())
    }

    /// Çizimin yenilenmesi gerekiyor mu? Çağrı bayrağı sıfırlar.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Şu an tıklanabilir (merkezi görünen alanda) parçalar. Test ve önizleme için.
    pub fn controls(&self) -> Vec<Control> {
        self.widgets
            .iter()
            .filter_map(|w| {
                let (x, y) = self.screen_xy(w);
                let cy = y + w.h / 2;
                if !w.fixed && !(cy >= self.vy0 && cy < H - 4) {
                    return None;
                }
                Some(Control { id: format!("{:?}", w.kind), label: w.label.clone(), x, y, w: w.w, h: w.h })
            })
            .collect()
    }

    /// Geçerli sekmedeki tüm yazılar (etiketler ve metinler), kaydırmadan bağımsız.
    pub fn labels(&self) -> Vec<String> {
        let mut v: Vec<String> = self.texts.iter().map(|t| t.s.clone()).collect();
        v.extend(self.widgets.iter().filter(|w| !w.label.is_empty()).map(|w| w.label.clone()));
        v
    }

    // ---- Yerleşim ----

    fn max_scroll(&self) -> i32 {
        (self.content_h - (H - 4 - self.vy0)).max(0)
    }

    fn relayout(&mut self) {
        self.layout();
    }

    fn text(&mut self, x: i32, y: i32, s: &str, color: Rgb) {
        self.texts.push(Text { x, y, s: t(s).to_string(), color, fixed: self.fixed });
    }

    fn add(&mut self, x: i32, y: i32, w: i32, h: i32, kind: Kind, label: &str) {
        self.widgets.push(Widget { x, y, w, h, kind, label: t(label).to_string(), fixed: self.fixed });
    }

    fn chip_w(label: &str) -> i32 {
        text_width(label) + 10
    }

    /// Düğmeleri `x0`dan başlayarak dizer, `max_x`e sığmayınca `x0`a dönüp alt satıra geçer.
    /// Son satırın alt kenarını döndürür.
    fn chips(&mut self, x0: i32, y: i32, max_x: i32, items: &[(Kind, String)]) -> i32 {
        let (mut x, mut yy) = (x0, y);
        for (kind, label) in items {
            let w = Self::chip_w(label);
            if x + w > max_x && x > x0 {
                x = x0;
                yy += CHIP_H + 3;
            }
            self.add(x, yy, w, CHIP_H, kind.clone(), label);
            x += w + 4;
        }
        yy + CHIP_H
    }

    /// Soldaki etiketle bir düğme satırı; alt kenar ile bir boşluk döndürür (sonraki satırın y'si).
    fn labeled_chips(&mut self, ix: i32, y: i32, label: &str, items: &[(Kind, String)]) -> i32 {
        self.text(ix, y + 4, label, INK_SOFT);
        self.chips(ix + LABEL_W, y, RIGHT - 8, items) + 4
    }

    fn card_start(&mut self, y: i32, kind: CardKind) -> usize {
        self.cards.push(Card { x: PAD, y, w: CARD_W, h: 0, kind });
        self.cards.len() - 1
    }

    /// Kartı `bottom` alt kenarına kadar uzatır, sonraki kartın y'sini döndürür.
    fn card_end(&mut self, c: usize, bottom: i32) -> i32 {
        let h = bottom + 4 - self.cards[c].y;
        self.cards[c].h = h;
        self.cards[c].y + h + 6
    }

    fn freq_items(mk: impl Fn(Frequency) -> Kind) -> Vec<(Kind, String)> {
        FREQ_LIST.iter().map(|(l, f)| (mk(*f), l.to_string())).collect()
    }

    fn layout(&mut self) {
        self.widgets.clear();
        self.texts.clear();
        self.cards.clear();

        // Üst bölüm: etkin mod ve hızlı mod düğmeleri, sekmeler (kaymaz).
        self.fixed = true;
        let active = tf("Şu an: {}", &[t(&self.active_mode)]);
        self.text(PAD, 6, &active, ACCENT_DARK);
        let mut items = vec![(Kind::QuickMode(None), "Otomatik".to_string())];
        for m in &self.settings.modes.clone() {
            items.push((Kind::QuickMode(Some(m.name.clone())), m.name.clone()));
        }
        let bottom = self.chips(PAD, 18, W - PAD, &items);
        let tabs_y = bottom + 5;
        let mut x = PAD;
        // Yedi sekme: rahat dolgu sığmazsa dolgu ve boşluk daraltılarak çubuğa sığdırılır.
        let labels_w: i32 = Tab::ALL.iter().map(|t| text_width(t.label())).sum();
        let n = Tab::ALL.len() as i32;
        let sigar = |(p, g): (i32, i32)| labels_w + n * p + (n - 1) * g <= W - 2 * PAD;
        let (tpad, gap) = [(12, 3), (8, 2), (5, 1)].into_iter().find(|&o| sigar(o)).unwrap_or((3, 1));
        for t in Tab::ALL {
            let w = text_width(t.label()) + tpad;
            self.add(x, tabs_y, w, TAB_H, Kind::Tab(t), t.label());
            x += w + gap;
        }
        self.vy0 = tabs_y + TAB_H + 5;

        // Kayan içerik, içerik koordinatlarında (üst kenar 0).
        self.fixed = false;
        self.content_h = match self.tab {
            Tab::Karakterler => self.layout_characters(),
            Tab::Davranis => self.layout_behaviour(),
            Tab::Gorunum => self.layout_look(),
            Tab::Objeler => self.layout_objects(),
            Tab::Modlar => self.layout_modes(),
            Tab::Genel => self.layout_general(),
            Tab::Dene => self.layout_tests(),
        };
        self.scroll = self.scroll.clamp(0, self.max_scroll());
        self.dirty = true;
    }

    fn cat_card_header(&mut self, ci: usize, y: i32) {
        let name = self.cats[ci].name.clone();
        // Karakter adı çevrilmez ("Top" adlı kedi "Ball" olmasın).
        self.texts.push(Text { x: PAD + 8 + 16, y: y + 8, s: name, color: ACCENT_DARK, fixed: self.fixed });
    }

    fn details_open(&self, key: &str) -> bool {
        self.open_details.iter().any(|k| k == key)
    }

    /// "Ayrıntı" düğmesi; bölüm açıksa `true` döner.
    fn details_chip(&mut self, x: i32, y: i32, key: String) -> bool {
        let open = self.details_open(&key);
        let l = if open { "Ayrıntı -" } else { "Ayrıntı +" };
        self.add(x, y, Self::chip_w(l), CHIP_H, Kind::Details(key), l);
        open
    }

    fn layout_characters(&mut self) -> i32 {
        let mut y = 0;
        for (key, name) in self.char_updates.clone() {
            let ix = PAD + 8;
            let c = self.card_start(y, CardKind::Plain);
            let mut ry = y + 7;
            for l in wrap(&tf("{}: farklı bir sürüm geldi. Güncellensin mi?", &[&name]), ((RIGHT - ix - 8) / 6) as usize) {
                self.text(ix, ry, &l, ACCENT_DARK);
                ry += 10;
            }
            let items = [
                (Kind::CharacterUpdate(key.clone(), true), "Güncelle".to_string()),
                (Kind::CharacterUpdate(key.clone(), false), "Şimdi değil".to_string()),
            ];
            let alt = self.chips(ix, ry + 3, RIGHT - 8, &items);
            y = self.card_end(c, alt);
        }
        if self.cats.is_empty() {
            self.text(PAD, y + 4, "Hiç karakter yok.", INK_SOFT);
            y += 18;
        }
        for ci in 0..self.cats.len() {
            let cat = self.cats[ci].clone();
            let cs = self.settings.cat(&cat.key);
            let ix = PAD + 8;
            let c = self.card_start(y, CardKind::Thumb(ci));
            self.cat_card_header(ci, y);
            let ew = 13 + text_width("Masaüstünde göster");
            self.add(ix, y + 21, ew, 11, Kind::Enabled(ci), "Masaüstünde göster");
            let mut ry = y + 37;
            let ex = Self::chip_w("Dışa aktar");
            self.add(ix, ry, ex, CHIP_H, Kind::Export(ci), "Dışa aktar");
            let rl = if self.confirm == Some(Kind::Remove(ci)) { "Emin misin?" } else { "Kaldır" };
            self.add(ix + ex + 4, ry, Self::chip_w(rl), CHIP_H, Kind::Remove(ci), rl);
            ry += CHIP_H + 5;
            let items: Vec<_> = SIZE_STEPS.iter().map(|s| (Kind::Size(ci, *s), size_label(*s))).collect();
            ry = self.labeled_chips(ix, ry, "Boyut", &items);
            if cat.can_fly {
                let items: Vec<_> = FlightArea::ALL.iter().map(|a| (Kind::Area(ci, *a), a.label().to_string())).collect();
                ry = self.labeled_chips(ix, ry, "Alan", &items);
            }
            let _ = cs;
            y = self.card_end(c, ry - 4);
        }
        // Karakter ekle ve kaldırılanlar.
        let bw = Self::chip_w("Karakter ekle");
        self.add(PAD, y, bw, CHIP_H, Kind::AddCharacter, "Karakter ekle");
        y += CHIP_H + 6;
        self.text(PAD, y, ADD_HINT, INK_SOFT);
        y += 12;
        for part in self.add_status.clone().lines() {
            for l in wrap(part, ((RIGHT - PAD) / 6) as usize) {
                self.text(PAD, y, &l, ACCENT_DARK);
                y += 10;
            }
        }
        y += 6;
        self.text(PAD, y, "Kaldırılanlar", INK_SOFT);
        y += 14;
        if self.removed.is_empty() {
            self.text(PAD + 8, y, "Kaldırılan karakter yok.", INK_SOFT);
            y += 14;
        }
        for name in self.removed.clone() {
            let c = self.card_start(y, CardKind::Plain);
            self.text(PAD + 8, y + 5, &name, INK);
            let w = Self::chip_w("Geri al");
            self.add(RIGHT - 8 - w, y + 2, w, CHIP_H, Kind::Restore(name.clone()), "Geri al");
            y = self.card_end(c, y + CHIP_H + 1) - 2;
        }
        y + 4
    }

    fn layout_behaviour(&mut self) -> i32 {
        let mut y = 0;
        let ix = PAD + 8;
        // Genel oyun sıklıkları.
        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Oyunlar", ACCENT_DARK);
        let mut ry = y + 22;
        ry = self.labeled_chips(ix, ry, "Fare", &Self::freq_items(Kind::Mouse));
        ry = self.labeled_chips(ix, ry, "Top", &Self::freq_items(Kind::Ball));
        if self.settings.ball_play != Frequency::Off {
            ry = self.labeled_chips(ix, ry, "Oyuncak", &[(Kind::Toy(Toy::Yarn), "Yumak".to_string()), (Kind::Toy(Toy::Disc), "Frizbi".to_string())]);
        }
        // Yalnız ateş geçişi çizimi olan bir karakter varsa.
        if self.cats.iter().any(|c| c.strafe) {
            ry = self.labeled_chips(ix, ry, "Ateş geçişi", &Self::freq_items(Kind::Strafe));
        }
        y = self.card_end(c, ry - 4);

        for ci in 0..self.cats.len() {
            let cat = self.cats[ci].clone();
            let c = self.card_start(y, CardKind::Icon(ci));
            self.cat_card_header(ci, y);
            let mut ry = y + 24;
            let mut items: Vec<_> = Profile::PRESETS.iter().map(|p| (Kind::Profile(ci, *p), p.label().to_string())).collect();
            // Sürgü oynatılınca mizaç "Özel" olur; seçim görünür kalsın.
            if self.cat_settings(ci).profile == Profile::Ozel {
                items.push((Kind::Profile(ci, Profile::Ozel), Profile::Ozel.label().to_string()));
            }
            ry = self.labeled_chips(ix, ry, "Mizaç", &items);
            let open = self.details_chip(ix, ry, format!("kedi:{}", cat.key));
            ry += CHIP_H + 4;
            if open {
                for k in 0..Temperament::TRAIT_COUNT {
                    self.text(ix, ry + 3, Temperament::TRAIT_LABELS[k], INK);
                    self.add(ix + 72, ry, 170, 12, Kind::Slider(ci, k), "");
                    ry += 13;
                }
                ry += 4;
                let acts: Vec<(&str, &'static str)> =
                    ACTION_LIST.iter().chain(ACTION_EXTRA.iter()).copied().filter(|(_, a)| cat.can(a)).collect();
                for (k, (label, a)) in acts.iter().enumerate() {
                    let (col, row) = ((k % 3) as i32, (k / 3) as i32);
                    let w = 13 + text_width(label);
                    self.add(ix + col * 100, ry + row * 13, w, 11, Kind::Action(ci, a), label);
                }
                ry += ((acts.len() as i32 + 2) / 3) * 13;
            }
            y = self.card_end(c, ry - 4);
        }
        y
    }

    fn layout_look(&mut self) -> i32 {
        let ix = PAD + 8;
        let mut y = 0;
        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Görünürlük ve zemin", ACCENT_DARK);
        let mut ry = y + 24;
        let items: Vec<_> = (2..=10).map(|i| (Kind::Opacity(i * 10), format!("{}%", i * 10))).collect();
        ry = self.labeled_chips(ix, ry, "Görünürlük", &items);
        self.text(ix, ry + 4, "Zemin", INK_SOFT);
        let bx = ix + LABEL_W;
        self.add(bx, ry, 17, CHIP_H, Kind::GroundStep(-5), "-");
        let val = if self.settings.ground_offset == 0 { "0".to_string() } else { format!("{:+}", self.settings.ground_offset) };
        self.text(bx + 17 + 8 + (24 - text_width(&val)).max(0) / 2, ry + 4, &val, INK);
        self.add(bx + 17 + 8 + 28, ry, 17, CHIP_H, Kind::GroundStep(5), "+");
        ry += CHIP_H + 6;
        self.text(ix, ry + 1, "Eksi değer çizgiyi yukarı kaydırır.", INK_SOFT);
        ry += 12;
        y = self.card_end(c, ry);
        y
    }

    /// Masaüstünde görünen karakterlerin sıraları.
    fn shown_cats(&self) -> Vec<usize> {
        (0..self.cats.len()).filter(|i| self.settings.cat(&self.cats[*i].key).enabled).collect()
    }

    /// Dene sekmesinde seçili olanlar.
    fn tested(&self) -> Vec<usize> {
        let all = self.shown_cats();
        match self.test_who {
            Some(i) if all.contains(&i) => vec![i],
            _ => all,
        }
    }

    /// Seçilenlerin hepsinin şu an yapabildiği eylemler: klibi olan, gerektirdiği obje açık olan.
    pub fn test_actions(&self) -> Vec<(&'static str, &'static str)> {
        use crate::objeler::{def, Role};
        let has = |r: Role| self.settings.objects.iter().any(|o| o.enabled && def(&o.id).is_some_and(|d| d.role == r));
        let who = self.tested();
        let possible = |a: &str| match a {
            "eat" => has(Role::Food),
            "drink" => has(Role::Water),
            "scratch" => has(Role::Scratch),
            "bed" => has(Role::Bed),
            "box" => has(Role::Box),
            "sun" => has(Role::Sun),
            "butterfly" => has(Role::Butterfly),
            // Somebody who breathes fire has to be there to answer.
            "tease" => self.cats.iter().any(|c| c.strafe && self.settings.cat(&c.key).enabled),
            "fly" => who.iter().all(|i| self.settings.cat(&self.cats[*i].key).area != FlightArea::Ground),
            "weather" => self.settings.ambient,
            // The passenger has to be on the desktop, and the carrier allowed to leave the floor.
            "ride" => who.iter().all(|i| {
                self.settings.cat(&self.cats[*i].key).area != FlightArea::Ground && self.cats.iter().any(|c| self.cats[*i].riders.contains(&c.key) && self.settings.cat(&c.key).enabled)
            }),
            _ => true,
        };
        let Some(first) = who.first() else { return Vec::new() };
        self.cats[*first]
            .tests
            .iter()
            .copied()
            .filter(|t| possible(t.1) && who.iter().all(|i| self.cats[*i].tests.contains(t)))
            .collect()
    }

    fn layout_tests(&mut self) -> i32 {
        let ix = PAD + 8;
        let shown = self.shown_cats();
        if shown.is_empty() {
            self.text(PAD, 4, "Hiç karakter yok.", INK_SOFT);
            return 18;
        }
        let c = self.card_start(0, CardKind::Plain);
        self.text(ix, 8, "Kim denensin?", ACCENT_DARK);
        let mut who = vec![(Kind::TestWho(None), "Hepsi".to_string())];
        for i in &shown {
            who.push((Kind::TestWho(Some(*i)), self.cats[*i].name.clone()));
        }
        let alt = self.chips(ix, 22, RIGHT - 8, &who);
        let y = self.card_end(c, alt);

        // Also for pets that are switched off: the click says so.
        let mut offers: Vec<_> = self.cats.iter().flat_map(|c| c.together.iter().cloned()).collect();
        offers.sort_by(|a, b| a.root.cmp(&b.root));
        offers.dedup_by(|a, b| a.root == b.root);
        let mut y = y;
        if !offers.is_empty() {
            let c = self.card_start(y, CardKind::Plain);
            self.text(ix, y + 8, "Birlikte", ACCENT_DARK);
            let items: Vec<_> = offers.into_iter().map(|o| (Kind::Together(o.root), o.label)).collect();
            let mut alt = self.chips(ix, y + 22, RIGHT - 8, &items);
            let status = self.together_status.clone();
            if !status.is_empty() {
                self.text(ix, alt + 2, &status, INK_SOFT);
                alt += 14;
            }
            y = self.card_end(c, alt);
        }

        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Bir hareket seç", ACCENT_DARK);
        let items: Vec<_> = self.test_actions().into_iter().map(|(l, a)| (Kind::TestRun(a), l.to_string())).collect();
        let alt = self.chips(ix, y + 22, RIGHT - 8, &items);
        let y = self.card_end(c, alt);

        let c = self.card_start(y, CardKind::Plain);
        let l = if self.cycling { "Durdur" } else { "Sırayla dene" };
        self.add(ix, y + 8, Self::chip_w(l), CHIP_H, Kind::TestCycle, l);
        let l = "Test günlüğünü dosyaya yaz";
        self.add(ix, y + 14 + CHIP_H, 13 + text_width(l), 11, Kind::TestMode, l);
        self.card_end(c, y + 28 + CHIP_H)
    }

    fn layout_general(&mut self) -> i32 {
        let ix = PAD + 8;
        let c = self.card_start(0, CardKind::Plain);
        self.text(ix, 8, "Sistem", ACCENT_DARK);
        let w = 13 + text_width("Windows ile başlat");
        self.add(ix, 24, w, 11, Kind::Autostart, "Windows ile başlat");
        let y = self.card_end(c, 36);

        let c = self.card_start(y, CardKind::Plain);
        let items: Vec<_> = Language::ALL.iter().map(|l| (Kind::Language(*l), l.label().to_string())).collect();
        let alt = self.labeled_chips(ix, y + 7, "Dil", &items);
        let y = self.card_end(c, alt - 4);

        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Güncelleme", ACCENT_DARK);
        let l = "Güncellemeleri denetle (açılışta bir kez)";
        self.add(ix, y + 24, 13 + text_width(l), 11, Kind::UpdateCheck, l);
        let mut ry = y + 42;
        self.add(ix, ry, Self::chip_w("Şimdi denetle"), CHIP_H, Kind::UpdateNow, "Şimdi denetle");
        ry += CHIP_H + 6;
        let st = if self.update_status.is_empty() { "Henüz denetlenmedi.".to_string() } else { truncate(&self.update_status, 50) };
        self.text(ix, ry, &st, INK_SOFT);
        ry += 8;
        let y = self.card_end(c, ry);

        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Hareketler", ACCENT_DARK);
        let mut ry = y + 24;
        for (x, l) in Extra::ALL {
            self.add(ix, ry, 13 + text_width(l), 11, Kind::Extra(x), l);
            ry += 15;
            if x == Extra::Festive && self.settings.festive {
                self.add(ix + 13, ry, Self::chip_w("Şimdi kutla"), CHIP_H, Kind::Celebrate, "Şimdi kutla");
                ry += CHIP_H + 5;
            }
        }
        self.card_end(c, ry)
    }

    /// Soldaki etiketle `-` değer `+` ayarlayıcısı (kart içi `STEP_X` sütunundan başlar).
    fn stepper(&mut self, ix: i32, y: i32, label: &str, minus: Kind, plus: Kind, value: &str) {
        self.text(ix, y + 4, label, INK_SOFT);
        let bx = ix + STEP_X;
        self.add(bx, y, 17, CHIP_H, minus, "-");
        self.text(bx + 17 + 8 + (24 - text_width(value)).max(0) / 2, y + 4, value, INK);
        self.add(bx + 17 + 8 + 28, y, 17, CHIP_H, plus, "+");
    }

    fn layout_objects(&mut self) -> i32 {
        let ix = PAD + 8;
        let c = self.card_start(0, CardKind::Plain);
        self.text(ix, 8, "Objeleri tepsiden Objeleri düzenle ile", INK_SOFT);
        self.text(ix, 18, "sürükleyip taşıyabilirsin.", INK_SOFT);
        let l = "Objeleri düzenle";
        self.add(ix, 32, Self::chip_w(l), CHIP_H, Kind::EditObjects, l);
        let ry = 32 + CHIP_H + 6;
        let v = format!("{}%", self.settings.ball_size_pct);
        self.stepper(ix, ry, "Top boyutu", Kind::BallStep(-1), Kind::BallStep(1), &v);
        let mut y = self.card_end(c, ry + CHIP_H);

        for d in objeler::placeable() {
            let o = self.obj_settings(&d.id);
            let c = self.card_start(y, CardKind::Plain);
            self.add(ix, y + 8, 13 + text_width(&d.label), 11, Kind::ObjEnabled(d.id.clone()), &d.label);
            let rl = "Konumu sıfırla";
            let rw = Self::chip_w(rl);
            self.add(RIGHT - 8 - rw, y + 6, rw, CHIP_H, Kind::ObjReset(d.id.clone()), rl);
            let mut ry = y + 26;
            if d.role == objeler::Role::Butterfly {
                let n = self.settings.butterflies.to_string();
                self.stepper(ix, ry, "Sayı", Kind::ButterflyStep(-1), Kind::ButterflyStep(1), &n);
                ry += CHIP_H + 3;
            }
            self.stepper(ix, ry, "Boyut", Kind::ObjSizeStep(d.id.clone(), -1), Kind::ObjSizeStep(d.id.clone(), 1), &format!("{}%", o.size_pct));
            ry += CHIP_H + 3;
            if self.details_chip(ix, ry, format!("obje:{}", d.id)) {
                ry += CHIP_H + 3;
                self.stepper(ix, ry, "Görünürlük", Kind::ObjOpacityStep(d.id.clone(), -1), Kind::ObjOpacityStep(d.id.clone(), 1), &format!("{}%", o.opacity));
            }
            y = self.card_end(c, ry + CHIP_H);
        }
        y
    }

    /// Objenin geçerli ayarı; kayıt yoksa türün varsayılanı.
    fn obj_settings(&self, id: &str) -> ObjectSettings {
        self.settings
            .objects
            .iter()
            .find(|o| o.id == id)
            .cloned()
            .or_else(|| objeler::def(id).map(ObjectSettings::for_def))
            .unwrap_or_default()
    }

    fn layout_modes(&mut self) -> i32 {
        let ix = PAD + 8;
        let mut y = 0;
        let mode_names: Vec<String> = self.settings.modes.iter().map(|m| m.name.clone()).collect();

        // (b) Seçilen modu düzenle.
        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Modu düzenle", ACCENT_DARK);
        let items: Vec<_> = mode_names.iter().map(|n| (Kind::ModeEdit(n.clone()), n.clone())).collect();
        let mut ry = self.chips(ix, y + 22, RIGHT - 8, &items) + 6;
        let m = self.settings.mode_named(&self.edit_mode);
        let (x1, x2) = (ix + 52, ix + 104);
        self.add(ix, ry, 13 + text_width("Gizli"), 11, Kind::ModeFlag(0), "Gizli");
        self.add(x1 + 8, ry, 13 + text_width("Uyku"), 11, Kind::ModeFlag(1), "Uyku");
        self.add(x2 + 8, ry, 13 + text_width("Kaçış"), 11, Kind::ModeFlag(2), "Kaçış");
        ry += 17;
        let ol = "Objeler görünsün";
        self.add(ix, ry, 13 + text_width(ol), 11, Kind::ModeObjects, ol);
        ry += 17;
        if self.details_chip(ix, ry, "mod".to_string()) {
        ry += CHIP_H + 5;
        let mut items = vec![(Kind::ModeOpacity(None), "Genel".to_string())];
        items.extend((2..=10).map(|i| (Kind::ModeOpacity(Some(i * 10)), format!("{}%", i * 10))));
        ry = self.labeled_chips(ix, ry, "Görünürlük", &items);
        let items: Vec<_> = SIZE_PCT.iter().map(|p| (Kind::ModeSize(*p), format!("{p}%"))).collect();
        ry = self.labeled_chips(ix, ry, "Boyut", &items);
        for (label, is_mouse) in [("Fare", true), ("Top", false)] {
            let mut items = Vec::new();
            items.push((if is_mouse { Kind::ModeMouse(None) } else { Kind::ModeBall(None) }, "Genel".to_string()));
            for (l, f) in FREQ_LIST {
                items.push((if is_mouse { Kind::ModeMouse(Some(f)) } else { Kind::ModeBall(Some(f)) }, l.to_string()));
            }
            ry = self.labeled_chips(ix, ry, label, &items);
        }
        } else {
            ry += CHIP_H + 5;
        }
        let _ = m;
        let nw = Self::chip_w("Yeni mod");
        let mut bx = ix;
        if self.edit_mode != NORMAL {
            let dl = if self.confirm == Some(Kind::ModeDelete) { "Emin misin?" } else { "Sil" };
            let dw = Self::chip_w(dl);
            self.add(bx, ry, dw, CHIP_H, Kind::ModeDelete, dl);
            bx += dw + 4;
        }
        self.add(bx, ry, nw, CHIP_H, Kind::ModeNew, "Yeni mod");
        ry += CHIP_H;
        y = self.card_end(c, ry);

        // (c) Kurallar.
        let c = self.card_start(y, CardKind::Plain);
        self.text(ix, y + 8, "Kurallar", ACCENT_DARK);
        self.text(ix, y + 20, "Otomatikte kurallar karar verir.", INK_SOFT);
        let mut ry = y + 34;
        if self.settings.rules.is_empty() {
            self.text(ix, ry + 2, "Kural yok.", INK_SOFT);
            ry += 14;
        }
        for i in 0..self.settings.rules.len() {
            let r = self.settings.rules[i].clone();
            self.add(ix, ry + 2, 9, 11, Kind::RuleSwitch(i), "");
            let dw = Self::chip_w("Sil");
            self.add(RIGHT - 8 - dw, ry, dw, CHIP_H, Kind::RuleDelete(i), "Sil");
            let mw = Self::chip_w(&r.mode);
            let mx = RIGHT - 8 - dw - 4 - mw;
            self.add(mx, ry, mw, CHIP_H, Kind::RuleMode(i), &r.mode);
            let avail = (mx - 4 - (ix + 14)) / 6;
            let full = rule_summary(&r);
            let s = if full.chars().count() as i32 <= avail {
                full
            } else {
                // Sığmıyorsa mod adı zaten yandaki düğmede: metinden çıkar.
                truncate(full.rsplit_once(" -> ").map(|x| x.0).unwrap_or(&full), avail.max(4) as usize)
            };
            self.add(ix + 14, ry + 1, text_width(&s), 12, Kind::RuleSelect(i), &s);
            ry += CHIP_H + 3;
            if self.sel_rule == Some(i) {
                if let When::Time { from, to, days } = r.when {
                    ry = self.time_editor(ix, ry, i, from, to, days);
                }
            }
        }
        ry += 3;
        let (a, b) = ("Saat kuralı ekle", "Uygulama kuralı ekle");
        self.add(ix, ry, Self::chip_w(a), CHIP_H, Kind::AddTimeRule, a);
        self.add(ix + Self::chip_w(a) + 4, ry, Self::chip_w(b), CHIP_H, Kind::AddAppRule, b);
        ry += CHIP_H + 4;
        if self.app_list_open {
            self.text(ix, ry + 2, "Çalışan programlar:", INK_SOFT);
            ry += 14;
            if self.apps.is_empty() {
                self.text(ix, ry + 2, "Çalışan program bulunamadı.", INK_SOFT);
                ry += 14;
            } else {
                let items: Vec<_> = self.apps.iter().map(|a| (Kind::AppPick(a.clone()), truncate(a, 20))).collect();
                ry = self.chips(ix, ry, RIGHT - 8, &items) + 4;
            }
        }
        self.card_end(c, ry - 2)
    }

    /// Saat kuralı düzenleyici: başlangıç, bitiş (saat ve dakika +/-) ve gün düğmeleri.
    fn time_editor(&mut self, ix: i32, mut y: i32, i: usize, from: u16, to: u16, days: u8) -> i32 {
        for (row, label, v) in [(0u8, "Başlangıç", from), (2u8, "Bitiş", to)] {
            self.text(ix + 14, y + 4, label, INK_SOFT);
            let mut x = ix + 14 + 62;
            for (f, val, sep) in [(row, format!("{:02}", v / 60 % 24), true), (row + 1, format!("{:02}", v % 60), false)] {
                self.add(x, y, 15, CHIP_H, Kind::RuleTime(i, f, -1), "-");
                self.text(x + 15 + 5, y + 4, &val, INK);
                self.add(x + 15 + 5 + 12 + 4, y, 15, CHIP_H, Kind::RuleTime(i, f, 1), "+");
                x += 15 + 5 + 12 + 4 + 15 + 4;
                if sep {
                    self.text(x, y + 4, ":", INK);
                    x += 10;
                }
            }
            y += CHIP_H + 3;
        }
        let items: Vec<_> = (0..7u8).map(|d| (Kind::RuleDay(i, d), DAY_LABELS[d as usize].to_string())).collect();
        let _ = days;
        self.chips(ix + 14, y, RIGHT - 8, &items) + 5
    }

    // ---- Durum sorguları ----

    fn is_on(&self, k: &Kind) -> bool {
        match k {
            Kind::Tab(t) => self.tab == *t,
            Kind::QuickMode(m) => self.settings.mode == *m,
            Kind::ModeEdit(n) => self.edit_mode == *n,
            Kind::ModeFlag(f) => {
                let m = self.settings.mode_named(&self.edit_mode);
                match f {
                    0 => m.hidden,
                    1 => m.sleep,
                    _ => m.flee,
                }
            }
            Kind::ModeObjects => self.settings.mode_named(&self.edit_mode).objects != Some(false),
            Kind::ModeOpacity(o) => self.settings.mode_named(&self.edit_mode).opacity == *o,
            Kind::ModeSize(p) => self.settings.mode_named(&self.edit_mode).size_pct == *p,
            Kind::ModeMouse(f) => self.settings.mode_named(&self.edit_mode).mouse_play == *f,
            Kind::ModeBall(f) => self.settings.mode_named(&self.edit_mode).ball_play == *f,
            Kind::RuleSwitch(i) => self.settings.rules.get(*i).is_some_and(|r| r.enabled),
            Kind::RuleSelect(i) => self.sel_rule == Some(*i),
            Kind::RuleDay(i, d) => match self.settings.rules.get(*i).map(|r| &r.when) {
                Some(When::Time { days, .. }) => days & (1 << d) != 0,
                _ => false,
            },
            Kind::Size(c, t) => self.cat_size(*c) == *t,
            Kind::Area(c, a) => self.cat_settings(*c).area == *a,
            Kind::Enabled(c) => self.cat_settings(*c).enabled,
            Kind::Profile(c, p) => self.cat_settings(*c).profile == *p,
            Kind::Action(c, a) => self.cat_settings(*c).actions.is_enabled(a),
            Kind::Mouse(f) => self.settings.mouse_play == *f,
            Kind::Ball(f) => self.settings.ball_play == *f,
            Kind::Toy(t) => self.settings.toy == *t,
            Kind::Strafe(f) => self.settings.strafe == *f,
            Kind::Opacity(o) => self.settings.opacity == *o,
            Kind::Autostart => self.autostart,
            Kind::ObjEnabled(id) => self.obj_settings(id).enabled,
            Kind::UpdateCheck => self.settings.update_check,
            Kind::TestWho(w) => self.test_who == *w,
            Kind::TestMode => self.test_mode,
            Kind::TestCycle => self.cycling,
            Kind::Language(l) => self.settings.language == *l,
            Kind::Extra(x) => x.get(&self.settings),
            Kind::Details(k) => self.details_open(k),
            Kind::AddAppRule => self.app_list_open,
            _ => false,
        }
    }

    fn cat_settings(&self, ci: usize) -> crate::settings::CatSettings {
        self.cats.get(ci).map(|c| self.settings.cat(&c.key)).unwrap_or_default()
    }

    fn cat_size(&self, ci: usize) -> u8 {
        snap_size(self.cat_settings(ci).size.map(|s| s as u32).unwrap_or(self.settings.scale * 10))
    }

    /// Parçanın ekrandaki sol üst köşesi.
    fn screen_xy(&self, w: &Widget) -> (i32, i32) {
        if w.fixed {
            (w.x, w.y)
        } else {
            (w.x, w.y + self.vy0 - self.scroll)
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        self.widgets.iter().position(|w| {
            let (sx, sy) = self.screen_xy(w);
            if !w.fixed && !(y >= self.vy0 && y < H - 4) {
                return false;
            }
            x >= sx && x < sx + w.w && y >= sy && y < sy + w.h
        })
    }

    fn slider_geometry(w: &Widget) -> (i32, i32) {
        (w.x + 3, w.w - 6)
    }

    fn slider_value_at(w: &Widget, x: i32) -> u8 {
        let (tx, tw) = Self::slider_geometry(w);
        let span = (tw - 5).max(1);
        let v = ((x - tx - 2) * 100 + span / 2) / span;
        v.clamp(0, 100) as u8
    }

    fn set_slider(&mut self, kind: &Kind, x: i32, out: &mut Vec<PanelEvent>) {
        let Kind::Slider(c, k) = *kind else {
            return;
        };
        let Some(w) = self.widgets.iter().find(|w| w.kind == *kind).cloned() else {
            return;
        };
        let v = Self::slider_value_at(&w, x);
        let cs = self.cat_settings(c);
        let cur = cs.effective_temperament().get(k);
        if cur != v || cs.profile != Profile::Ozel {
            let ev = PanelEvent::Trait(c, k, v);
            self.apply(&ev);
            out.push(ev);
            self.dirty = true;
        }
    }

    // ---- Olayların panel kopyasına uygulanması ----

    fn apply(&mut self, ev: &PanelEvent) {
        let key = |me: &Panel, c: usize| me.cats.get(c).map(|x| x.key.clone());
        match ev {
            PanelEvent::Profile(c, p) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).set_profile(*p);
                }
            }
            PanelEvent::Action(c, a, on) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).actions.set(a, *on);
                }
            }
            PanelEvent::Autostart(on) => self.autostart = *on,
            PanelEvent::MousePlay(f) => self.settings.mouse_play = *f,
            PanelEvent::BallPlay(f) => self.settings.ball_play = *f,
            PanelEvent::Toy(t) => self.settings.toy = *t,
            PanelEvent::Strafe(f) => self.settings.strafe = *f,
            PanelEvent::Trait(c, i, v) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).set_trait(*i, *v);
                }
            }
            PanelEvent::Enabled(c, on) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).enabled = *on;
                }
            }
            PanelEvent::Size(c, t) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).size = Some(*t);
                }
            }
            PanelEvent::Area(c, a) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).area = *a;
                }
            }
            PanelEvent::Opacity(o) => self.settings.opacity = *o,
            PanelEvent::GroundOffset(v) => self.settings.ground_offset = *v,
            PanelEvent::ModeSelect(m) => {
                self.settings.mode = m.clone();
                if let Some(n) = m {
                    self.active_mode = n.clone();
                    self.edit_mode = n.clone();
                }
            }
            PanelEvent::ModeSet(m) => {
                if let Some(x) = self.settings.modes.iter_mut().find(|x| x.name == m.name) {
                    *x = m.clone();
                }
            }
            PanelEvent::ModeAdd(n) => {
                if !self.settings.modes.iter().any(|m| &m.name == n) {
                    self.settings.modes.push(Mode::named(n));
                }
                self.edit_mode = n.clone();
            }
            PanelEvent::ModeRemove(n) => {
                self.settings.modes.retain(|m| &m.name != n);
                if self.settings.mode.as_ref() == Some(n) {
                    self.settings.mode = None;
                }
                for r in self.settings.rules.iter_mut() {
                    if &r.mode == n {
                        r.mode = NORMAL.to_string();
                    }
                }
                self.edit_mode = NORMAL.to_string();
            }
            PanelEvent::RuleSet(i, r) => {
                if let Some(x) = self.settings.rules.get_mut(*i) {
                    *x = r.clone();
                }
            }
            PanelEvent::RuleAdd(r) => {
                self.settings.rules.push(r.clone());
                self.sel_rule = Some(self.settings.rules.len() - 1);
            }
            PanelEvent::RuleRemove(i) => {
                if *i < self.settings.rules.len() {
                    self.settings.rules.remove(*i);
                }
                self.sel_rule = None;
            }
            PanelEvent::Remove(c) => {
                if *c < self.cats.len() {
                    let gone = self.cats.remove(*c);
                    if *c < self.icons.len() {
                        self.icons.remove(*c);
                    }
                    if *c < self.thumbs.len() {
                        self.thumbs.remove(*c);
                    }
                    if !self.removed.contains(&gone.name) {
                        self.removed.push(gone.name);
                    }
                }
            }
            PanelEvent::Restore(n) => self.removed.retain(|x| x != n),
            PanelEvent::CharacterUpdate(k, _) => self.char_updates.retain(|x| x.0 != *k),
            PanelEvent::ObjectEnabled(id, on) => {
                if let Some(o) = self.settings.object_mut(id) {
                    o.enabled = *on;
                }
            }
            PanelEvent::ObjectSize(id, p) => {
                if let Some(o) = self.settings.object_mut(id) {
                    o.size_pct = (*p).clamp(30, 300);
                }
            }
            PanelEvent::ObjectOpacity(id, p) => {
                if let Some(o) = self.settings.object_mut(id) {
                    o.opacity = (*p).clamp(20, 100);
                }
            }
            PanelEvent::ObjectReset(id) => {
                if let (Some(d), Some(o)) = (objeler::def(id), self.settings.object_mut(id)) {
                    let def = ObjectSettings::for_def(d);
                    o.x = def.x;
                    o.lift = def.lift;
                }
            }
            PanelEvent::Butterflies(n) => self.settings.butterflies = *n,
            PanelEvent::BallSize(p) => self.settings.ball_size_pct = (*p).clamp(50, 300),
            PanelEvent::UpdateCheck(on) => self.settings.update_check = *on,
            PanelEvent::Extra(x, on) => x.set(&mut self.settings, *on),
            PanelEvent::Language(l) => self.settings.language = *l,
            PanelEvent::Export(_) | PanelEvent::AddCharacter | PanelEvent::EditObjects | PanelEvent::UpdateNow | PanelEvent::Celebrate | PanelEvent::Test(_) | PanelEvent::Together(_) | PanelEvent::TestCycle(_) | PanelEvent::TestMode(_) => {}
        }
    }

    /// Yeni kural için varsayılan mod: tercih edilen varsa o, yoksa Normal olmayan ilk mod.
    fn default_rule_mode(&self, prefer: &str) -> String {
        let ms = &self.settings.modes;
        if ms.iter().any(|m| m.name == prefer) {
            return prefer.to_string();
        }
        ms.iter().find(|m| m.name != NORMAL).map(|m| m.name.clone()).unwrap_or_else(|| NORMAL.to_string())
    }

    // ---- Fare ----

    fn scrollbar_rect(&self) -> Option<(i32, i32, i32, i32)> {
        let max = self.max_scroll();
        if max <= 0 {
            return None;
        }
        let (t0, t1) = (self.vy0, H - 4);
        let track = t1 - t0;
        let th = (track * track / self.content_h).clamp(14, track);
        let ty = t0 + (track - th) * self.scroll / max;
        Some((W - SB_W, ty, 5, th))
    }

    fn scroll_to_y(&mut self, y: i32) {
        let max = self.max_scroll();
        if max <= 0 {
            return;
        }
        let (t0, t1) = (self.vy0, H - 4);
        let track = t1 - t0;
        let th = (track * track / self.content_h).clamp(14, track);
        let span = (track - th).max(1);
        let pos = (y - t0 - th / 2).clamp(0, span);
        let s = (pos * max + span / 2) / span;
        if s != self.scroll {
            self.scroll = s;
            self.dirty = true;
        }
    }

    fn in_scrollbar(&self, x: i32, y: i32) -> bool {
        self.max_scroll() > 0 && x >= W - SB_W - 2 && x < W && y >= self.vy0 && y < H - 4
    }

    pub fn mouse_move(&mut self, x: i32, y: i32) -> Vec<PanelEvent> {
        let mut out = Vec::new();
        if self.scroll_drag {
            self.scroll_to_y(y);
            return out;
        }
        if let Some(d) = self.drag.clone() {
            self.set_slider(&d, x, &mut out);
            return out;
        }
        let h = self.hit(x, y).map(|i| self.widgets[i].kind.clone());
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
        if self.in_scrollbar(x, y) {
            self.scroll_drag = true;
            self.scroll_to_y(y);
            self.dirty = true;
            return out;
        }
        let Some(i) = self.hit(x, y) else {
            return out;
        };
        let kind = self.widgets[i].kind.clone();
        self.hover = Some(kind.clone());
        if matches!(kind, Kind::Slider(..)) {
            self.drag = Some(kind.clone());
            self.set_slider(&kind, x, &mut out);
        } else {
            self.pressed = Some(kind);
        }
        self.dirty = true;
        out
    }

    pub fn mouse_up(&mut self, x: i32, y: i32) -> Vec<PanelEvent> {
        let mut out = Vec::new();
        // Sürgü bırakılınca yerleşim yenilenir ("Özel" etiketi belirsin).
        if self.drag.take().is_some() {
            self.relayout();
        }
        self.scroll_drag = false;
        let pressed = self.pressed.take();
        self.dirty = true;
        let Some(kind) = pressed else {
            return out;
        };
        let under = self.hit(x, y).map(|i| self.widgets[i].kind.clone());
        if under.as_ref() != Some(&kind) {
            return out;
        }
        // Başka bir yere tıklamak onay beklemeyi iptal eder.
        if self.confirm.as_ref().is_some_and(|c| *c != kind) {
            self.confirm = None;
        }
        self.activate(kind, &mut out);
        for ev in &out {
            self.apply(ev);
        }
        self.relayout();
        out
    }

    fn activate(&mut self, kind: Kind, out: &mut Vec<PanelEvent>) {
        let cs = |me: &Panel, c: usize| me.cat_settings(c);
        match kind {
            Kind::TestWho(w) => self.test_who = w,
            Kind::TestRun(a) => {
                if self.cycling {
                    self.cycling = false;
                    out.push(PanelEvent::TestCycle(Vec::new()));
                }
                out.push(PanelEvent::Test(self.tested().into_iter().map(|i| (i, a)).collect()));
            }
            Kind::Together(root) => {
                if self.cycling {
                    self.cycling = false;
                    out.push(PanelEvent::TestCycle(Vec::new()));
                }
                out.push(PanelEvent::Together(root));
            }
            Kind::TestCycle => {
                self.cycling = !self.cycling;
                let who = self.tested();
                let steps = if self.cycling {
                    self.test_actions().iter().map(|(_, a)| who.iter().map(|i| (*i, *a)).collect()).collect()
                } else {
                    Vec::new()
                };
                out.push(PanelEvent::TestCycle(steps));
            }
            Kind::TestMode => {
                self.test_mode = !self.test_mode;
                out.push(PanelEvent::TestMode(self.test_mode));
            }
            Kind::Tab(t) => {
                if self.tab != t {
                    self.tab = t;
                    self.scroll = 0;
                    self.hover = None;
                }
            }
            Kind::QuickMode(m) => out.push(PanelEvent::ModeSelect(m)),
            Kind::ModeEdit(n) => {
                self.edit_mode = n;
                self.confirm = None;
            }
            Kind::ModeFlag(f) => {
                let mut m = self.settings.mode_named(&self.edit_mode);
                match f {
                    0 => m.hidden = !m.hidden,
                    1 => m.sleep = !m.sleep,
                    _ => m.flee = !m.flee,
                }
                out.push(PanelEvent::ModeSet(m));
            }
            Kind::ModeOpacity(o) => {
                let mut m = self.settings.mode_named(&self.edit_mode);
                m.opacity = o;
                out.push(PanelEvent::ModeSet(m));
            }
            Kind::ModeSize(p) => {
                let mut m = self.settings.mode_named(&self.edit_mode);
                m.size_pct = p;
                out.push(PanelEvent::ModeSet(m));
            }
            Kind::ModeMouse(f) => {
                let mut m = self.settings.mode_named(&self.edit_mode);
                m.mouse_play = f;
                out.push(PanelEvent::ModeSet(m));
            }
            Kind::ModeBall(f) => {
                let mut m = self.settings.mode_named(&self.edit_mode);
                m.ball_play = f;
                out.push(PanelEvent::ModeSet(m));
            }
            Kind::ModeObjects => {
                let mut m = self.settings.mode_named(&self.edit_mode);
                m.objects = Some(m.objects == Some(false));
                out.push(PanelEvent::ModeSet(m));
            }
            Kind::ModeDelete => {
                if self.edit_mode == NORMAL {
                    return;
                }
                if self.confirm == Some(Kind::ModeDelete) {
                    self.confirm = None;
                    out.push(PanelEvent::ModeRemove(self.edit_mode.clone()));
                } else {
                    self.confirm = Some(Kind::ModeDelete);
                }
            }
            Kind::ModeNew => {
                let mut n = self.settings.modes.len().max(1);
                while self.settings.modes.iter().any(|m| m.name == format!("Mod {n}")) {
                    n += 1;
                }
                out.push(PanelEvent::ModeAdd(format!("Mod {n}")));
            }
            Kind::RuleSwitch(i) => {
                if let Some(mut r) = self.settings.rules.get(i).cloned() {
                    r.enabled = !r.enabled;
                    out.push(PanelEvent::RuleSet(i, r));
                }
            }
            Kind::RuleSelect(i) => {
                self.sel_rule = if self.sel_rule == Some(i) { None } else { Some(i) };
            }
            Kind::RuleMode(i) => {
                if let Some(mut r) = self.settings.rules.get(i).cloned() {
                    let ms = &self.settings.modes;
                    if !ms.is_empty() {
                        let cur = ms.iter().position(|m| m.name == r.mode);
                        let next = cur.map(|c| (c + 1) % ms.len()).unwrap_or(0);
                        r.mode = ms[next].name.clone();
                        out.push(PanelEvent::RuleSet(i, r));
                    }
                }
            }
            Kind::RuleDelete(i) => out.push(PanelEvent::RuleRemove(i)),
            Kind::RuleTime(i, f, d) => {
                if let Some(mut r) = self.settings.rules.get(i).cloned() {
                    if let When::Time { from, to, .. } = &mut r.when {
                        let t = if f < 2 { from } else { to };
                        let (mut h, mut m) = ((*t / 60 % 24) as i32, (*t % 60) as i32);
                        if f % 2 == 0 {
                            h = (h + d as i32).rem_euclid(24);
                        } else {
                            m = (m + d as i32 * 15).rem_euclid(60);
                        }
                        *t = (h * 60 + m) as u16;
                        out.push(PanelEvent::RuleSet(i, r));
                    }
                }
            }
            Kind::RuleDay(i, d) => {
                if let Some(mut r) = self.settings.rules.get(i).cloned() {
                    if let When::Time { days, .. } = &mut r.when {
                        let nd = *days ^ (1 << d);
                        if nd & ALL_DAYS != 0 {
                            *days = nd & ALL_DAYS;
                            out.push(PanelEvent::RuleSet(i, r));
                        }
                    }
                }
            }
            Kind::AddTimeRule => {
                let mode = self.default_rule_mode(crate::modlar::SLEEP);
                out.push(PanelEvent::RuleAdd(Rule {
                    when: When::Time { from: 23 * 60, to: 7 * 60, days: ALL_DAYS },
                    mode,
                    enabled: true,
                }));
            }
            Kind::AddAppRule => self.app_list_open = !self.app_list_open,
            Kind::AppPick(exe) => {
                let mode = self.default_rule_mode(crate::modlar::QUIET);
                self.app_list_open = false;
                out.push(PanelEvent::RuleAdd(Rule { when: When::App { exe }, mode, enabled: true }));
            }
            Kind::Size(c, t) => out.push(PanelEvent::Size(c, t)),
            Kind::Area(c, a) => out.push(PanelEvent::Area(c, a)),
            Kind::Enabled(c) => {
                let on = !cs(self, c).enabled;
                out.push(PanelEvent::Enabled(c, on));
            }
            Kind::Export(c) => out.push(PanelEvent::Export(c)),
            Kind::Remove(c) => {
                if self.confirm == Some(Kind::Remove(c)) {
                    self.confirm = None;
                    if c < self.cats.len() {
                        out.push(PanelEvent::Remove(c));
                    }
                } else {
                    self.confirm = Some(Kind::Remove(c));
                }
            }
            Kind::AddCharacter => out.push(PanelEvent::AddCharacter),
            Kind::Restore(n) => out.push(PanelEvent::Restore(n)),
            Kind::CharacterUpdate(k, evet) => out.push(PanelEvent::CharacterUpdate(k, evet)),
            Kind::Profile(c, p) => out.push(PanelEvent::Profile(c, p)),
            Kind::Slider(..) => {}
            Kind::Action(c, a) => {
                let on = !cs(self, c).actions.is_enabled(a);
                out.push(PanelEvent::Action(c, a, on));
            }
            Kind::Mouse(f) => out.push(PanelEvent::MousePlay(f)),
            Kind::Ball(f) => out.push(PanelEvent::BallPlay(f)),
            Kind::Toy(t) => out.push(PanelEvent::Toy(t)),
            Kind::Strafe(f) => out.push(PanelEvent::Strafe(f)),
            Kind::Opacity(o) => out.push(PanelEvent::Opacity(o)),
            Kind::GroundStep(d) => {
                let v = (self.settings.ground_offset + d).clamp(-60, 60);
                if v != self.settings.ground_offset {
                    out.push(PanelEvent::GroundOffset(v));
                }
            }
            Kind::Autostart => out.push(PanelEvent::Autostart(!self.autostart)),
            Kind::ObjEnabled(id) => {
                let on = !self.obj_settings(&id).enabled;
                out.push(PanelEvent::ObjectEnabled(id, on));
            }
            Kind::ObjSizeStep(id, dir) => {
                let cur = self.obj_settings(&id).size_pct;
                let next = if dir > 0 {
                    OBJ_SIZE_STEPS.iter().copied().find(|s| *s > cur)
                } else {
                    OBJ_SIZE_STEPS.iter().copied().rev().find(|s| *s < cur)
                };
                if let Some(n) = next {
                    out.push(PanelEvent::ObjectSize(id, n));
                }
            }
            Kind::ObjOpacityStep(id, dir) => {
                let cur = self.obj_settings(&id).opacity;
                let n = (cur as i32 + dir as i32 * 10).clamp(20, 100) as u8;
                if n != cur {
                    out.push(PanelEvent::ObjectOpacity(id, n));
                }
            }
            Kind::ObjReset(id) => out.push(PanelEvent::ObjectReset(id)),
            Kind::ButterflyStep(dir) => {
                let n = (self.settings.butterflies as i8 + dir).clamp(1, objeler::MAX_BUTTERFLIES as i8) as u8;
                out.push(PanelEvent::Butterflies(n));
            }
            Kind::BallStep(dir) => {
                let cur = self.settings.ball_size_pct;
                let next = if dir > 0 {
                    OBJ_SIZE_STEPS.iter().copied().find(|s| *s > cur)
                } else {
                    OBJ_SIZE_STEPS.iter().copied().rev().find(|s| *s < cur)
                };
                if let Some(n) = next {
                    out.push(PanelEvent::BallSize(n));
                }
            }
            Kind::EditObjects => out.push(PanelEvent::EditObjects),
            Kind::UpdateCheck => out.push(PanelEvent::UpdateCheck(!self.settings.update_check)),
            Kind::UpdateNow => out.push(PanelEvent::UpdateNow),
            Kind::Celebrate => out.push(PanelEvent::Celebrate),
            Kind::Language(l) => out.push(PanelEvent::Language(l)),
            Kind::Extra(x) => out.push(PanelEvent::Extra(x, !x.get(&self.settings))),
            Kind::Details(k) => {
                if self.details_open(&k) {
                    self.open_details.retain(|x| x != &k);
                } else {
                    self.open_details.push(k);
                }
            }
        }
    }

    // ---- Çizim ----

    fn put(&mut self, clip: (i32, i32), x: i32, y: i32, c: Rgb) {
        if x < 0 || y < clip.0 || x >= W || y >= clip.1 {
            return;
        }
        let o = ((y * W + x) * 4) as usize;
        self.buf[o] = c.2;
        self.buf[o + 1] = c.1;
        self.buf[o + 2] = c.0;
        self.buf[o + 3] = 255;
    }

    fn fill(&mut self, clip: (i32, i32), x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y.max(clip.0)..(y + h).min(clip.1) {
            for xx in x.max(0)..(x + w).min(W) {
                self.put(clip, xx, yy, c);
            }
        }
    }

    /// Köşeleri kesik, 1 piksel çerçeveli kutu.
    fn pixel_box(&mut self, clip: (i32, i32), x: i32, y: i32, w: i32, h: i32, border: Rgb, fill: Rgb) {
        self.fill(clip, x + 1, y, w - 2, h, border);
        self.fill(clip, x, y + 1, w, h - 2, border);
        self.fill(clip, x + 1, y + 1, w - 2, h - 2, fill);
    }

    fn text_at(&mut self, clip: (i32, i32), x: i32, y: i32, s: &str, c: Rgb) {
        let mut px: Vec<(i32, i32)> = Vec::new();
        draw_text(s, x, y - 2, |a, b| px.push((a, b)));
        for (a, b) in px {
            self.put(clip, a, b, c);
        }
    }

    fn cat_icon(&mut self, clip: (i32, i32), x: i32, y: i32, ci: usize) {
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
        let style = self.icons.get(ci).cloned().unwrap_or_default();
        let (body, mark) = (style.body, style.mark);
        let marks: &[(i32, i32)] = &style.marks;
        for (r, row) in ROWS.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                let col = match ch {
                    'O' => Some(OUTLINE),
                    'b' => Some(body),
                    'e' => Some(OUTLINE),
                    'n' => Some((226, 140, 150)),
                    _ => None,
                };
                if let Some(col) = col {
                    let col = if ch == 'b' && marks.contains(&(c as i32, r as i32)) { mark } else { col };
                    self.put(clip, x + c as i32, y + r as i32, col);
                }
            }
        }
    }

    /// Kartın sağ üst köşesine hayvanın küçük resmi: kutunun altına ortalı. Kapalıysa soluk.
    fn draw_thumb(&mut self, clip: (i32, i32), ci: usize, bx: i32, by: i32) {
        let Some(t) = self.thumbs.get(ci).and_then(|t| t.clone()) else {
            return;
        };
        let off = !self.cat_settings(ci).enabled;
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
                    let mix = |a: u8, b: u8| ((a as u32 * 45 + b as u32 * 55) / 100) as u8;
                    c = (mix(c.0, CARD.0), mix(c.1, CARD.1), mix(c.2, CARD.2));
                }
                self.put(clip, ox + x, oy + y, c);
            }
        }
    }

    fn draw_chip(&mut self, clip: (i32, i32), w: &Widget, on: bool, hover: bool, pressed: bool) {
        let fill = if on {
            ACCENT
        } else if hover {
            HOVER
        } else {
            CHIP
        };
        let border = if on { ACCENT_DARK } else { EDGE };
        self.pixel_box(clip, w.x, w.y, w.w, w.h, border, fill);
        if !on && !pressed {
            self.fill(clip, w.x + 1, w.y + w.h - 2, w.w - 2, 1, CHIP_SHADE);
        }
        let tw = text_width(&w.label);
        let tx = w.x + (w.w - tw) / 2;
        let ty = w.y + (w.h - 7) / 2 + pressed as i32;
        let col = if on { ON_ACCENT } else { INK };
        self.text_at(clip, tx, ty, &w.label, col);
    }

    fn draw_check(&mut self, clip: (i32, i32), w: &Widget, on: bool, hover: bool) {
        let fill = if hover { HOVER } else { CHIP };
        self.pixel_box(clip, w.x, w.y, 9, 9, INK_SOFT, fill);
        if on {
            for &(dx, dy) in &[(2, 4), (3, 5), (4, 6), (5, 5), (6, 4), (7, 3), (2, 3), (3, 4), (4, 5), (5, 4), (6, 3)] {
                self.put(clip, w.x + dx, w.y + dy, ACCENT_DARK);
            }
        }
        self.text_at(clip, w.x + 13, w.y + 1, &w.label, INK);
    }

    fn draw_slider(&mut self, clip: (i32, i32), w: &Widget, value: u8, hover: bool, dragging: bool) {
        let (tx, tw) = Self::slider_geometry(w);
        let ty = w.y + 4;
        self.pixel_box(clip, tx, ty, tw, 5, EDGE, TRACK);
        let span = tw - 5;
        let hx = tx + (span * value as i32 + 50) / 100;
        if hx > tx + 1 {
            self.fill(clip, tx + 1, ty + 1, hx - tx, 3, ACCENT);
        }
        let hc = if dragging {
            ACCENT_LIGHT
        } else if hover {
            HOVER
        } else {
            CREAM
        };
        self.pixel_box(clip, hx, w.y, 5, 12, INK, hc);
        for dy in [4, 6, 8] {
            self.put(clip, hx + 2, w.y + dy, INK_SOFT);
        }
        let s = format!("{value}");
        let vx = w.x + w.w + 4 + (3 - s.len() as i32) * 6;
        self.text_at(clip, vx, w.y + 3, &s, INK_SOFT);
    }

    fn draw_tab(&mut self, clip: (i32, i32), w: &Widget, on: bool, hover: bool) {
        let fill = if on {
            ACCENT
        } else if hover {
            HOVER
        } else {
            CHIP
        };
        let border = if on { ACCENT_DARK } else { EDGE };
        self.pixel_box(clip, w.x, w.y, w.w, w.h, border, fill);
        let tx = w.x + (w.w - text_width(&w.label)) / 2;
        self.text_at(clip, tx, w.y + 4, &w.label, if on { ON_ACCENT } else { INK });
    }

    fn draw_widget(&mut self, clip: (i32, i32), w: &Widget) {
        let hover = self.hover.as_ref() == Some(&w.kind);
        let pressed = hover && self.pressed.as_ref() == Some(&w.kind);
        let on = self.is_on(&w.kind);
        match &w.kind {
            Kind::Tab(_) => self.draw_tab(clip, w, on, hover),
            Kind::Action(..)
            | Kind::Autostart
            | Kind::Enabled(_)
            | Kind::ModeFlag(_)
            | Kind::ModeObjects
            | Kind::ObjEnabled(_)
            | Kind::UpdateCheck
            | Kind::TestMode
            | Kind::Extra(_)
            | Kind::RuleSwitch(_) => {
                self.draw_check(clip, w, on, hover)
            }
            Kind::Slider(c, k) => {
                let v = self.cat_settings(*c).effective_temperament().get(*k);
                self.draw_slider(clip, w, v, hover, self.drag.as_ref() == Some(&w.kind));
            }
            Kind::RuleSelect(_) => {
                let col = if on || hover { ACCENT_DARK } else { INK };
                self.text_at(clip, w.x, w.y + 3, &w.label, col);
                if on || hover {
                    self.fill(clip, w.x, w.y + w.h - 1, w.w, 1, col);
                }
            }
            _ => self.draw_chip(clip, w, on, hover, pressed),
        }
    }

    /// Tüm paneli çizer ve BGRA piksellerini (`size` boyutunda) döndürür.
    pub fn render(&mut self) -> &[u8] {
        let full = (0, H);
        self.fill(full, 0, 0, W, H, BG);
        let content = (self.vy0, H - 4);
        let off = self.vy0 - self.scroll;
        for c in self.cards.clone() {
            let y = c.y + off;
            self.pixel_box(content, c.x, y, c.w, c.h, EDGE, CARD);
            match c.kind {
                CardKind::Thumb(ci) => {
                    self.cat_icon(content, c.x + 8, y + 8, ci);
                    self.draw_thumb(content, ci, c.x + c.w - 8 - Self::THUMB_W as i32, y + 5);
                }
                CardKind::Icon(ci) => self.cat_icon(content, c.x + 8, y + 8, ci),
                CardKind::Plain => {}
            }
        }
        for t in self.texts.clone() {
            if !t.fixed {
                self.text_at(content, t.x, t.y + off, &t.s, t.color);
            }
        }
        for w in self.widgets.clone() {
            if !w.fixed {
                let mut w = w;
                w.y += off;
                self.draw_widget(content, &w);
            }
        }
        // Üst bölüm içeriğin üstüne biner.
        self.fill(full, 0, 0, W, self.vy0 - 1, BG);
        self.fill(full, 0, self.vy0 - 3, W, 1, CHIP_SHADE);
        for t in self.texts.clone() {
            if t.fixed {
                self.text_at(full, t.x, t.y, &t.s, t.color);
            }
        }
        for w in self.widgets.clone() {
            if w.fixed {
                self.draw_widget(full, &w);
            }
        }
        if let Some((x, y, w, h)) = self.scrollbar_rect() {
            self.pixel_box(content, x, self.vy0, w, H - 4 - self.vy0, INK_SOFT, TRACK);
            let c = if self.scroll_drag { ACCENT_LIGHT } else { ACCENT };
            self.pixel_box(content, x, y, w, h, ACCENT_DARK, c);
        }
        &self.buf
    }
}

/// "Karakter ekle" düğmesinin altındaki yönerge.
pub const ADD_HINT: &str = "Klasöre .karakter dosyasını at, kendiliğinden kurulur.";

/// Kelime kelime satırlara böler; sığmayan tek kelime parçalanır.
fn wrap(s: &str, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let mut w: Vec<char> = word.chars().collect();
        if !line.is_empty() && line.chars().count() + 1 + w.len() > max {
            out.push(std::mem::take(&mut line));
        }
        while w.len() > max {
            out.push(w.drain(..max).collect());
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.extend(w);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

fn size_label(tenths: u8) -> String {
    if tenths % 10 == 0 {
        format!("{}x", tenths / 10)
    } else {
        format!("{}.{}x", tenths / 10, tenths % 10)
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(2)).collect();
        t.push_str("..");
        t
    }
}

fn day_text(days: u8) -> String {
    let d = days & ALL_DAYS;
    match d {
        ALL_DAYS => t("her gün").to_string(),
        0b0001_1111 => t("hafta içi").to_string(),
        0b0110_0000 => t("hafta sonu").to_string(),
        _ => (0..7).filter(|i| d & (1 << i) != 0).map(|i| t(DAY_LABELS[i])).collect::<Vec<_>>().join(","),
    }
}

/// Kural satırında görünen kısa metin, ör. "23:00-07:00 her gün -> Uyku".
pub fn rule_summary(r: &Rule) -> String {
    match &r.when {
        When::Time { from, to, days } => format!(
            "{:02}:{:02}-{:02}:{:02} {} -> {}",
            from / 60 % 24,
            from % 60,
            to / 60 % 24,
            to % 60,
            day_text(*days),
            t(&r.mode)
        ),
        When::App { exe } => format!("{exe} -> {}", t(&r.mode)),
    }
}
