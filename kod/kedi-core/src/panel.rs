//! The settings window: what is on it, what a press does. Independent of the platform; `panel/view.rs` lays it out and draws it.
//! The shell shows the picture that `render` makes, hands the mouse over in units (`size`) and applies the events that come back.
//!
//! The panel never changes the real `Settings`: it changes its own copy at once, so that it answers without delay, and says what
//! was wished for. The shell applies that and calls `sync`.
use crate::dil::{t, tf, Language};
use crate::modlar::{Mode, Rule, When, ALL_DAYS, NORMAL};
use crate::objeler::{self, ObjectSettings};
use crate::pack::Pack;
use crate::settings::{FlightArea, Frequency, Profile, Settings, Toy, SIZE_STEPS};
use crate::temperament::Temperament;

pub(crate) mod view;
use view::{Look, Style, H, W};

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
pub const TRIGGER_LIST: [(&str, &str); 29] = [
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
    ("Direği tutuştur", "scorch"),
    ("Kanat çırp", "flap"),
    ("Ye", "eat"),
    ("İç", "drink"),
    ("Tırmala", "scratch"),
    ("Yatakta uyu", "bed"),
    ("Kutuya gir", "box"),
    ("Güneşlen", "sun"),
    ("Havuza gir", "pool"),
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
        "fire" | "scorch" => has("breath"),
        "warmbed" => can_sleep() && SIDES.iter().all(|s| ["warmbed", "beddown", "turn", "stand"].iter().all(|c| pack.has(&format!("{c}_{s}")))),
        "strafe" => can_do(pack, "fly") && SIDES.iter().any(|s| crate::gecis::var(pack, s)),
        "box" => pack.has("sit_breath"),
        "pool" => SIDES.iter().any(|s| pack.role("swim", s).is_some()) || has_role(pack, "pawdip"),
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

fn has_role(pack: &Pack, role: &str) -> bool {
    pack.clips.values().any(|c| c.scene.as_ref().is_some_and(|s| s.role.as_deref() == Some(role)))
}

/// Some pets sniff the ground where others lick a paw (`koklama` in `kedi.json`).
pub fn relabel_sniff(tests: &mut [(&'static str, &'static str)]) {
    for test in tests.iter_mut().filter(|t| t.1 == "lick") {
        test.0 = "Yeri kokla";
    }
}

/// A bird preens, beats its wings and stretches its neck where a cat licks a paw, wags its tail and moves an ear.
pub const BIRD_WORDS: [(&str, &str); 3] = [("Tüy düzelt", "lick"), ("Kanat çırp", "tail"), ("Boyun uzat", "ear")];

/// Bir karakterin tepsiden başlatılabilecek eylemleri.
pub fn triggers_for(pack: &Pack) -> Vec<(&'static str, &'static str)> {
    let word = |t: (&'static str, &'static str)| BIRD_WORDS.into_iter().find(|w| pack.card.kind == "bird" && w.1 == t.1).unwrap_or(t);
    TRIGGER_LIST.iter().copied().filter(|(_, a)| can_do(pack, a)).map(word).collect()
}

const FREQ_LIST: [(&str, Frequency); 4] = [
    ("Kapalı", Frequency::Off),
    ("Seyrek", Frequency::Rare),
    ("Normal", Frequency::Normal),
    ("Sık", Frequency::Often),
];

const DAY_LABELS: [&str; 7] = ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"];
const SIZE_PCT: [u8; 5] = [100, 90, 80, 67, 50];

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
                triggers_for(pack).into_iter().filter(|t| !(buyuk && (t.1 == "bed" || t.1 == "box" && !pack.has("boxpeek")))).collect()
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
    /// The general size, percent.
    GeneralSize(u16),
    /// Everything follows the general size again.
    FollowSize,
    /// (pet, a size of its own in percent; `None`: the general size)
    Size(usize, Option<u16>),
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
    /// (object, a size of its own in percent; `None`: the general size)
    ObjectSize(String, Option<u16>),
    /// (obje kimliği, görünürlük yüzdesi 20 ile 100; 100 tam görünür)
    ObjectOpacity(String, u8),
    /// Objeyi varsayılan konuma döndür (obje kimliği). Panel kendi kopyasında x ve lift'i sıfırlar;
    /// kabuk dünyayı ayrıca senkronlar.
    ObjectReset(String),
    /// The same for the toy.
    BallSize(Option<u16>),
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
    pub const ALL: [Extra; 14] = [
        Extra::Festive,
        Extra::Shadow,
        Extra::Shock,
        Extra::Clock,
        Extra::Gestures,
        Extra::Greet,
        Extra::Pairs,
        Extra::Care,
        Extra::Scenes,
        Extra::Effects,
        Extra::Ambient,
        Extra::Moods,
        Extra::Screens,
        Extra::Windows,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Extra::Festive => "Yılbaşı modu",
            Extra::Shadow => "Zemin gölgesi",
            Extra::Shock => "Şarja takınca elektrik çarpsın",
            Extra::Clock => "Saate ve pile uysunlar",
            Extra::Gestures => "İki ve üç tıkla oynasınlar",
            Extra::Greet => "Dönünce karşılasınlar",
            Extra::Pairs => "Birlikte oynasınlar",
            Extra::Care => "Kendi bakımları",
            Extra::Scenes => "Çizili sahneler",
            Extra::Effects => "Toz ve duman efektleri",
            Extra::Ambient => "Hava ve gece",
            Extra::Moods => "Duygu işaretleri",
            Extra::Screens => "Yan ekranlarda da dolaşsınlar",
            Extra::Windows => "Pencerelerin üstünde dursunlar",
        }
    }

    /// One line that says what it does.
    pub fn about(self) -> &'static str {
        match self {
            Extra::Festive => "Şapkalar, kar ve gece yarısı kutlaması",
            Extra::Shadow => "Ayaklarının altında yumuşak gölge",
            Extra::Shock => "Kablo takılınca kısa bir şaka",
            Extra::Clock => "Gece daha çok uyur, pil azalınca sakinleşirler",
            Extra::Gestures => "Çift tıkla oynar, üç tıkla koşuştururlar",
            Extra::Greet => "Bilgisayar başına dönünce selam verirler",
            Extra::Pairs => "Selamlaşma, bakım, oyun ve kovalamaca",
            Extra::Care => "Yalanma, kuyruk sallama, kulak oynatma",
            Extra::Scenes => "Yoğurma, ekmek duruşu, uçuş gibi özel çizimler",
            Extra::Effects => "Koşarken toz, konarken duman",
            Extra::Ambient => "Arada yağmur, kar, yaprak ve ateş böcekleri",
            Extra::Moods => "Başlarının üstünde kalp, soru, uyku ve rüya",
            Extra::Screens => "Birden çok ekranın varsa hepsini kullanırlar",
            Extra::Windows => "Bir pencerenin üstüne bırakınca orada kalırlar",
        }
    }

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

/// The pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Karakterler,
    Sahneler,
    Ortam,
    Modlar,
    Genel,
}

impl Tab {
    pub const ALL: [Tab; 5] = [Tab::Karakterler, Tab::Sahneler, Tab::Ortam, Tab::Modlar, Tab::Genel];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Karakterler => "Karakterler",
            Tab::Sahneler => "Sahneler",
            Tab::Ortam => "Ortam",
            Tab::Modlar => "Modlar",
            Tab::Genel => "Genel",
        }
    }

    /// The line under the title.
    fn about(self) -> &'static str {
        match self {
            Tab::Karakterler => "Kim görünsün, ne boyda olsun, nasıl davransın",
            Tab::Sahneler => "Birlikte oynadıkları ve ne sıklıkta oynadıkları",
            Tab::Ortam => "Görüntü, hava ve objeler",
            Tab::Modlar => "Çalışırken, uyurken ya da bir program açıkken nasıl olsunlar",
            Tab::Genel => "Dil, açılış ve güncelleme",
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
    GeneralSize(u16),
    FollowSize,
    Size(usize, Option<u16>),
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
    ObjSize(String, Option<u16>),
    ButterflyStep(i8),
    ObjOpacityStep(String, i8),
    ObjReset(String),
    BallSize(Option<u16>),
    EditObjects,
    UpdateCheck,
    UpdateNow,
    Language(Language),
    Extra(Extra),
    Celebrate,
    /// Whose settings are shown.
    CatPick(usize),
    /// This pet annoys the one that breathes fire.
    Tease(usize),
    /// Weather over this pet.
    Weather(usize),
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
    look: Look,
    kind: Kind,
    label: String,
    /// A second, smaller line.
    sub: String,
    /// Belongs to the part that does not scroll.
    fixed: bool,
}

#[derive(Clone, Debug)]
struct Card {
    y: i32,
    h: i32,
}

#[derive(Clone, Debug)]
struct Text {
    x: i32,
    /// Middle of the line.
    mid: i32,
    s: String,
    style: Style,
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
    thumbs: Vec<Option<crate::pet::Thumb>>,
    tab: Tab,
    scroll: i32,
    content_h: i32,
    widgets: Vec<Widget>,
    texts: Vec<Text>,
    cards: Vec<Card>,
    /// Thin lines between the rows of a card.
    lines: Vec<i32>,
    first_row: bool,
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
    /// The pet whose settings are shown.
    sel: usize,
    cycling: bool,
    /// How the scene that was asked for is getting on.
    together_status: String,
    test_mode: bool,
    /// Açık "Ayrıntı" bölümleri.
    open_details: Vec<String>,
    dirty: bool,
    canvas: crate::typo::Canvas,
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
            thumbs: Vec::new(),
            tab: Tab::Karakterler,
            scroll: 0,
            content_h: 0,
            widgets: Vec::new(),
            texts: Vec::new(),
            cards: Vec::new(),
            lines: Vec::new(),
            first_row: true,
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
            sel: 0,
            cycling: false,
            together_status: String::new(),
            test_mode: false,
            open_details: Vec::new(),
            dirty: true,
            canvas: Default::default(),
        };
        Mode::ensure_defaults(&mut p.settings.modes);
        p.settings.ensure_objects();
        if let Some(m) = &p.settings.mode {
            p.active_mode = m.clone();
        }
        p.relayout();
        p
    }

    /// Her hayvanın kartının sağ üstündeki küçük önizleme (oturuş karesi). Sırası `cats` ile aynı.
    pub fn set_thumbs(&mut self, thumbs: &[Option<crate::pet::Thumb>]) {
        self.thumbs = thumbs.to_vec();
        self.dirty = true;
    }

    /// Önizleme kutusunun boyutu (panel pikseli).
    pub const THUMB_W: u32 = 104;
    pub const THUMB_H: u32 = 62;

    /// The size of the window in units; `render` draws it at any scale.
    pub fn size(&self) -> (i32, i32) {
        (W, H)
    }

    /// Karakter listesini baştan kurar (kaldırma, ekleme sonrası). Eski küçük resimler
    /// anahtara göre yeni sıraya taşınır; bayat kart ya da sıra kalmaz.
    pub fn set_cats(&mut self, cats: &[CatInfo]) {
        let old = std::mem::take(&mut self.cats);
        let thumbs: Vec<_> = cats
            .iter()
            .map(|c| old.iter().position(|o| o.key == c.key).and_then(|i| self.thumbs.get(i).cloned().flatten()))
            .collect();
        self.thumbs = thumbs;
        // The same pet stays open, if it is still there.
        let open = old.get(self.sel).map(|c| c.key.clone());
        self.sel = cats.iter().position(|c| Some(&c.key) == open.as_ref()).unwrap_or(0);
        self.cats = cats.to_vec();
        self.confirm = None;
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

    /// The pet whose page is open.
    pub fn tested_key(&self) -> Option<String> {
        self.cats.get(self.sel).map(|c| c.key.clone())
    }

    pub fn key_of(&self, i: usize) -> Option<String> {
        self.cats.get(i).map(|c| c.key.clone())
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
                if !w.fixed && !(cy >= view::TOP && cy < H - 4) {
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

    fn max_scroll(&self) -> i32 {
        (self.content_h - (H - view::TOP)).max(0)
    }

    fn details_open(&self, key: &str) -> bool {
        self.open_details.iter().any(|k| k == key)
    }

    /// Masaüstünde görünen karakterlerin sıraları.
    fn shown_cats(&self) -> Vec<usize> {
        (0..self.cats.len()).filter(|i| self.settings.cat(&self.cats[*i].key).enabled).collect()
    }

    /// The pet whose page is open, if it is on the desktop.
    fn tested(&self) -> Vec<usize> {
        self.shown_cats().into_iter().filter(|i| *i == self.sel).collect()
    }

    /// What the open pet can do right now by itself: the drawing is there, and the object it needs.
    /// Things for two are on the page of the scenes, the weather is on the page of the surroundings.
    pub fn test_actions(&self) -> Vec<(&'static str, &'static str)> {
        use crate::objeler::{def, Role};
        let has = |r: Role| self.settings.objects.iter().any(|o| o.enabled && def(&o.id).is_some_and(|d| d.role == r));
        let Some(cat) = self.tested().first().map(|i| &self.cats[*i]) else { return Vec::new() };
        let possible = |a: &str| match a {
            "eat" => has(Role::Food),
            "drink" => has(Role::Water),
            "scratch" | "scorch" => has(Role::Scratch),
            "bed" => has(Role::Bed),
            "box" => has(Role::Box),
            "sun" => has(Role::Sun),
            "pool" => has(Role::Pool),
            "butterfly" => has(Role::Butterfly),
            "fly" | "strafe" => self.settings.cat(&cat.key).area != FlightArea::Ground,
            "tease" | "ride" | "weather" => false,
            _ => true,
        };
        cat.tests.iter().copied().filter(|t| possible(t.1)).collect()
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
            Kind::GeneralSize(p) => self.settings.size_pct == *p,
            Kind::Size(c, p) => self.cat_settings(*c).size_pct == *p,
            Kind::ObjSize(id, p) => self.obj_settings(id).size_pct == *p,
            Kind::BallSize(p) => self.settings.ball_size_pct == *p,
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
            Kind::CatPick(i) => self.sel == *i,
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

    /// Parçanın ekrandaki sol üst köşesi.
    fn screen_xy(&self, w: &Widget) -> (i32, i32) {
        if w.fixed {
            (w.x, w.y)
        } else {
            (w.x, w.y + view::TOP - self.scroll)
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        self.widgets.iter().position(|w| {
            let (sx, sy) = self.screen_xy(w);
            if !w.fixed && y < view::TOP {
                return false;
            }
            x >= sx && x < sx + w.w && y >= sy && y < sy + w.h
        })
    }

    fn slider_geometry(w: &Widget) -> (i32, i32) {
        (w.x + 8, w.w - 16)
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
            PanelEvent::GeneralSize(p) => self.settings.size_pct = *p,
            PanelEvent::FollowSize => self.settings.follow_general_size(),
            PanelEvent::Size(c, p) => {
                if let Some(k) = key(self, *c) {
                    self.settings.cat_mut(&k).size_pct = *p;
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
                    o.size_pct = *p;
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
            PanelEvent::BallSize(p) => self.settings.ball_size_pct = *p,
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
        let (t0, t1) = (view::TOP, H - 10);
        let track = t1 - t0;
        let th = (track * track / self.content_h).clamp(36, track);
        let ty = t0 + (track - th) * self.scroll / max;
        Some((W - 16, ty, 6, th))
    }

    fn scroll_to_y(&mut self, y: i32) {
        let max = self.max_scroll();
        if max <= 0 {
            return;
        }
        let (t0, t1) = (view::TOP, H - 10);
        let track = t1 - t0;
        let th = (track * track / self.content_h).clamp(36, track);
        let span = (track - th).max(1);
        let pos = (y - t0 - th / 2).clamp(0, span);
        let s = (pos * max + span / 2) / span;
        if s != self.scroll {
            self.scroll = s;
            self.dirty = true;
        }
    }

    fn in_scrollbar(&self, x: i32, y: i32) -> bool {
        self.max_scroll() > 0 && x >= W - 24 && x < W && y >= view::TOP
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
            Kind::CatPick(i) => {
                self.sel = i;
                (self.confirm, self.scroll) = (None, 0);
                self.together_status.clear();
            }
            Kind::Tease(i) | Kind::Weather(i) => {
                if self.cycling {
                    self.cycling = false;
                    out.push(PanelEvent::TestCycle(Vec::new()));
                }
                out.push(PanelEvent::Test(vec![(i, if matches!(kind, Kind::Tease(_)) { "tease" } else { "weather" })]));
            }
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
            Kind::GeneralSize(p) => out.push(PanelEvent::GeneralSize(p)),
            Kind::FollowSize => out.push(PanelEvent::FollowSize),
            Kind::Size(c, p) => out.push(PanelEvent::Size(c, p)),
            Kind::ObjSize(id, p) => out.push(PanelEvent::ObjectSize(id, p)),
            Kind::BallSize(p) => out.push(PanelEvent::BallSize(p)),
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
}

/// "Karakter ekle" düğmesinin altındaki yönerge.
pub const ADD_HINT: &str = "Klasöre .karakter dosyasını at, kendiliğinden kurulur.";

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
