use crate::anim::Player;
use crate::ball::BallInfo;
use crate::tasima::{self, Beden, Tutus, YERCEKIMI};
use crate::objeler::{ObjEvent, ObjInfo, Role};
use crate::gecis::{self, Yangin};
use crate::pack::{Clip, Facing, Pack};
use crate::rng::Rng;
use crate::ortam::Environment;
use crate::settings::{Actions, CatSettings, Frequency};
use crate::temperament::Params;
use std::collections::VecDeque;
use std::sync::Arc;

#[path = "behavior/scenes.rs"]
mod scenes;
#[path = "behavior/moods.rs"]
mod moods;
#[path = "behavior/chase.rs"]
mod chase;
#[path = "behavior/ballgame.rs"]
mod ballgame;
use ballgame::STALK_MS;
mod leap;
mod night;
mod pool;
mod prank;
mod react;
mod ride;
mod settle;
mod show;
mod soar;
mod voyage;
mod warm_bed;
mod frisbee;
pub mod floors;
pub mod together;

#[derive(Clone, Debug)]
enum State {
    /// Oturuyor. `blink_in_ms` sonra göz kırpar.
    Sit {
        idle_left_ms: i64,
        blink_in_ms: i64,
        blinking: bool,
    },
    Walk {
        target: f32,
        /// Hedefe varınca adım döngüsünü bitirmek için kalan süre (ms).
        /// Böylece yürüyüş, ayakta duruş karesine (döngü başı) temiz biter.
        tail_left_ms: Option<i64>,
    },
    /// Yan oturuşta kısa bekleme (yan oturma karesi sabit tutulur).
    SideIdle {
        left_ms: i64,
    },
    /// "stretch", "yawn" ya da "roll"
    /// Bir tam döngü oynar, sonra oturur (paketteki loop işareti ne olursa olsun).
    OneShot {
        /// Kalan toplam süre (tutma süresi dahil).
        left_ms: i64,
        /// Doruk karesinde bekleyecek kalan süre.
        hold_left_ms: i64,
        /// Tutmanın uygulanacağı kare (yoksa tutma yok).
        peak: Option<u32>,
    },
    Pet {
        left_ms: i64,
    },
    /// Objenin ön kenarından atlama: kenarı aşar, `to` yüksekliğine düşer (yerçekimiyle).
    Hop {
        v: f32,
        to: f32,
        /// Girilen objenin kimliği; çıkarken yok.
        into: Option<String>,
    },
    /// Something carries it: its place and its clip come from there.
    Aboard,
    /// On the water, in the last picture of the way into it.
    Floating { left_ms: i64 },
    /// A leap from one height to another (`behavior/leap.rs`).
    Leap(leap::Leap),
    /// Kıvrılmış uyku: döngü klibi oynar, süre bitince uyanır.
    Sleeping {
        left_ms: i64,
    },
    /// Ateş geçişi: dalış, alçak uçuşta ateş, yükseliş. Hiç yere konmaz.
    Strafe {
        t: i64,
        pass: i64,
        x0: f32,
        dir: f32,
        high: f32,
        low: f32,
        boy: f32,
        /// Sıradaki alev yamasına kalan süre.
        yama: i64,
    },
    /// Havalanma: klip oynarken yükseklik sıfırdan `to_alt`'a çıkar.
    Rise {
        left_ms: i64,
        total_ms: i64,
        to_alt: f32,
    },
    /// Uçuş: hedefe yatayda ilerler, yüksekliği `goal`'e yaklaşır ve hafifçe dalgalanır.
    Fly {
        target: f32,
        goal: f32,
        base_alt: f32,
        bob_ms: i64,
        land: bool,
    },
    /// Asked another pet to join a drawn scene and waits for it in the first pose.
    Waiting { left_ms: i64 },
    /// Part of the drawing of `host`. `from`: the bridge back out of the pose.
    /// `gone`: the drawing is on the screen, so this pet is not. Before that it waits in its pose.
    Hidden { host: String, from: (String, u32), gone: bool },
    /// Running in panic, and sliding to a stop.
    Dash { target: f32 },
    Slide { left_ms: i64 },
    /// Has annoyed the pet `name` and waits for the answer.
    Daring { name: String, left_ms: i64 },
    /// Carries a guest through the air: up, along for `ms`, then the trick. `high`: height of the flight.
    Ride { t: i64, ms: i64, high: f32 },
    /// Hangs on a parachute.
    Chute { ms: i64 },
    /// Fareyle tutuluyor: yeri ve yatıklığı `tasima` belirler.
    Held,
    /// Elden bırakıldı, havada. `kanat`: süzülebilir (ejderha).
    Dropped { ms: i64, kanat: bool },
    /// Yere değdi: bacaklar enerjiyi yutar. `derin`: yüksekten düştü.
    Landing { left_ms: i64, total_ms: i64, derin: bool },
    /// Yatay hızını adımlayarak harcıyor (işaretli px/sn).
    Skid { v: f32, derin: bool },
    /// İniş: klip oynarken yükseklik `from_alt`'tan sıfıra iner.
    Fall {
        left_ms: i64,
        total_ms: i64,
        from_alt: f32,
    },
}

/// Oturuşun iki hali: önden (bekleme) ve yandan (eylemlere hazır).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    Front,
    Side,
}

/// Bir eylem, sıraya dizilmiş adımlardan oluşur.
#[derive(Clone, Debug)]
enum Step {
    /// Ateş geçişini başlat (yön, alçak uçuş süresi, alçak yükseklik, ateş boyu).
    Strafe {
        dir: f32,
        pass: i64,
        low: f32,
        boy: f32,
    },
    /// Klibi bir kez oynat (ters olabilir). `hold`: doruk karesinde bekle.
    Play {
        clip: String,
        reverse: bool,
        hold: bool,
    },
    /// The whole clip at double speed.
    Quick { clip: String, reverse: bool },
    /// The first `frames` frames of a clip only, forward or back to its start (a bridge into a half pose).
    Part {
        clip: String,
        frames: u32,
        reverse: bool,
    },
    /// A clip from this frame on, drawn from this place.
    From { clip: String, frame: u32, x: f32 },
    /// Quickly back from this frame to the beginning of a movement that was broken off.
    Back { clip: String, frames: u32 },
    /// Drawn scenes (`behavior/scenes.rs`): ask the guest, vanish into the drawing of the host.
    Invite(scenes::Invite),
    Vanish { host: String, from: (String, u32) },
    /// Sits and follows the feather with its head (`follow_*`: low, level, high).
    Follow { ms: i64 },
    /// Looks the other way from here on (between two turn clips).
    Face(Facing),
    /// `leave`: the target lies outside the screen. `Around` then brings it in on the other side.
    Dash { target: f32, leave: bool },
    Around,
    Slide,
    Ride,
    /// Leaps to `x`, `lift` px over the floor, and stays there as long as `perch` says on what.
    Leap { x: f32, lift: f32, perch: Option<String> },
    /// Leaps over the rim of the thing it uses: into it (`into`), or out of it to the floor.
    Over { x: f32, into: bool },
    /// Floats in the pool for so long, and shakes the water off.
    Float { ms: i64 },
    Splash,
    /// The box comes off its head.
    Unbox,
    /// Water flies at what burns.
    Douse,
    /// Up here from now on (the drawing that comes shows the floor or the seat).
    Lift { up: f32 },
    /// Leaps down from where it sits, so far ahead.
    Out { ahead: f32 },
    /// Slapstick (`behavior/prank.rs`): the rocket goes off, the red button is pushed.
    Fire,
    /// Stays outside for a while, then comes in. `home`: where it waits, outside.
    WaitOut { home: f32, ms: i64 },
    /// The toy tube comes up beside it.
    Tube,
    /// Stands and shakes the water off.
    Shake { ms: i64 },
    Button,
    /// Over the end of a window edge.
    LeapOff,
    /// Back to the floor from any height.
    FlyDown,
    Dare(String),
    /// Sits in the object, plays in front of it, stands at `x` to climb out.
    InBox(String),
    OnBox(String),
    OutOfBox(String, f32),
    /// Stands still and waits for the toy in the air.
    Ready { ms: i64 },
    /// Picks up the toy that lies on the floor.
    Fetch,
    /// Yan oturuşta imlece bakarak `ms` bekle.
    Watch {
        ms: i64,
    },
    /// İmleç hâlâ başının üstündeyse pati vur (kovalamanın sonu).
    SwatIfNear,
    /// Sinsi yaklaşma (`stalk_*`), yavaş ve alçak.
    Stalk {
        target: f32,
    },
    /// Atlama (`pounce_*`): sıçrama karelerinde yatayda ilerler.
    Pounce {
        dir: f32,
    },
    /// Top yakındaysa ve önündeyse pati vur (vuruşun doruğunda top itilir).
    BallSwat,
    /// Top hâlâ yakında ve önümüzdeyse tekrar ona git (kalan tur sayısı).
    BallNext {
        left: u32,
    },
    Walk {
        target: f32,
        /// true ise koşma klibi (`run_*`), değilse yürüme klibi.
        run: bool,
    },
    /// Hedefe yürü ve tam orada dur (obje eylemleri): varınca adım döngüsü yerinde biter, kayma olmaz.
    WalkTo {
        target: f32,
        run: bool,
    },
    /// Tüy vuruşu: tüyün o anki yüksekliğine göre yerde pati, havada uzanma; tüy yoksa hiçbiri.
    Strike,
    /// Kabı boşalttığını bildir (tek seferlik olay, süre harcamaz).
    Consume {
        id: String,
    },
    /// Başında durduğu objenin (yatak, kutu) içine gir.
    Enter,
    /// İçinden çık, zemine in.
    Leave,
    /// Uyku döngüsü klibini `ms` boyunca oynat.
    Sleep {
        clip: String,
        ms: i64,
    },
    /// Eşli eylem: yanındaki komşu uygunsa kendi klibini oynat ve partnerin klibini başlat.
    Pair {
        base: &'static str,
    },
    /// Havalanma klibini oynat, yüksekliği `to_alt`'a çıkar.
    Takeoff {
        to_alt: f32,
    },
    /// Uçarak `target`'a git, yüksekliği `alt`'a getir.
    Cruise {
        target: f32,
        alt: f32,
        /// Son ayak: hedefe yaklaşırken yükseklik yavaşça sıfıra iner (iniş kliplerine hazırlık).
        land: bool,
    },
    /// İniş klibini oynat, yüksekliği sıfıra indir.
    Land,
}

// Fare oyunu bölgeleri (oyun pikseli) ve imlecin bölgede kalması gereken süre.
const WATCH_DX: f32 = 200.0;
const WATCH_ABOVE: f32 = 220.0;
const WATCH_BELOW: f32 = 40.0;
const WATCH_DWELL_MS: i64 = 1500;
const SWAT_DX: f32 = 60.0;
const SWAT_MIN: f32 = 30.0;
const SWAT_MAX: f32 = 140.0;
/// Kovalama bölgesi: imleç kediden bu kadar uzakta (yatay) ama hâlâ kedinin düzeyinde.
const CHASE_MIN_DX: f32 = 75.0;
const CHASE_MAX_DX: f32 = 500.0;
const CHASE_DWELL_MS: i64 = 2000;
const CHASE_RUN_DIST: f32 = 220.0;
/// Pusu: sinsi yaklaşma hızı, atlamadan önce kalınacak uzaklık, en uzun sinsi yol ve atlamanın yatay mesafesi.
const STALK_SPEED: f32 = 35.0;
const HUNT_MIN_DX: f32 = 110.0;
const HUNT_STOP_DIST: f32 = 70.0;
const HUNT_MAX_STALK: f32 = 200.0;
const POUNCE_DRIFT_PX: f32 = 50.0;
/// Top oyunu: topun ne kadar yakınında durulur, vuruş menzili, vuruşun yapıldığı kare, en çok tur.
const BALL_STOP_DIST: f32 = 45.0;
const BALL_REACH: f32 = 80.0;
const BALL_KICK_FRAME: u32 = 4;
/// Yere vuran özel klipte vuruş karesi (4. kare: pati yerde ileri uzanır).
const BALLHIT_KICK_FRAME: u32 = 3;
const BALL_ROUNDS: (u32, u32) = (2, 4);
/// Top yerde bu kadar süre durgunsa kedi ilgilenebilir (ms).
const BALL_IDLE_MS: i64 = 3000;
const SWAT_DWELL_MS: i64 = 1000;
/// How far ahead the mouth is in a pack whose drawing does not tell (`Clip::bite`), and how far beside the middle of the
/// bowl it may be before the pet takes a step back.
const EAT_REACH: f32 = 38.0;
const BOWL_TOO_CLOSE: f32 = 2.0;
/// Tırmalama klibinde (`scratch_*`, 96x128 kare, ayak merkezi 48) kare 0..5'te en sağdaki opak piksel
/// merkezden hanim'de 32 ile 33, refik'te 34 ile 36 piksel uzakta (pati ucu). Direk yüzü patinin ucunda
/// olsun diye en küçük ölçümden iki piksel eksik alındı.
const SCRATCH_REACH: f32 = 30.0;
/// Share of the scratching post's base that its column takes (18 of 46 px). A clip with a `contact` stands
/// so that the paws press on the edge of the column, for every size of pet and post.
const POST_COLUMN: f32 = 18.0 / 46.0;
/// A pet closer to the post than this many pixels too much first steps away, then comes back.
const POST_TOO_CLOSE: f32 = 4.0;
/// Yatağa ya da kutuya girerken ayağın ön kenarın üstünden geçtiği pay.
pub(crate) const HOP_PAY: f32 = 3.0;
/// Obje hedefi yürüme aralığının dışına bu kadardan fazla taşıyorsa eylem seçilmez.
const OBJ_RANGE_SLACK: f32 = 40.0;
/// How long an old pose melts away at the edges of a drawn scene, and the clips at full speed that never do.
const MELT_MS: u64 = 140;
const IN_MOTION: [&str; 9] = ["panic", "brake", "look", "ride", "rollout", "laugh", "tumble", "fly", "walk"];
/// Width of the floor that the distances here are made for (`Cat::roam`), and the way that is run on a wider one.
const FULL_HD: f32 = 528.0;
const LONG_WAY: f32 = 400.0;
/// The farthest butterfly that gets a reaction (px to the side).
const BUTTERFLY_DX: f32 = 450.0;
/// Kendiliğinden hızlı turlar arası uyanık süre ve turun uzunluğu.
const TUR_ARASI_MS: (u32, u32) = (240_000, 600_000);
const TUR_SURESI_MS: i64 = 6_000;
/// Yatağa uyku modunda ya da normal uykuda gitme olasılığı.
const BED_CHANCE: f32 = 0.7;
/// Arkadaşın yanında durma mesafesi ve en uzak ziyaret mesafesi (oyun pikseli).
const BUDDY_GAP: f32 = 50.0;
const BUDDY_RANGE: f32 = 420.0;
/// Uyuyan komşunun yanında yatarken mesafe (yatan klipler daha geniş).
const BUDDY_SLEEP_GAP: f32 = 80.0;
/// Eşli eylemlerde iki kedi arasındaki mesafe (oyun pikseli). Ortak çizimler bu aralığa göre kesilir.
pub const PAIR_GAP: f32 = 46.0;
/// Eşli eylemler: (ad, ağırlık çarpanı). Klip adı `<ad>_left` ve `<ad>_right`; ikisi de olmalı.
pub const PAIR_ACTIONS: [(&str, f32); 3] = [("pair_greet", 1.0), ("pair_groom", 0.8), ("pair_play", 0.7)];
const BUDDY_SIT_MS: (u32, u32) = (5000, 11000);
/// Kutuda oturma süresi (ms).
const BOX_SIT_MS: (u32, u32) = (8000, 20000);
/// Kap ve direk eylemlerinde klibin tekrar sayısı.
const EAT_REPS: (u32, u32) = (3, 5);
const SCRATCH_REPS: (u32, u32) = (2, 4);
/// Pets that climb up to the post first have a shorter loop.
const SCRATCH_REPS_CLIMB: (u32, u32) = (4, 7);
/// Kaçış: imleç bu kadar yakında ve hareket halindeyse karakter uzaklaşır (oyun pikseli).
const FLEE_DX: f32 = 150.0;
const FLEE_ABOVE: f32 = 220.0;
const FLEE_DIST: (f32, f32) = (180.0, 320.0);
const FLEE_CD_MS: i64 = 3000;
/// Uçuş: en düşük uçuş yüksekliği (sprite pikseli) ve yatay hız çarpanı.
const MIN_FLIGHT_ALT: f32 = 24.0;
const FLY_SPEED_MUL: f32 = 2.4;
const ALT_RISE_PX_S: f32 = 70.0;
/// Where it may fly higher than this (sprite px) it also climbs faster.
const TALL: f32 = 280.0;
/// İnişte yükseklik, hedefe kalan yolun bu oranını geçemez (sprite pikseli / sprite pikseli).
const DESCENT_SLOPE: f32 = 0.5;
/// Uçarken yatay ivme sınırı (oyun pikseli/sn²): hız birden başlamaz, birden bitmez.
const FLY_ACC: f32 = 520.0;
/// Konunca hızı harcama ivmesi (ayak sürtünmesi, yaklaşık 0,35 g) ve durmuş sayılan hız.
const SKID_DEC: f32 = 600.0;
const SKID_MIN: f32 = 60.0;
/// Kanatlı inişte frenleme ve ayak uzatma yüksekliği (sprite pikseli), süzülme için en az yatay hız (px/sn).
const BRAKE_FROM: f32 = 46.0;
const BRAKE_TOUCH: f32 = 5.0;
const GLIDE_MIN: f32 = 110.0;
/// Çarpma hızına göre konma: altında yalnız basar, üstünde derin çömelir (px/sn).
const LAND_SOFT: f32 = 225.0;
const LAND_HARD: f32 = 660.0;

/// İmlecin kediye göre durumu (oyun pikseli). Platform kabuğu her karede bildirir.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorInfo {
    /// İmlecin yatay konumu, kedilerin `x` ekseniyle aynı.
    pub x: f32,
    /// İmlecin zeminden yüksekliği (zemin altındaysa eksi).
    pub above: f32,
    /// Bu karede imleç belirgin hareket etti mi.
    pub moved: bool,
}

#[derive(Clone, Debug)]
pub struct Cat {
    /// How big its drawing is shown beside the others at the same size (`PetInfo::proportion`).
    pub proportion: f32,
    /// Its `lick` drawing is a sniff of the ground; only changes a label.
    pub sniffs: bool,
    pub name: String,
    /// Tuvalin yatay ortası (oyun pikseli).
    pub x: f32,
    pub facing: Facing,
    pub last_moved_ms: u64,
    /// Kapalı hayvan çizilmez, ilerlemez, fareye ve topa karşılık vermez.
    active: bool,
    pub pack: Arc<Pack>,
    params: Params,
    base_params: Params,
    /// Kullanıcının açtığı eylemler (kapalı eylem kendiliğinden seçilmez).
    actions: Actions,
    test_mode: bool,
    /// Kovalanabilecek en yakın tüy: (x, yükseklik).
    prey: Option<(f32, f32)>,
    /// Test modu: istenen eylem bir sonraki karar anında zorla seçilir.
    forced: Option<&'static str>,
    /// The next choice was asked for and its place was made free: nobody nearby can stop it.
    insist: bool,
    /// Of the fire pass that it flies now (`pass_squeeze`).
    squeeze: f32,
    /// On its way to the place it was called to (test menu).
    summoned: bool,
    /// Called away from what it did (`settle`): on its way to sitting, where it waits for what it was called for.
    called: bool,
    /// Its bridges are quicker until it does something else.
    hurry: bool,
    yangin: Yangin,
    /// No second fire reaction until this runs out.
    burn_cd_ms: i64,
    strafe_play: Frequency,
    rng: Rng,
    state: State,
    pose: Pose,
    queue: VecDeque<Step>,
    neighbors: Vec<f32>,
    /// Komşuların gitmekte olduğu yerler (ikisi aynı yeri aynı anda seçmesin).
    dests: Vec<f32>,
    /// Diğer kedilerin (x, uyuyor mu) bilgisi: ziyaret ve yanında yatma için.
    buddies: Vec<(f32, bool)>,
    /// Kediden büyük karakterin kenar payı (kedide 0) ve komşularınki (`neighbors` sırasıyla).
    pay: f32,
    komsu_pay: Vec<f32>,
    /// Komşuların eşli eylem yetenekleri (`PAIR_ACTIONS` sırasıyla bit maskesi), `buddies` ile aynı sırada.
    buddy_masks: Vec<u8>,
    /// Ortam girdisi (saat, pil) ve şarj takılınca kısa süreli mama iştahı.
    env: Environment,
    treat_ms: i64,
    /// Komşu esnedi: bir süre esneme ağırlığı yüksek (bulaşıcı esneme).
    yawn_echo_ms: i64,
    /// Özellik anahtarları (kabuk ayarlar ekranından): eşli eylemler, bakım hareketleri, saat ve pil etkisi.
    feat_pair: bool,
    feat_care: bool,
    feat_clock: bool,
    /// Drawn scenes: switch, the one asked for, who else is there, the open invitation.
    feat_scenes: bool,
    scene_wish: Option<String>,
    others: Vec<scenes::Other>,
    /// On the way over the edge of the screen.
    leaving: bool,
    tease_cd_ms: i64,
    /// Annoyed: the next fire pass goes this way.
    chase_dir: Option<f32>,
    chute: Option<crate::chute::Chute>,
    /// Canopies cut loose earlier that still float away.
    old_chutes: Vec<crate::chute::Chute>,
    glow: bool,
    /// Has the ball in its mouth or paws: (px ahead, px up) while it walks.
    has_ball: bool,
    disc: frisbee::Game,
    bed: warm_bed::Bed,
    carry: Option<[f32; 2]>,
    /// The butterfly it jumps at.
    catching: Option<(String, f32)>,
    /// How long it may still creep after a butterfly.
    stalk_ms: i64,
    /// The pose that melts away over the first frames of a drawn scene, or over what follows it: clip, frame, since.
    /// and the place (x, lift) it was drawn at.
    melt: Option<(String, u32, u64, (f32, f32))>,
    /// Flies behind the balloon.
    behind: bool,
    /// The place (x, lift) of the picture that is on the screen: a pose that melts away melts there.
    shown: (f32, f32),
    /// Has come down on a parachute a moment ago.
    welcome_ms: i64,
    /// As a guest in the air: x, height and speed it falls from when the drawing ends, and the way it looks.
    aloft: Option<(f32, f32, f32, Facing)>,
    invite: Option<scenes::Invite>,
    /// Up on something that carries it (the back of another pet, a basket): it does not fall down from there.
    perch: Option<String>,
    /// What the others hear or feel of it (`behavior/react.rs`), and it is calling right now.
    /// The parcels it has called for (`behavior/show.rs`), and the box has just come off its head.
    parcels: Option<show::Parcels>,
    unboxed: bool,
    /// The voyage in the balloon that it has begun (`behavior/voyage.rs`).
    voyage: Option<Box<voyage::Voyage>>,
    /// Is on its way to put out a fire, and has answered for the last breath of fire.
    rescue: bool,
    scorched: bool,
    noise: Option<react::Noise>,
    calling: bool,
    /// Dripping, and the picture that was on the screen before.
    wet: (bool, u32),
    /// It fell into the pool: it drips until then, and shakes itself until then (ms).
    drips_until: u64,
    dripped: u64,
    shakes_until: u64,
    /// Coming in from the edge after the start: ms until its turn, 0 = on the way.
    arriving: Option<i64>,
    /// Effects drawn by code: own random numbers, so they never change what the pet does.
    fx: crate::fx::Fx,
    fx_rng: Rng,
    fx_move: bool,
    fx_mood: bool,
    seen: moods::Seen,
    /// Şarj şoku sonrası koşuşturma: kalan süre.
    zoomies_ms: i64,
    /// Bir sonraki kendiliğinden hızlı tura kalan uyanık süre. Üreteci ayrı: öteki seçimlerin sırası değişmez.
    tur_kalan_ms: i64,
    tur_rng: Rng,
    /// Çok sık dokunulunca bir süre okşanmaz.
    annoyed_ms: i64,
    /// Eşli eylemde kendi klibi başladı: partnerin klibini başlatması için `update_all`'a işaret.
    pair_out: Option<&'static str>,
    last_action: &'static str,
    /// Uyku eylemi sürüyor (yatma, uyku, kalkma).
    asleep: bool,
    /// Uyku bitince okşanmaya geç.
    pending_pet: bool,
    /// Stroked without leaving what it does (asleep, on its feet): hearts for so long.
    stroked_ms: i64,
    /// It stopped on its way to be stroked: (what is left, the clip it goes on with).
    halt: Option<(i64, String)>,
    /// When a hand came down on it: the small answer that is seen at once.
    nudged_at: Option<u64>,
    clip: String,
    player: Player,
    now_ms: u64,
    mouse_play: Frequency,
    cursor: Option<CursorInfo>,
    /// İmleç en son hareket ettikten sonra kalan "ilgi" süresi (ms).
    cursor_active_ms: i64,
    /// Bir fare oyunundan sonra yeni oyuna kadar kalan bekleme (ms).
    mouse_cd_ms: i64,
    /// Fare oyununun istediği eylem ve bakış yönü (karar anında tüketilir).
    mouse_req: Option<(&'static str, Facing)>,
    watch_dwell_ms: i64,
    swat_dwell_ms: i64,
    chase_dwell_ms: i64,
    mouse_target: f32,
    /// Gözünü diktiği kelebek ve ona pati savurup savurmadığı.
    bfly: Option<String>,
    bfly_swatted: bool,
    /// Karakterden gelen fare oyunu eğilimleri (0 ile 100).
    play_drive: u8,
    play_energy: u8,
    reactions: u32,
    /// Atlama sırasında yatay hız (px/sn, işaretli); yalnız sıçrama karelerinde uygulanır.
    drift_px_s: f32,
    ball_play: Frequency,
    ball: Option<BallInfo>,
    /// Top bu kediye en yakın mı (kabuk bildirir).
    ball_nearest: bool,
    ball_rest_ms: i64,
    ball_cd_ms: i64,
    /// Son bırakışın tepki zarı atıldı mı.
    ball_roll_done: bool,
    kick_armed: bool,
    kick_out: Option<f32>,
    /// Fareyle tutma ve bırakma fiziği (yalnız o sırada dolu).
    tasima: Option<Tutus>,
    /// Its way down on its wings (`behavior/soar.rs`), and the top of the screen (game px).
    soar: Option<soar::Soar>,
    ceiling: f32,
    /// Tutulurken başın tepesinden göğse uzaklık (sprite pikseli).
    carry_top: f32,
    /// Asılı duruşta göğsün ayaktan yüksekliği (oyun pikseli): altına inince ayaklar yere değer.
    hang_h: f32,
    /// Göğsün karenin ortasından sağa uzaklığı (sprite pikseli).
    grip_dx: f32,
    /// Uçuşta yatay hız (işaretli, oyun pikseli/sn) ve kanat çırpışının gövdeyi oynatması (sprite pikseli).
    fly_v: f32,
    /// Uçuş klibinin her karesinde kanat ucunun satırı (klip seçilince bir kez hesaplanır).
    wing_tops: Vec<u32>,
    bob: (f32, f32),
    /// Çizim ölçeğinin dünya ölçeğine oranı (hız ve boyut tutarlılığı için).
    size_ratio: f32,
    /// 1 on a world as wide as a full HD screen with everything three times as big, more on a wider one: small pets on a
    /// big screen look and go farther, so that they still meet.
    roam: f32,
    /// Zeminden yükseklik, bu karakterin sprite pikseli.
    alt: f32,
    /// Hareket alanının izin verdiği en büyük yükseklik (sprite pikseli); 0: uçmaz.
    max_alt: f32,
    /// The same without the limits of a window edge.
    free_alt: f32,
    /// What it has set off, what flies because of it, and how long it stays black.
    prank: Option<prank::Prank>,
    prank_cd_ms: i64,
    /// Whom it has taken aim at.
    prank_to: Option<String>,
    /// How many rockets it has fired at that one.
    shots: u32,
    /// Its fire pass follows somebody.
    hunt: Option<prank::Hunt>,
    sky: crate::sky::Sky,
    soot_until: u64,
    /// The window edge it stands on, the one it has just left, how long it stays, and the height of what is below it.
    floor: Option<floors::Ledge>,
    skip: Option<u64>,
    stay_ms: i64,
    under: f32,
    flee: bool,
    flee_cd_ms: i64,
    /// Uyku modu: karakter yatar ve uyanmaz (uyku klibi yoksa oturup kıpırdamaz).
    force_sleep: bool,
    /// Kabuğun bildirdiği masaüstü objeleri (her karede yenilenir).
    objects: Vec<ObjInfo>,
    /// Gidilen ya da kullanılan obje: (eylem, kimlik, karar anındaki yeri).
    obj_use: Option<(&'static str, String, f32)>,
    /// İçinde bulunduğu obje: ön kenarı karakteri örter.
    inside: Option<String>,
    /// Objenin içinde ya da kenarında zeminden yükseklik (oyun pikseli, karakter boyundan bağımsız).
    lift: f32,
    /// Obje altından çekilince düşüş hızı.
    lift_v: f32,
    /// Obje elden kaçtı: geri görününce yeniden denenecek eylem ve obje.
    obj_retry: Option<(&'static str, String)>,
    /// Üretilen, kabuğun henüz almadığı obje olayları.
    obj_events: Vec<ObjEvent>,
    /// Yürüyüş hedefe varınca adım döngüsü ilerlemeden biter (obje eylemleri).
    walk_exact: bool,
}

/// İki kedinin tuval merkezleri arasındaki en küçük yürüme mesafesi (oyun pikseli).
pub const MIN_GAP: f32 = 64.0;
/// Tüy bundan uzaksa koşulur.
const BAT_RUN_DIST: f32 = 70.0;
/// Bu yüksekliğin altındaki tüye ayağa kalkılmaz.
const PREY_LOW: f32 = 30.0;
/// Up to this height a sitting cat hits the feather with `bat_*`. Higher up it reaches on its hind legs.
const PREY_MID: f32 = 70.0;
/// Where the paw of `bat_*` and `pin_*` is in the hit frame: this far in front of the middle, and the slack.
const PAW_AHEAD: f32 = 58.0;
const PAW_SLACK: f32 = 16.0;
/// The hit frame of `bat_*` and `pin_*` (the third one).
const PAW_FRAME: u32 = 2;
/// How fast a feather sinks on average (px/s), to guess its height when the cat arrives.
const PREY_SINK: f32 = 38.0;
/// Bundan yakın duran iki kedi üst üste görünür (eşli eylem mesafesi `PAIR_GAP` altında kalmalı).
const STACK_GAP: f32 = 44.0;
/// Oturuşu bundan uzun karakter (büyük köpek) kedi boyundaki yatağa ve kutuya sığmaz.
const BUYUK_OTURUS: u32 = 110;
/// Kedinin yarı eni: büyük karakter bundan fazlası kadar daha geniş yer tutar.
const KEDI_YARI_EN: f32 = 40.0;
/// Uyumak için komşuya en az bu kadar uzak olmak gerekir.
const SLEEP_CLEAR: f32 = 56.0;
/// Koşan kedi için daha geniş mesafe (koşu klibi daha geniş, yanında geçmek üst üste biner).
pub const RUN_GAP: f32 = 96.0;

/// A burning flame closer than this scares a pet (game pixels), how far it then runs, and how long until it cares again.
const BURN_NEAR: f32 = 110.0;
const BURN_FLEE: (f32, f32) = (220.0, 340.0);
/// After reacting, only fire this close makes it move again.
const BURN_HOT: f32 = 60.0;
const BURN_CD_MS: i64 = 20_000;

/// Gerinme ve esnemede doruk karesinde beklenen süre aralığı (ms).
const PEAK_HOLD_MS: (u32, u32) = (900, 1600);

/// 0 ile 1 arasında yumuşak geçiş (başta ve sonda yavaş).
fn smooth(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

fn side(f: Facing) -> &'static str {
    match f {
        Facing::Left => "left",
        _ => "right",
    }
}

impl Cat {
    pub fn new(name: &str, pack: Arc<Pack>, params: Params, mut rng: Rng, x: f32) -> Cat {
        let idle = rng.range_u32(params.idle_ms.0, params.idle_ms.1) as i64;
        let blink = rng.range_u32(3000, 8000) as i64;
        let mut c = Cat {
            proportion: 1.0,
            sniffs: false,
            name: name.to_string(),
            x,
            facing: Facing::Right,
            last_moved_ms: 0,
            active: true,
            pack,
            params,
            base_params: params,
            actions: Actions::default(),
            test_mode: false,
            prey: None,
            forced: None,
            yangin: Yangin::default(),
            burn_cd_ms: 0,
            strafe_play: Frequency::Normal,
            rng,
            state: State::Sit {
                idle_left_ms: idle,
                blink_in_ms: blink,
                blinking: false,
            },
            pose: Pose::Front,
            queue: VecDeque::new(),
            neighbors: Vec::new(),
            dests: Vec::new(),
            buddies: Vec::new(),
            pay: 0.0,
            komsu_pay: Vec::new(),
            buddy_masks: Vec::new(),
            env: Environment::default(),
            treat_ms: 0,
            yawn_echo_ms: 0,
            feat_pair: true,
            feat_care: true,
            feat_clock: true,
            feat_scenes: true,
            scene_wish: None,
            others: Vec::new(),
            leaving: false,
            tease_cd_ms: 60_000,
            insist: false,
            squeeze: 1.0,
            summoned: false,
            called: false,
            hurry: false,
            chase_dir: None,
            chute: None,
            old_chutes: Vec::new(),
            glow: false,
            has_ball: false,
            disc: Default::default(),
            bed: Default::default(),
            carry: None,
            catching: None,
            stalk_ms: 0,
            melt: None,
            welcome_ms: 0,
            aloft: None,
            invite: None,
            perch: None,
            parcels: None,
            unboxed: false,
            voyage: None,
            rescue: false,
            scorched: false,
            noise: None,
            calling: false,
            wet: (false, 0),
            drips_until: 0,
            dripped: 0,
            shakes_until: 0,
            arriving: None,
            fx: Default::default(),
            fx_rng: Rng::new(0x5EED ^ x.to_bits() as u64),
            fx_move: true,
            fx_mood: true,
            seen: Default::default(),
            zoomies_ms: 0,
            tur_kalan_ms: 0,
            tur_rng: Rng::new(name.bytes().fold(x.to_bits() as u64 + 7, |a, b| a.wrapping_mul(31) + b as u64)),
            annoyed_ms: 0,
            pair_out: None,
            last_action: "",
            asleep: false,
            pending_pet: false,
            stroked_ms: 0,
            halt: None,
            nudged_at: None,
            clip: String::new(),
            player: Player::new(1, 1000, true),
            now_ms: 0,
            mouse_play: Frequency::Rare,
            cursor: None,
            cursor_active_ms: 0,
            mouse_cd_ms: 30_000,
            mouse_req: None,
            watch_dwell_ms: 0,
            swat_dwell_ms: 0,
            chase_dwell_ms: 0,
            mouse_target: 0.0,
            bfly: None,
            bfly_swatted: false,
            play_drive: 50,
            play_energy: 50,
            reactions: 0,
            drift_px_s: 0.0,
            ball_play: Frequency::Off,
            ball: None,
            ball_nearest: false,
            ball_rest_ms: 0,
            ball_cd_ms: 30_000,
            ball_roll_done: true,
            kick_armed: false,
            kick_out: None,
            tasima: None,
            soar: None,
            ceiling: f32::MAX,
            carry_top: 0.0,
            hang_h: 0.0,
            grip_dx: 0.0,
            fly_v: 0.0,
            wing_tops: Vec::new(),
            bob: (0.0, 0.0),
            size_ratio: 1.0,
            roam: 1.0,
            alt: 0.0,
            max_alt: 0.0,
            free_alt: 0.0,
            prank: None,
            prank_cd_ms: 5 * 60_000,
            prank_to: None,
            shots: 0,
            hunt: None,
            sky: Default::default(),
            soot_until: 0,
            floor: None,
            skip: None,
            stay_ms: 0,
            under: 0.0,
            flee: false,
            flee_cd_ms: 0,
            force_sleep: false,
            objects: Vec::new(),
            obj_use: None,
            inside: None,
            lift: 0.0,
            lift_v: 0.0,
            obj_retry: None,
            obj_events: Vec::new(),
            walk_exact: false,
            behind: false,
            shown: (x, 0.0),
        };
        c.set_clip("sit_breath");
        if c.buyuk() {
            c.pay = (c.cizim_olcusu().1 as f32 / 2.0 - KEDI_YARI_EN).max(0.0);
        }
        c
    }

    fn set_clip(&mut self, name: &str) {
        self.set_clip_dir(name, false);
    }

    /// Poses of the old sheets and of the drawn scenes do not match to the pixel: the old one melts away.
    fn start_melt(&mut self, name: &str) {
        let melts = |c: &str| self.scene_of(c).is_some_and(|s| s.role.as_deref() != Some("tease")) && !IN_MOTION.iter().any(|m| c.starts_with(m));
        if self.clip != name && self.alt == 0.0 && !self.is_carried() && !self.is_hidden() && (melts(&self.clip) || melts(name)) && !IN_MOTION.iter().any(|m| name.starts_with(m)) {
            let frame = self.player.frame();
            let old = self.pack.get(&self.clip).map(|c| (c, frame.min(c.frame_count.max(1) - 1)));
            let fits = old.zip(self.pack.get(name)).filter(|(o, n)| scenes::alike(*o, (n, 0), scenes::ALIKE_POSE));
            self.melt = fits.map(|((_, f), _)| (self.clip.clone(), f, self.now_ms, self.shown));
        } else if self.clip != name {
            self.melt = None;
        }
    }

    /// The pose that is melting away: (clip, frame, percent still there).
    pub fn melting(&self) -> Option<(&Clip, u32, u32)> {
        let (clip, frame, since, (x, lift)) = self.melt.as_ref()?;
        let t = self.now_ms.saturating_sub(*since);
        // A pet that was put somewhere else (into the box, out of it) leaves no ghost beside it.
        let moved = (self.x - x).abs() > 6.0 || (self.lift - lift).abs() > 2.0;
        if moved || t >= MELT_MS || self.is_carried() || self.is_hidden() {
            return None;
        }
        Some((self.pack.get(clip)?, *frame, 100 - (t * 100 / MELT_MS) as u32))
    }

    fn set_clip_dir(&mut self, name: &str, reverse: bool) {
        self.halt = None;
        let sitting = self.sitting_clip(name);
        let name = sitting.as_deref().unwrap_or(name);
        if self.pack.has(name) {
            self.start_melt(name);
        }
        match self.pack.get(name) {
            Some(cl) => {
                self.player = Player::new(cl.frame_count, cl.frame_ms, cl.looped).with_durations(&cl.frame_durations).reversed(reverse);
                if name.starts_with("fly") && self.clip != name {
                    self.wing_tops = (0..cl.frame_count).map(|i| cl.top_row(i)).collect();
                }
                self.clip = name.to_string();
            }
            None => {
                // Klip yok: sessizce eldekine devam et.
                if self.clip.is_empty() {
                    self.clip = name.to_string();
                }
            }
        }
    }

    /// A pet that sits sideways may have a sitting clip for each side (`sit_breath_left`): the one for the side it looks
    /// to, else the plain one, else whichever there is. None: the name is no sitting clip, or stands as it is.
    fn sitting_clip(&self, name: &str) -> Option<String> {
        if !name.starts_with("sit_") || name.ends_with("_left") || name.ends_with("_right") {
            return None;
        }
        let own = format!("{name}_{}", side(self.facing));
        if self.pack.has(&own) {
            return Some(own);
        }
        let any = || ["left", "right"].map(|s| format!("{name}_{s}")).into_iter().find(|n| self.pack.has(n));
        if self.pack.has(name) { None } else { any() }
    }

    pub fn clip_name(&self) -> &str {
        &self.clip
    }

    pub fn frame_index(&self) -> u32 {
        self.player.frame()
    }

    /// Çizilecek klip, yoksa None (ör. paket tamamen boşsa).
    pub fn current_clip(&self) -> Option<&Clip> {
        if self.is_hidden() || self.not_here_yet() {
            return None;
        }
        self.pack.get(&self.clip)
    }

    /// A hand came down on it. The answer is on the screen in the same frame, whatever it does: a small hop and a sign.
    /// What comes of it (stroking, being picked up) follows later.
    pub fn nudge(&mut self) {
        if !self.active || self.is_hidden() {
            return;
        }
        // Its dream is over, or the heart would lie on it.
        self.fx.list.retain(|p| !matches!(p.kind, crate::fx::Kind::Dream(_)));
        self.sign(if self.annoyed_ms > 0 { crate::fx::Kind::Grumble } else { crate::fx::Kind::Heart });
        // In the air, in the hand and in a drawing with others the picture has its own place.
        let with_others = self.is_guest() || self.scene_of(&self.clip).is_some_and(|s| !s.guests.is_empty());
        if !self.is_airborne() && !self.is_carried() && !with_others {
            self.nudged_at = Some(self.now_ms);
        }
    }

    /// Height of the hop after `nudge` (px of the world). Highest after 50 ms, gone after 200; one asleep only stirs.
    fn hop(&self) -> f32 {
        let Some(t) = self.nudged_at.map(|at| self.now_ms - at).filter(|t| *t < 200) else { return 0.0 };
        if self.asleep || self.sleeps_in_scene() {
            return if t < 120 { 1.0 } else { 0.0 };
        }
        if t < 40 { 2.0 } else if t < 110 { 3.0 } else if t < 160 { 2.0 } else { 1.0 }
    }

    /// It is being stroked right now, in whatever pose.
    pub fn is_stroked(&self) -> bool {
        self.stroked_ms > 0 || matches!(self.state, State::Pet { .. })
    }

    pub fn is_nudged(&self) -> bool {
        self.hop() > 0.0
    }

    /// Somebody walks or runs: it stops where it is, stands to be stroked, then goes on.
    fn halt_to_be_stroked(&mut self) -> bool {
        const MS: i64 = 2500;
        if let Some((left, _)) = &mut self.halt {
            (*left, self.stroked_ms) = (MS, MS);
            return true;
        }
        let on_its_way = matches!(self.state, State::Walk { .. }) && (self.clip.starts_with("walk_") || self.clip.starts_with("run_"));
        let stand = self.clip_for("stand", side(self.facing));
        if !on_its_way || self.scene_of(&self.clip).is_some() || !self.pack.has(&stand) {
            return false;
        }
        let going = self.clip.clone();
        let (clip, frame) = self.firm_stand(&stand);
        self.set_clip(&clip);
        self.player.seek(frame);
        (self.halt, self.stroked_ms) = (Some((MS, going)), MS);
        true
    }

    /// Somebody waits with a hand on it: the way to the stroking pose is quicker than its own pace.
    fn haste(&self) -> f32 {
        if (self.pending_pet || self.hurry) && matches!(self.state, State::OneShot { .. } | State::Walk { tail_left_ms: Some(_), .. }) { settle::HURRY } else { 1.0 }
    }

    /// The picture to stand still in: the end of rising. Some packs rise straight into the first step, a paw in the
    /// air; there the frame of the walk with the most of the feet on the ground is better.
    fn firm_stand(&self, stand: &str) -> (String, u32) {
        let walk = self.clip_for("walk", side(self.facing));
        let last = self.pack.get(stand).map_or(0, |c| c.frame_count - 1);
        let (Some(up), Some(step)) = (self.pack.get(stand), self.pack.get(&walk)) else { return (stand.to_string(), last) };
        let (w, h) = (up.frame_w.min(step.frame_w), up.ground_y.min(step.ground_y));
        // The same picture, whatever the size of the two sheets.
        let at = |c: &Clip, f: u32, x: u32, y: u32| c.pixel(f, (c.frame_w - w) / 2 + x, c.ground_y - y);
        let same = (0..w).all(|x| (0..=h).all(|y| (at(up, last, x, y)[3] > 30) == (at(step, 0, x, y)[3] > 30)));
        let best = (0..step.frame_count).rev().max_by_key(|f| step.footing(*f)).filter(|f| same && step.footing(*f) > up.footing(last));
        best.map_or((stand.to_string(), last), |f| (walk, f))
    }

    /// Asked for something else while it stands to be stroked: it sits down first, as after every walk.
    fn leave_halt(&mut self) {
        if self.halt.take().is_none() {
            return;
        }
        (self.stroked_ms, self.asleep) = (0, false);
        self.queue.clear();
        let stand = self.clip_for("stand", side(self.facing));
        self.queue.push_back(Step::Play { clip: stand, reverse: true, hold: false });
        self.pose = Pose::Side;
        self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
    }

    /// Stroking. One asleep sleeps on, one on its feet stays on them, everybody else sits down for it.
    pub fn pet(&mut self) {
        if self.is_airborne() || self.is_carried() || self.annoyed_ms > 0 {
            return;
        }
        // On the way to its bed it already counts as asleep, but it is on its feet.
        if !self.force_sleep && self.halt_to_be_stroked() {
            return;
        }
        if self.asleep || self.sleeps_in_scene() {
            self.stroked_ms = 2500;
            return;
        }
        self.pet_seated();
    }

    /// Two quick taps: no more sleep, whether it sleeps already, is about to, or does it in a drawing.
    pub fn rouse(&mut self) {
        if (self.asleep || self.sleeps_in_scene()) && self.halt.is_none() {
            self.pet_seated();
            self.pending_pet = false;
        }
    }

    /// Wakes up if it has to and comes to sit in front to be stroked.
    fn pet_seated(&mut self) {
        // Havadaki, uyku modundaki ya da dokunmaktan bıkmış karakter okşanmaz.
        if self.is_airborne() || self.is_carried() || self.force_sleep || self.annoyed_ms > 0 {
            return;
        }
        if matches!(self.state, State::Pet { .. }) {
            if let State::Pet { left_ms } = &mut self.state {
                *left_ms = 2500;
            }
            return;
        }
        if self.asleep {
            // Uyuyan kedi önce yumuşakça uyanır, sonra okşanır.
            self.pending_pet = true;
            self.queue.retain(|st| !matches!(st, Step::Sleep { .. }));
            if let State::Sleeping { left_ms } = &mut self.state {
                *left_ms = 0;
            }
            return;
        }
        if matches!(self.state, State::Hop { .. }) {
            return; // havada, kenarı aşıyor
        }
        if self.inside.is_some() && self.clip.starts_with("sit_") {
            // Kutunun içinde okşanır, sonra kaldığı yerden çıkar.
            self.state = State::Pet { left_ms: 2500 };
            self.set_clip(if self.pack.has("sit_blink") { "sit_blink" } else { "sit_breath" });
            return;
        }
        if self.pending_pet {
            return; // zaten okşanmak için oturuyor
        }
        if matches!(self.state, State::Waiting { .. }) {
            self.stroked_ms = 2500; // it lies there and waits for somebody: it likes it and stays
            return;
        }
        if self.is_guest() || matches!(self.state, State::Dash { .. } | State::Slide { .. }) {
            return;
        }
        if matches!(self.state, State::Sit { .. }) {
            self.pet_now();
            return;
        }
        // It sits down the way it would by itself, only quicker, and is stroked then.
        self.settle(None, Vec::new());
        self.pending_pet = true;
    }

    /// Köprüler bitti (ya da gerek yok): kedi önden oturuşta okşanır.
    fn pet_now(&mut self) {
        // Okşama her şeyi keser: sıra boşalır, kedi önden oturuşa döner.
        self.queue.clear();
        self.pose = Pose::Front;
        self.state = State::Pet { left_ms: 2500 };
        let name = if self.pack.has("sit_blink") {
            "sit_blink"
        } else {
            "sit_breath"
        };
        self.set_clip(name);
    }

    /// Test modu: bekleme ve uyku süreleri kısalır, uyku sık seçilir.
    pub fn set_test_mode(&mut self, on: bool) {
        self.test_mode = on;
        self.params = self.base_params;
        if on {
            self.params.idle_ms = (800, 2500);
            self.params.sleep_ms = (8000, 12000);
            self.params.w_sleep = (self.params.w_sleep * 8.0).max(1.0);
        }
    }

    /// Ayarları uygular: karakter (mizaç) ve eylem şalterleri. Test modu açıksa süreleri korur.
    pub fn apply_settings(&mut self, cs: &CatSettings) {
        self.base_params = Params::from_temperament(&cs.effective_temperament());
        self.actions = cs.actions;
        self.set_active(cs.enabled);
        let t = cs.effective_temperament();
        self.play_drive = ((t.playfulness as u32 * 2 + t.energy as u32) / 3) as u8;
        self.play_energy = t.energy;
        self.set_test_mode(self.test_mode);
    }

    /// Masaüstünde görünsün mü? Yeniden açılırken sakin bir oturuşla başlar.
    pub fn set_active(&mut self, on: bool) {
        if on == self.active {
            return; // the shells repeat it with every settings change
        }
        // Whatever it was part of is over: nothing in the air or in the hand comes back later.
        (self.chute, self.aloft, self.tasima) = (None, None, None);
        self.old_chutes.clear();
        (self.floor, self.skip) = (None, None);
        (self.prank, self.sky, self.soot_until) = (None, Default::default(), 0);
        (self.perch, self.inside, self.lift, self.lift_v) = (None, None, 0.0, 0.0);
        self.limit_alt();
        if on {
            self.queue.clear();
            self.asleep = false;
            self.pending_pet = false;
            self.mouse_req = None;
            self.forced = None;
            self.alt = 0.0;
            let idle = self.rng.range_u32(self.params.idle_ms.0, self.params.idle_ms.1) as i64;
            self.state = State::Sit { idle_left_ms: idle, blink_in_ms: 3000, blinking: false };
            self.set_clip("sit_breath");
            self.melt = None;
        }
        if !on {
            self.welcome_ms = 0;
            // Its clock stops: nothing of it may stay behind and keep the others busy.
            self.yangin.yamalar.clear();
            self.fx.list.clear();
            self.queue.clear();
            (self.alt, self.fly_v, self.bob) = (0.0, 0.0, (0.0, 0.0));
            self.state = State::Sit { idle_left_ms: 1000, blink_in_ms: 3000, blinking: false };
        }
        (self.arriving, self.leaving, self.chase_dir) = (None, false, None);
        (self.halt, self.stroked_ms, self.nudged_at) = (None, 0, None);
        self.invite = None;
        (self.called, self.hurry) = (false, false);
        self.active = on;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    fn has_any_side(&self, base: &str) -> bool {
        ["left", "right"].iter().any(|s| self.pack.has(&format!("{base}_{s}")))
    }

    /// Havalanma, uçuş ve iniş klipleri var mı (alandan bağımsız).
    pub fn has_flight_clips(&self) -> bool {
        self.has_any_side("takeoff") && self.has_any_side("fly") && self.has_any_side("land")
    }

    pub fn can_flap(&self) -> bool {
        self.has_any_side("flap")
    }

    pub fn can_fire(&self) -> bool {
        self.has_any_side("breath")
    }

    pub fn max_alt_px(&self) -> f32 {
        self.max_alt
    }

    /// En büyük klibin kare yüksekliği (sprite pikseli).
    pub fn canvas_h(&self) -> u32 {
        self.pack.clips.values().map(|c| c.frame_h).max().unwrap_or(0)
    }

    /// Oturan karenin genişliği: gölge için standart boy.
    pub fn sit_w(&self) -> u32 {
        self.pack.get("sit_breath").or_else(|| self.current_clip()).map(|c| c.frame_w).unwrap_or(96)
    }

    /// Oturuş klibinin kare yüksekliği (yoksa en büyük klip).
    pub fn sit_h(&self) -> u32 {
        self.pack.get("sit_breath").map(|c| c.frame_h).unwrap_or_else(|| self.canvas_h())
    }

    /// Çizim ölçeğinin dünya ölçeğine oranı (1: aynı). Yürüme hızı buna göre ayarlanır.
    pub fn set_size_ratio(&mut self, r: f32) {
        let r = r.clamp(0.08, 12.0);
        if r != self.size_ratio {
            self.size_ratio = r;
            // At a bowl or on the way to it: its mouth is somewhere else now, so it comes up to the bowl again.
            if let Some((_, _, x)) = self.obj_use.as_mut().filter(|u| matches!(u.0, "eat" | "drink")) {
                *x = f32::NAN;
                self.objects.clear();
            }
        }
    }

    pub fn size_ratio(&self) -> f32 {
        self.size_ratio
    }

    /// Hareket alanının en büyük yüksekliği (sprite pikseli). 0 ya da çok küçükse karakter uçmaz.
    pub fn set_max_alt(&mut self, a: f32) {
        self.free_alt = a;

        self.limit_alt();
    }

    /// Zeminden yükseklik (sprite pikseli); yerdeyse 0.
    pub fn alt(&self) -> f32 {
        self.alt
    }

    /// Objenin içindeyken zeminden yükseklik (oyun pikseli).
    pub fn lift(&self) -> f32 {
        self.lift + self.hop()
    }

    /// The same as it is drawn: whoever floats goes up and down with the water.
    pub fn shown_lift(&self) -> f32 {
        self.lift() + self.bob()
    }

    /// Karakterin içinde olduğu obje (yatak, kutu). Yalnız onun ön kenarı karakteri örter.
    pub fn is_behind(&self) -> bool {
        self.behind
    }

    pub fn inside(&self) -> Option<&str> {
        self.inside.as_deref()
    }

    pub fn is_airborne(&self) -> bool {
        self.alt > 0.5
    }

    /// Fareyle tutuluyor mu.
    pub fn is_held(&self) -> bool {
        matches!(self.state, State::Held)
    }

    /// Elde, havada ya da yeni konmuş: fizik bitene kadar başka karar verilmez.
    pub fn is_carried(&self) -> bool {
        matches!(self.state, State::Held | State::Dropped { .. } | State::Chute { .. } | State::Landing { .. } | State::Skid { .. })
    }

    /// Gövdenin yatıklığı (radyan) ve döndüğü noktanın karenin ortasından uzaklığı ile ayaktan yüksekliği (sprite pikseli). Açı 3 derecelik
    /// adımlara oturur.
    pub fn tilt(&self) -> Option<(f32, [f32; 2])> {
        let t = self.tasima.as_ref()?;
        const ADIM: f32 = std::f32::consts::PI / 60.0;
        let a = (t.aci / ADIM).round() * ADIM;
        (a != 0.0).then(|| (a, [self.grip_dx, t.beden.gogus / self.size_ratio.max(0.1)]))
    }

    /// Tutulan karakterin klibi ve donacağı kare: gövdesi dik olan bir kare aranır.
    fn held_clip(&self) -> (String, u32) {
        let s = side(self.facing);
        for (ad, kare) in [("held", 0), ("swat", 3), ("takeoff", 2)] {
            for y in [s, "right", "left"] {
                let c = format!("{ad}_{y}");
                if self.pack.has(&c) {
                    return (c, kare);
                }
            }
        }
        ("sit_breath".into(), 0)
    }

    /// Göğsün yerinden karenin yerini bulur.
    fn place_carried(&mut self) {
        let r = self.size_ratio.max(0.1);
        if let Some(t) = &self.tasima {
            self.x = t.x - self.grip_dx * r;
            self.alt = (t.ayak() / r).max(0.0);
        }
    }

    /// Oynayan klibin verilen karesinde çizimin zeminden boyu (sprite pikseli).
    fn clip_height(&self, kare: u32) -> f32 {
        self.current_clip().map_or(60.0, |c| c.ground_y.saturating_sub(c.top_row(kare.min(c.frame_count - 1))) as f32)
    }

    /// Havada klip değiştirir; göğüs yerinde kalır, ayağın yüksekliği yeni çizime göre değişir. Yoksa gövde
    /// asılı duruştan düşüşe geçerken zıplar.
    fn set_carry_clip(&mut self, clip: &str, kare: u32) {
        if self.clip == clip || !self.pack.has(clip) {
            return;
        }
        self.set_clip(clip);
        self.player.seek(kare);
        // Göğsü yazılı olmayan karede baş ile göğüs arası, asılı duruştaki kadardır.
        let tahmin = self.clip_height(kare) - self.carry_top;
        let [dx, g] = self.current_clip().and_then(|c| c.grip).unwrap_or([0.0, tahmin]);
        self.grip_dx = dx;
        if let Some(t) = self.tasima.as_mut() {
            t.beden.gogus = g.max(4.0) * self.size_ratio.max(0.1);
        }
    }

    /// İmleç (oyun pikseli: `cx` yatay, `ch` zeminden yükseklik) karakteri tutar.
    pub fn grab(&mut self, cx: f32, ch: f32) {
        if self.is_held() {
            return;
        }
        let r = self.size_ratio.max(0.1);
        self.leave_ledge();
        if self.scene_of(&self.clip).is_some() {
            // A scene may draw the pet away from its place: it is taken where it is seen.
            if let Some((back, front, _)) = self.outline() {
                self.x += (back + front) / 2.0 * r * if self.facing == Facing::Left { -1.0 } else { 1.0 };
            }
        }
        (self.arriving, self.leaving, self.chase_dir) = (None, false, None);
        self.welcome_ms = 0;
        if let Some(c) = &mut self.chute {
            c.cut_loose(self.now_ms);
        }
        self.queue.clear();
        self.forced = None;
        self.mouse_req = None;
        self.pending_pet = false;
        (self.called, self.hurry) = (false, false);
        self.kick_armed = false;
        self.drift_px_s = 0.0;
        self.asleep = false;
        (self.obj_use, self.obj_retry) = (None, None);
        let kalkik = std::mem::take(&mut self.lift) + self.hop();
        (self.nudged_at, self.stroked_ms, self.halt) = (None, 0, None);
        (self.inside, self.perch, self.lift_v) = (None, None, 0.0);
        self.fly_v = 0.0;
        self.bob = (0.0, 0.0);
        self.pose = Pose::Side;
        let eski_kavrama = self.current_clip().and_then(|c| c.grip);
        let (klip, kare) = self.held_clip();
        self.set_clip(&klip);
        self.player.seek(kare);
        let ejder = self.has_flight_clips();
        let boy = self.clip_height(kare);
        // Asılı çizimde koltuk altı, tepeden boyun üçte biri kadar aşağıdadır; yedek karelerde biraz daha.
        let tahmin = (boy * if klip.starts_with("held") { 0.68 } else { 0.6 }).max(4.0);
        let [dx, g] = self.current_clip().and_then(|c| c.grip).unwrap_or([0.0, tahmin]);
        let gogus = g * r;
        (self.grip_dx, self.hang_h) = (dx, gogus);
        self.carry_top = (boy - gogus / r).max(0.0);
        let beden = Beden { gogus, sarkac: gogus * 0.6, gecikme: if ejder { 0.09 } else { 0.05 } };
        // Havadayken yeniden tutulursa yeri ve hızı taşınır; yerdeyken ayaklar yerden kopmadan kaldırılır.
        let eski = self.tasima.take();
        self.tasima = Some(Tutus::new(beden, 0.0, 0.0, cx, ch));
        let kalkis = self.clip_for("lift", side(self.facing));
        if eski.is_none() && self.alt < 3.0 {
            self.set_carry_clip(&kalkis, 0);
        }
        let beden = self.tasima.as_ref().map_or(beden, |t| t.beden);
        let [kx, kh] = eski_kavrama.unwrap_or([self.grip_dx, beden.gogus / r]);
        let mut t = Tutus::new(beden, self.x + kx * r, self.alt * r + kalkik + kh * r, cx, ch);
        if let Some(e) = eski {
            t = Tutus::new(beden, e.x, e.h, cx, ch);
            (t.vx, t.vh, t.aci, t.acisal) = (e.vx, e.vh, e.aci, e.acisal);
        }
        self.tasima = Some(t);
        self.state = State::Held;
        self.place_carried();
    }

    /// Tutarken her karede: imlecin yeri.
    pub fn drag_to(&mut self, cx: f32, ch: f32) {
        if let (State::Held, Some(t)) = (&self.state, self.tasima.as_mut()) {
            t.hedefle(cx, ch);
        }
    }

    /// Elden bırakır: karakter o anki hızıyla düşer; kanatlıysa ve yer yeterince uzaksa süzülür.
    pub fn let_go(&mut self) {
        if !self.is_held() {
            return;
        }
        let Some(t) = self.tasima.as_mut() else {
            self.go_sit();
            return;
        };
        t.birak();
        self.soar = None;
        let (vx, ayak) = (t.vx, t.ayak() - self.under);
        if vx.abs() > 40.0 {
            self.facing = if vx > 0.0 { Facing::Right } else { Facing::Left };
        }
        let kanat = self.has_flight_clips() && ayak > tasima::KANAT_ICIN_YUKSEKLIK;
        if !kanat && self.open_chute(ayak, false) {
            return;
        }
        let s = side(self.facing);
        let dusus = self.clip_for("drop", s);
        let c = if self.pack.has(&dusus) {
            dusus
        } else {
            self.clip_for(if self.has_flight_clips() { "land" } else { "pounce" }, s)
        };
        if ayak > 1.0 && self.pack.has(&c) {
            let n = self.pack.get(&c).map_or(1, |c| c.frame_count);
            self.set_carry_clip(&c, if n > 5 { 5 } else { 0 });
        }
        self.state = State::Dropped { ms: 0, kanat };
    }

    /// Asılı kareyi fizik seçer: 0 düz, 1 ayaklar solda, 2 sağda, 3 göz kırpma. Ayaklar yerdeyken kaldırılma karesi.
    fn pick_held_frame(&mut self, ayak_aci: f32) {
        let s = side(self.facing);
        let (asili, kalkis) = (self.clip_for("held", s), self.clip_for("lift", s));
        if !self.pack.has(&asili) {
            return;
        }
        // Göğüs asılı boydan alçaktayken ayaklar hâlâ yere uzanır.
        let pay = if self.clip == kalkis { 6.0 } else { 2.0 };
        if self.tasima.as_ref().is_some_and(|t| t.h < self.hang_h + pay) && self.pack.has(&kalkis) {
            self.set_carry_clip(&kalkis, 0);
            return;
        }
        self.set_carry_clip(&asili, 0);
        // Eşiğin iki yanında titremesin: girişi çıkışından yüksektir.
        let simdi = self.player.frame();
        let (gir, cik) = (0.20, 0.11);
        let kare = if ayak_aci < -gir || (simdi == 1 && ayak_aci < -cik) {
            1
        } else if ayak_aci > gir || (simdi == 2 && ayak_aci > cik) {
            2
        } else if self.now_ms % 3700 < 170 {
            3
        } else {
            0
        };
        self.player.seek(kare);
    }

    /// Fizik aşamaları. Yerini ve hızını yalnız `tasima` belirler.
    fn update_carry(&mut self, dt_ms: u32, lo: f32, hi: f32) {
        let dt = dt_ms as i64;
        let r = self.size_ratio.max(0.1);
        self.last_moved_ms = self.now_ms;
        match self.state.clone() {
            State::Held => {
                let Some(t) = self.tasima.as_mut() else { return self.go_sit() };
                t.elde(dt_ms);
                if t.x < lo || t.x > hi {
                    t.x = t.x.clamp(lo, hi);
                    t.vx = 0.0;
                }
                let ayak_aci = t.ayak_aci;
                self.pick_held_frame(ayak_aci);
                self.place_carried();
            }
            State::Dropped { ms, kanat } => {
                let ms = ms + dt;
                let mut itis = 0.0;
                if kanat && ms >= self.opens_at() {
                    let (vx, vh) = self.tasima.as_ref().map_or((0.0, 0.0), |t| (t.vx, t.vh));
                    let brakes = ["brake", "touch"].iter().any(|c| self.clip.starts_with(c));
                    if !brakes && vx.abs() > 25.0 {
                        self.facing = if vx > 0.0 { Facing::Right } else { Facing::Left };
                    }
                    let klip = if self.beats_on(ms) { self.clip_for("fly", side(self.facing)) } else { self.wing_clip() };
                    // A turn does not interrupt the beat.
                    let kare = if klip.starts_with("fly") && self.clip.starts_with("fly") { self.player.frame() } else { 0 };
                    self.set_carry_clip(&klip, kare);
                    let hiz = self.beat_pace(vh);
                    self.player.tick((dt_ms as f32 * hiz) as u32);
                    if klip.starts_with("fly") {
                        itis = self.wing_push();
                    }
                }
                let (ax, ah) = if kanat { self.soar(ms, dt_ms, itis, lo, hi) } else { (0.0, 0.0) };
                let Some(t) = self.tasima.as_mut() else { return self.go_sit() };
                let carpma = t.havada(dt_ms, ax, ah, lo, hi);
                let vx = t.vx;
                self.place_carried();
                self.state = State::Dropped { ms, kanat };
                if self.plunge(lo, hi) {
                    return;
                }
                if let Some(v) = carpma {
                    self.touch_down(v, vx);
                }
            }
            State::Chute { ms } => self.update_chute(ms, dt_ms, lo, hi),
            State::Landing { left_ms, total_ms, derin } => {
                let left = left_ms - dt;
                // Önce değer (sondan bir önceki kare), sonra çömelir ve doğrulur (son kare).
                let n = self.current_clip().map_or(1, |c| c.frame_count);
                self.player.seek(if self.clip.starts_with("landing") {
                    self.landing_frame(left, total_ms, derin)
                } else if left * 3 > total_ms * 2 {
                    n.saturating_sub(2)
                } else {
                    n - 1
                });
                if left > 0 {
                    self.state = State::Landing { left_ms: left, total_ms, derin };
                } else {
                    self.settle_after_drop(derin, lo, hi);
                }
            }
            State::Skid { v, derin } => {
                let s = dt_ms as f32 / 1000.0;
                let yeni = (v.abs() - SKID_DEC * s).max(0.0) * v.signum();
                let yol = 0.5 * (v + yeni) * s;
                self.x = (self.x + yol).clamp(lo, hi);
                // Ayak kaymasın: klip, alınan yol kadar ilerler.
                let zemin = self.current_clip().and_then(|c| c.ground_speed).unwrap_or(self.params.walk_px_s).max(1.0) * r;
                self.player.tick((yol.abs() / zemin * 1000.0).round() as u32);
                if yeni.abs() < SKID_MIN || self.x <= lo || self.x >= hi {
                    self.settle_after_drop(derin, lo, hi);
                } else {
                    self.state = State::Skid { v: yeni, derin };
                }
            }
            _ => {}
        }
    }

    /// Kanatlı inişin klibi: hızla yana giderken süzülür, yere yaklaşınca frenler, sonra ayağını uzatır.
    /// Çizimi olmayan aşama uçuş klibiyle geçer.
    fn wing_clip(&self) -> String {
        let s = side(self.facing);
        let Some(t) = &self.tasima else { return self.clip.clone() };
        let r = self.size_ratio.max(0.1);
        let [suzul, frenle, deg] = ["glide", "brake", "touch"].map(|a| self.clip_for(a, s));
        // A drawing that hangs lower from its chest than the chest is high would push the body up.
        let fits = |c: &String| self.pack.get(c).is_some_and(|k| k.grip.is_none_or(|g| g[1] * r <= t.h - self.under + 1.0));
        // Frenleme geri dönmez: klip değişince ayak yüksekliği de değişir, aşamalar gidip gelmesin.
        if self.clip == deg || (self.clip == frenle && (t.ayak() - self.under) < BRAKE_TOUCH * r && fits(&deg)) {
            return deg;
        }
        if self.clip == frenle || (t.vh < 0.0 && (t.ayak() - self.under) < BRAKE_FROM * r && fits(&frenle)) {
            return frenle;
        }
        let hizli = if self.clip == suzul { GLIDE_MIN * 0.6 } else { GLIDE_MIN };
        if t.vx.abs() > hizli && t.vh.abs() < 360.0 && self.pack.has(&suzul) {
            return suzul;
        }
        self.clip_for("fly", s)
    }

    /// Kanadın bu karedeki itişi (-1..1).
    fn wing_push(&self) -> f32 {
        tasima::kanat_itisi(&self.wing_tops, self.player.frame() as usize)
    }

    /// Yerdeki klibe geçerken göğüs yatayda kaymaz.
    fn keep_chest(&mut self, eski_dx: f32) {
        self.grip_dx = self.current_clip().and_then(|c| c.grip).map_or(0.0, |g| g[0]);
        self.x += (eski_dx - self.grip_dx) * self.size_ratio.max(0.1);
    }

    /// Frame of the landing clip (contact, crouch, rising). The crouch lasts longer after a hard fall,
    /// and a soft landing only touches the ground.
    fn landing_frame(&self, left: i64, total_ms: i64, derin: bool) -> u32 {
        let n = self.current_clip().map_or(1, |c| c.frame_count);
        let gone = 1.0 - left as f32 / total_ms.max(1) as f32;
        let (down, up) = if derin { (0.2, 0.75) } else { (0.3, 0.7) };
        let f = if total_ms <= 90 || gone < down { 0 } else if gone < up { 1 } else { 2 };
        f.min(n - 1)
    }

    fn touch_down(&mut self, carpma: f32, vx: f32) {
        self.tasima = None;
        self.alt = 0.0;
        self.pose = Pose::Side;
        let eski_dx = self.grip_dx;
        let derin = carpma > LAND_HARD;
        let s = side(self.facing);
        if vx.abs() > SKID_MIN * 1.5 {
            let kos = self.clip_for("run", s);
            let yuru = self.clip_for("walk", s);
            let esik = 1.3 * self.pack.get(&yuru).and_then(|c| c.ground_speed).unwrap_or(self.params.walk_px_s);
            let c = if vx.abs() > esik && self.pack.has(&kos) { kos } else { yuru };
            if self.pack.has(&c) {
                self.set_clip(&c);
                self.keep_chest(eski_dx);
                self.state = State::Skid { v: vx, derin };
                return;
            }
        }
        let own = self.clip_for("landing", s);
        let c = if self.has_flight_clips() || !self.pack.has(&own) {
            self.clip_for(if self.has_flight_clips() { "land" } else { "pounce" }, s)
        } else {
            own
        };
        if self.pack.has(&c) {
            self.set_clip(&c);
            self.keep_chest(eski_dx);
        }
        let ms = if carpma < LAND_SOFT { 90 } else if derin { 420 } else { 220 };
        self.state = State::Landing { left_ms: ms, total_ms: ms, derin };
    }

    /// Konduktan sonra ayaktan yan oturuşa, oradan olağan yaşama döner. Yüksekten düşen önce kendini toparlar.
    fn settle_after_drop(&mut self, derin: bool, lo: f32, hi: f32) {
        self.tasima = None;
        self.alt = 0.0;
        self.pose = Pose::Side;
        self.queue.clear();
        let s = side(self.facing);
        let kalk = self.clip_for("stand", s);
        if self.pack.has(&kalk) {
            self.queue.push_back(Step::Play { clip: kalk, reverse: true, hold: false });
        }
        if derin {
            let ad = if self.rng.next_f32() < 0.5 { "lick" } else { "ear" };
            let c = self.clip_for(ad, s);
            if self.pack.has(&c) {
                self.queue.push_back(Step::Play { clip: c, reverse: false, hold: false });
            }
        }
        self.next_step(lo, hi);
    }

    /// Fare yaklaşınca kaçsın mı (iş odağı modu).
    pub fn set_flee(&mut self, on: bool) {
        self.flee = on;
    }

    /// Uyku modu: yatıp uyur ve uyanmaz; kapanınca doğal uyanış.
    pub fn set_force_sleep(&mut self, on: bool) {
        if self.force_sleep && !on {
            if let State::Sleeping { left_ms } = &mut self.state {
                *left_ms = 0;
            }
        }
        self.force_sleep = on;
    }

    /// Ateş geçişi sıklığı.
    pub fn set_strafe(&mut self, f: Frequency) {
        self.strafe_play = f;
    }

    /// Yerdeki alevler (çizim için).
    pub fn yangin(&self) -> &Yangin {
        &self.yangin
    }

    /// Ateş geçişinde ateş püskürtülüyor mu; öyleyse ateş akışının boyu (kısa bir tutuşma payıyla).
    pub fn ates_akisi(&self) -> Option<f32> {
        let State::Strafe { t, pass, boy, .. } = self.state else { return None };
        let gecen = t - gecis::DALIS_MS;
        (0..pass + 180).contains(&gecen).then(|| {
            let tutusma = (0.45 + gecen as f32 / 360.0).min(1.0);
            let sonus = if gecen > pass { 0.6 } else { 1.0 };
            boy * tutusma * sonus
        })
    }

    pub fn now_ms(&self) -> u64 {
        self.now_ms
    }

    /// How much steeper and slower the fire pass is on a narrow screen: 1 is the full width.
    fn pass_squeeze(&self, lo: f32, hi: f32) -> f32 {
        let full = (gecis::DALIS_DX + gecis::YUKSELIS_DX + gecis::HIZ * gecis::GECIS_MS.0 as f32 / 1000.0) * self.size_ratio;
        ((hi - lo) / full.max(1.0)).min(1.0)
    }

    fn gecis_mumkun(&self, lo: f32, hi: f32) -> bool {
        self.pass_squeeze(lo, hi) >= gecis::EN_DAR
            && ["left", "right"].iter().any(|s| self.can_fly_side(s) && gecis::var(&self.pack, s))
    }

    /// Havalan, başlangıca uç, geçişi yap, biraz daha uçup in.
    fn gecis_planla(&mut self, lo: f32, hi: f32, steps: &mut Vec<Step>) -> bool {
        // Geniş tarafa doğru.
        let mut dir: f32 = self.chase_dir.take().unwrap_or(if hi - self.x >= self.x - lo { 1.0 } else { -1.0 });
        let yon = |d: f32| if d > 0.0 { "right" } else { "left" };
        if !(self.can_fly_side(yon(dir)) && gecis::var(&self.pack, yon(dir))) {
            dir = -dir;
        }
        let s = yon(dir);
        if !self.gecis_mumkun(lo, hi) || !gecis::var(&self.pack, s) {
            return false;
        }
        let Some((low, boy)) = gecis::alcak_yukseklik(&self.pack, s, self.max_alt, &mut self.rng) else { return false };
        self.squeeze = self.pass_squeeze(lo, hi);
        let r = self.size_ratio * self.squeeze;
        let sabit = (gecis::DALIS_DX + gecis::YUKSELIS_DX) * r;
        let sigan = (((hi - lo) - sabit) / (gecis::HIZ * r) * 1000.0) as i64;
        let pass = (self.rng.range_u32(1500, gecis::GECIS_MS.1 as u32) as i64).min(sigan).max(gecis::GECIS_MS.0);
        let yol = sabit + gecis::HIZ * r * pass as f32 / 1000.0;
        let bas = if dir > 0.0 { self.x.clamp(lo, (hi - yol).max(lo)) } else { self.x.clamp((lo + yol).min(hi), hi) };
        let high = (self.max_alt * (0.75 + 0.25 * self.rng.next_f32())).max(low);
        let son = bas + dir * yol;
        self.face_for_takeoff(if bas >= self.x { Facing::Right } else { Facing::Left }, steps);
        steps.push(Step::Takeoff { to_alt: 0.0 });
        steps.push(Step::Cruise { target: bas, alt: high, land: false });
        steps.push(Step::Strafe { dir, pass, low, boy });
        if self.feat_scenes && self.rng.next_f32() < 0.5 {
            // Breathes fire on the way down and lands right behind its own flames.
            let past = bas + dir * (gecis::DALIS_DX * r + gecis::HIZ * r * pass as f32 / 1000.0);
            let far = (gecis::YUKSELIS_DX * r).max(low * r / DESCENT_SLOPE);
            steps.push(Step::Cruise { target: (past + dir * far).clamp(lo, hi), alt: low, land: true });
            steps.push(Step::Land);
            return true;
        }
        // Yaktıktan sonra hemen konmaz: biraz daha uçar, döner, öyle iner.
        let r = self.size_ratio;
        let ileri = (son + dir * 90.0 * r).clamp(lo, hi);
        let geri = (ileri - dir * (260.0 + 220.0 * self.rng.next_f32()) * r).clamp(lo, hi);
        steps.push(Step::Cruise { target: ileri, alt: high, land: false });
        steps.push(Step::Cruise { target: geri, alt: high * 0.8, land: true });
        steps.push(Step::Land);
        true
    }

    /// Klip zaten oynuyorsa baştan başlatmadan sürdürür.
    fn klip_degistir(&mut self, ad: &str) {
        if self.clip != ad {
            self.set_clip(ad);
        }
    }

    pub fn facing(&self) -> Facing {
        self.facing
    }

    /// Klibi olduğu için uçabilir mi (havalanma, uçuş ve iniş klipleri ile yeterli alan).
    pub fn can_fly(&self) -> bool {
        self.max_alt >= MIN_FLIGHT_ALT
            && ["takeoff", "fly", "land"].iter().all(|b| {
                self.pack.has(&format!("{b}_right")) || self.pack.has(&format!("{b}_left"))
            })
    }

    fn can_fly_side(&self, s: &str) -> bool {
        self.max_alt >= MIN_FLIGHT_ALT
            && ["takeoff", "fly", "land"].iter().all(|b| self.pack.has(&format!("{b}_{s}")))
    }

    /// Yatıp uyuyabilir mi (herhangi bir yönde yatma ve uyku klibi var).
    fn can_sleep(&self) -> bool {
        ["left", "right"].iter().any(|s| !self.sleep_styles(s).is_empty() && self.pack.has(&format!("lie_{s}")))
    }

    /// Fare oyunlarının sıklığı (kapalı, seyrek, normal, sık).
    pub fn set_mouse_play(&mut self, f: Frequency) {
        self.mouse_play = f;
    }

    /// Topun sıklığı (kapalı, seyrek, normal, sık): hem bırakılan topa koşma hem boşta oynama.
    pub fn set_ball_play(&mut self, f: Frequency) {
        self.ball_play = f;
    }

    /// Her karede topun durumunu bildirir (`None`: top yok). `nearest`: top bu kediye en yakın.
    pub fn feed_ball(&mut self, info: Option<BallInfo>, nearest: bool) {
        // Up on a window the toys on the floor are out of reach.
        let info = info.filter(|_| self.floor.is_none());
        // Only a throw of the user starts a game: a ball that a pet puts down stays where it is.
        if info.is_some_and(|b| b.hand) {
            self.ball_roll_done = false;
        }
        self.ball = info;
        self.ball_nearest = nearest;
    }

    /// Kedinin topa verdiği vuruş: işaretli yatay hız (px/sn). Okununca sıfırlanır.
    pub fn take_kick(&mut self) -> Option<f32> {
        self.kick_out.take()
    }

    /// Her karede masaüstü objelerinin durumunu bildirir. Liste değişmediyse hiçbir şey kopyalanmaz.
    pub fn feed_objects(&mut self, objs: &[ObjInfo]) {
        let objs = if self.floor.is_some() { &[] } else { objs };
        if self.objects.as_slice() != objs {
            self.objects.clear();
            self.objects.extend_from_slice(objs);
            self.follow_object();
        }
    }

    /// Upright at the post: the front paws come down before anything else happens.
    fn climb_down(&mut self) {
        if self.clip.starts_with("scratchin") && matches!(self.state, State::OneShot { .. }) {
            // Half way up or down: back from the frame that is on the screen.
            self.queue.push_back(Step::Part { clip: self.clip.clone(), frames: self.frame_index() + 1, reverse: true });
        } else if self.clip.starts_with("scratch") {
            let clip = self.clip_for("scratchin", side(self.facing));
            if self.pack.has(&clip) {
                self.queue.push_back(Step::Play { clip, reverse: true, hold: false });
            }
        }
    }

    /// Where to stand at the post, see `exact_place`.
    fn scratch_target(&self, o: &ObjInfo, lo: f32, hi: f32) -> Option<(f32, Facing, bool)> {
        let contact = |f: Facing| self.pack.get(&self.clip_for("scratch", side(f))).and_then(|c| c.contact);
        let toward = if o.x >= self.x { Facing::Right } else { Facing::Left };
        if contact(toward).is_none() {
            return self.reach_target(o, SCRATCH_REACH, lo, hi).map(|(t, f)| (t, f, true));
        }
        let reach = |f: Facing| contact(f).map(|c| c * self.size_ratio.max(0.1) + o.half_w * POST_COLUMN);
        self.exact_place(o.x, reach, POST_TOO_CLOSE, lo, hi)
    }

    /// Where to stand at a bowl so that the mouth is over the middle of it (`action`: "eat" or "drink"), see `exact_place`.
    fn bowl_target(&self, action: &str, o: &ObjInfo, lo: f32, hi: f32) -> Option<(f32, Facing, bool)> {
        let k = self.size_ratio.max(0.1);
        let reach = |f: Facing| {
            let clip = self.pack.get(&self.clip_for(action, side(f)))?;
            Some(clip.bite.map_or(EAT_REACH, |b| b[0].abs()) * k)
        };
        self.exact_place(o.x, reach, BOWL_TOO_CLOSE, lo, hi)
    }

    /// Where to stand so that what is `reach` ahead of the pet is exactly at `x`: (place, facing, ready). From the side it is
    /// on, or from the other one where the screen ends. `ready` is false when it is too close or on the wrong side: it then
    /// walks there, away from the thing, and tries again. Nothing is done into the air: no room, no place.
    fn exact_place(&self, x: f32, reach: impl Fn(Facing) -> Option<f32>, slack: f32, lo: f32, hi: f32) -> Option<(f32, Facing, bool)> {
        let toward = |d: f32| if d > 0.0 { Facing::Right } else { Facing::Left };
        let here = if x >= self.x { 1.0f32 } else { -1.0 };
        let places: Vec<(f32, f32)> = [here, -here].into_iter().filter_map(|d| Some((x - d * reach(toward(d))?, d))).filter(|p| (lo..=hi).contains(&p.0)).collect();
        // A step more or less makes no difference, a walk backwards would.
        if let Some((place, d)) = places.iter().find(|(p, d)| (p - self.x) * d >= -slack) {
            return self.can_walk_to(place - self.x, toward(*d)).then_some((*place, toward(*d), true));
        }
        places.into_iter().find_map(|(place, d)| {
            let away = (place - d * 30.0).clamp(lo, hi);
            let way = toward(away - self.x);
            (self.can_walk_to(away - self.x, way)).then_some((away, way, false))
        })
    }

    /// The object it walks to was moved or taken away: it sits down and goes to the new place if there is one.
    /// Otherwise it would walk to the old place and eat from nothing.
    fn follow_object(&mut self) {
        if let Some((eylem, id)) = &self.obj_retry {
            if self.objects.iter().any(|o| o.id == *id && o.on_ground()) {
                let eylem = *eylem;
                self.obj_retry = None;
                self.request_action(eylem);
            }
        }
        let Some((eylem, id, x0)) = &self.obj_use else { return };
        let simdi = self.objects.iter().find(|o| o.id == *id && o.on_ground());
        if simdi.is_some_and(|o| (o.x - x0).abs() <= 4.0) {
            return;
        }
        let (eylem, id, var) = (*eylem, id.clone(), simdi.is_some());
        self.obj_use = None;
        // İçindeki obje çekildi: `settle_lift` onu yere indirir.
        self.inside = None;
        self.queue.retain(|a| !matches!(a, Step::Enter | Step::Leave | Step::Over { .. }));
        if matches!(self.state, State::Hop { .. }) || self.leaps_over() {
            self.state = State::OneShot { left_ms: 0, hold_left_ms: 0, peak: None };
        }
        let yolda = self.queue.iter().any(|a| matches!(a, Step::WalkTo { .. }));
        let yuruyor = matches!(self.state, State::Walk { .. });
        if self.scene_of(&self.clip).is_some_and(|s| s.object.is_some()) {
            self.leave_scene();
            self.asleep = false;
            return;
        }
        if self.queue.iter().any(|a| matches!(a, Step::OutOfBox(..) | Step::OnBox(_))) && self.clip.starts_with("sit_") {
            // It sat in the box: now it sits on the floor, seen from the front, with nothing left to climb out of.
            self.queue.clear();
            self.pose = Pose::Front;
            return;
        }
        self.queue.retain(|a| !matches!(a, Step::InBox(_) | Step::OnBox(_) | Step::OutOfBox(..)) && !matches!(a, Step::Play { clip, .. } if self.pack.get(clip).is_some_and(|c| c.scene.is_some())));
        let basinda = ["eat_", "drink_", "scratch_", "scratchin_"].iter().any(|k| self.clip.starts_with(k));
        if !(yolda || yuruyor || basinda) {
            return; // işi bitmiş ya da çoktan yatmış
        }
        self.queue.clear();
        self.asleep = false;
        self.pose = Pose::Side;
        self.climb_down();
        // Not another bite from a bowl that is gone: it only ends the frame that is on the screen.
        if matches!(eylem, "eat" | "drink") && basinda {
            let (frame, since) = self.player.frame_since();
            let long = self.current_clip().map_or(0, |c| c.frame_durations.get(frame as usize).copied().unwrap_or(c.frame_ms));
            if let State::OneShot { left_ms, .. } = &mut self.state {
                *left_ms = (*left_ms).min(long as i64 - since as i64).max(0);
            }
        }
        if yuruyor || basinda || self.clip.starts_with("stand_") {
            let kalk = self.clip_for("stand", side(self.facing));
            self.queue.push_back(Step::Play { clip: kalk, reverse: true, hold: false });
        }
        if yuruyor {
            // Olduğu yerde durur, adım döngüsü biter.
            self.state = State::Walk { target: self.x, tail_left_ms: None };
        }
        if var {
            self.forced = Some(eylem);
        } else {
            self.obj_retry = Some((eylem, id));
        }
    }

    /// Kedinin objelerle yaptığı işlerin olayları (ör. kabı boşalttı). Çağrılınca liste boşalır.
    pub fn take_object_events(&mut self) -> Vec<ObjEvent> {
        std::mem::take(&mut self.obj_events)
    }

    /// Her karede imleç durumunu bildirir (`None`: imleç bilinmiyor).
    pub fn feed_cursor(&mut self, info: Option<CursorInfo>) {
        let up = self.floor.map_or(0.0, |f| f.h);
        let info = info.map(|i| CursorInfo { above: i.above - up, ..i });
        if let Some(i) = info {
            if i.moved {
                self.cursor_active_ms = 1500;
            }
        }
        self.cursor = info;
    }

    /// İmlecin kedinin ilgi bölgelerinde ne kadar süredir durduğunu günceller.
    /// Bölgeden çıkan ya da uzun süre kıpırdamayan imleç sayacı sıfırlar.
    fn track_cursor(&mut self, dt: i64) {
        let (watch, swat, chase) = match (self.cursor, self.cursor_active_ms > 0) {
            (Some(c), true) => {
                let dx = (c.x - self.x).abs();
                (
                    dx <= WATCH_DX && (-WATCH_BELOW..=WATCH_ABOVE).contains(&c.above),
                    dx <= SWAT_DX && (SWAT_MIN..=SWAT_MAX).contains(&c.above),
                    (CHASE_MIN_DX..=CHASE_MAX_DX).contains(&dx)
                        && (-WATCH_BELOW..=WATCH_ABOVE).contains(&c.above),
                )
            }
            _ => (false, false, false),
        };
        self.watch_dwell_ms = if watch { self.watch_dwell_ms + dt } else { 0 };
        self.swat_dwell_ms = if swat { self.swat_dwell_ms + dt } else { 0 };
        self.chase_dwell_ms = if chase { self.chase_dwell_ms + dt } else { 0 };
    }

    /// Bu kediye gelen fare oyunu tepkilerinin toplam sayısı (test ve istatistik için).
    pub fn mouse_reactions(&self) -> u32 {
        self.reactions
    }

    /// Bekleme sırasında top oyuna çağırıyor mu? Bırakılan topa hemen, yerdeki topa seyrek koşar.
    fn ball_trigger(&mut self, dt: i64) -> bool {
        if self.ball_play == Frequency::Off || self.asleep || self.forced.is_some() || !self.ball_nearest {
            return false;
        }
        let Some(b) = self.ball else {
            return false;
        };
        if b.held || b.h > 40.0 {
            return false;
        }
        let s_for = |f: Facing| side(f);
        let face = if b.x >= self.x { Facing::Right } else { Facing::Left };
        let s = s_for(face);
        let can_walk = self.pack.has(&format!("walk_{s}")) || self.pack.has(&format!("run_{s}"));
        if !(can_walk && self.ball_clip(s).is_some() && self.pack.has(&format!("stand_{s}"))) {
            return false;
        }
        let mut go = false;
        // Yeni bırakılmış top: yavaşlayınca tek kez zar atılır.
        if !self.ball_roll_done && b.since_release_ms >= 700 && b.vx.abs() < 120.0 {
            self.ball_roll_done = true;
            let p = match self.ball_play {
                Frequency::Rare => 0.4,
                Frequency::Normal => 0.7,
                _ => 1.0,
            };
            go = self.rng.next_f32() < p;
        }
        // Yerde durgun top: bekleme süresi dolduysa ve ilgisini çektiyse.
        if !go && self.ball_cd_ms <= 0 && self.ball_rest_ms >= BALL_IDLE_MS && self.rng.next_f32() < 0.5 * dt as f32 / 1000.0 {
            go = true;
        }
        if !go {
            return false;
        }
        let base = match self.ball_play {
            Frequency::Rare => 300_000,
            Frequency::Normal => 120_000,
            _ => 45_000,
        };
        let mult = 1.6 - self.play_drive as f32 / 100.0;
        let base = (base as f32 * mult) as i64;
        self.ball_cd_ms = if self.test_mode { base / 10 } else { base };
        self.mouse_target = b.x;
        self.reactions += 1;
        self.mouse_req = Some(("ball", face));
        self.forced = Some("ball");
        // A disc is no toy for paws where there is a mouth to carry it.
        if let Some(root) = self.fetch_root().filter(|_| b.disc && self.feat_scenes) {
            self.scene_wish = Some(root);
            self.forced = Some("scene");
        }
        true
    }

    /// Bekleme sırasında imleç oyuna çağırıyor mu? Çağırıyorsa isteği kurar.
    fn mouse_trigger(&mut self, dt: i64) -> bool {
        if self.mouse_play == Frequency::Off
            || self.asleep
            || self.forced.is_some()
            || self.mouse_cd_ms > 0
        {
            return false;
        }
        let Some(c) = self.cursor else {
            return false;
        };
        let want_swat = self.swat_dwell_ms >= SWAT_DWELL_MS;
        let want_watch = self.watch_dwell_ms >= WATCH_DWELL_MS;
        let want_chase = self.chase_dwell_ms >= CHASE_DWELL_MS;
        if !want_swat && !want_watch && !want_chase {
            return false;
        }
        // Süre dolsa bile hemen değil: saniyede yaklaşık 0,5 olasılık.
        if self.rng.next_f32() >= 0.5 * dt as f32 / 1000.0 {
            return false;
        }
        let dx = c.x - self.x;
        let face = if dx >= 0.0 { Facing::Right } else { Facing::Left };
        let s = side(face);
        let can_walk = self.pack.has(&format!("walk_{s}")) || self.pack.has(&format!("run_{s}"));
        let mut cands: Vec<&'static str> = Vec::new();
        if want_swat && self.pack.has(&format!("swat_{s}")) {
            cands.push("swat");
        } else {
            if want_chase && can_walk && self.pack.has(&format!("stand_{s}")) {
                cands.push("chase");
            }
            if want_chase
                && dx.abs() >= HUNT_MIN_DX
                && self.pack.has(&format!("stalk_{s}"))
                && self.pack.has(&format!("pounce_{s}"))
                && self.pack.has(&format!("stand_{s}"))
            {
                cands.push("hunt");
            }
            if want_watch && self.pack.has(&format!("turn_{s}")) {
                cands.push("watch");
            }
        }
        if cands.is_empty() {
            return false;
        }
        // Enerjili kedi kovalamayı, sakin kedi izlemeyi daha çok seçer.
        let weight = |a: &str| -> f32 {
            match a {
                "chase" => 20.0 + self.play_energy as f32,
                "hunt" => 20.0 + (self.play_energy as f32 + self.play_drive as f32) / 2.0,
                "watch" => 20.0 + (100 - self.play_energy) as f32,
                _ => 1.0,
            }
        };
        let total: f32 = cands.iter().map(|a| weight(a)).sum();
        let mut pick = self.rng.next_f32() * total;
        let mut action = cands[0];
        for a in &cands {
            if pick < weight(a) {
                action = a;
                break;
            }
            pick -= weight(a);
        }
        let base = match self.mouse_play {
            Frequency::Rare => 300_000,
            Frequency::Normal => 120_000,
            _ => 45_000,
        };
        // Oyuncu kedi daha sık (en çok 0,6 kat bekleme), tembel kedi daha seyrek (1,6 kat).
        let mult = 1.6 - self.play_drive as f32 / 100.0;
        let base = (base as f32 * mult) as i64;
        self.mouse_cd_ms = if self.test_mode { base / 10 } else { base };
        self.watch_dwell_ms = 0;
        self.swat_dwell_ms = 0;
        self.chase_dwell_ms = 0;
        self.mouse_target = c.x;
        self.reactions += 1;
        self.mouse_req = Some((action, face));
        self.forced = Some(action);
        true
    }

    /// Test modu: eylemi hemen başlat ("walk", "run", "stretch", "yawn", "roll", "sleep").
    /// Kedi bir eylemin ortasındaysa eylem bitince başlar. Klip yoksa yok sayılır.
    /// Uyuyan kedi için "wake" okşama gibi uyandırır.
    pub fn request_action(&mut self, action: &str) {
        let a: &'static str = match action {
            "walk" => "walk",
            "run" => "run",
            "swat" => "swat",
            "bat" => "bat",
            "gaze" => "gaze",
            "watch" => "watch",
            "chase" => "chase",
            "hunt" => "hunt",
            "ball" => "ball",
            "stretch" => "stretch",
            "yawn" => "yawn",
            "roll" => "roll",
            "lick" => "lick",
            "tail" => "tail",
            "ear" => "ear",
            "shock" => "shock",
            "sleep" => "sleep",
            "warmbed" => {
                self.bed.wish = true;
                "sleep"
            }
            "fly" => "fly",
            "fire" => "fire",
            "scorch" => "scorch",
            "strafe" => "strafe",
"flap" => "flap",
            "eat" => "eat",
            "drink" => "drink",
            "scratch" => "scratch",
            "bed" => "bed",
            "box" => "box",
            "sun" => "sun",
            "pool" => "pool",
            "scene" => "scene",
            "tease" => "tease",
            "rocket" => "rocket",
            "raid" => "raid",
            "balloon" => "balloon",
            "butterfly" => "butterfly",
            "wake" => {
                self.pet_seated();
                return;
            }
            "pet" => {
                self.pet();
                return;
            }
            _ => return,
        };
        // İmlece yönelen eylem istenince hedef, imlecin şimdiki yeridir (eski hedef ekranın ucu olabilir).
        if let (Some(c), "hunt" | "chase" | "swat" | "watch") = (self.cursor, a) {
            self.mouse_target = c.x;
        }
        self.forced = Some(a);
        self.leave_halt();
        match &mut self.state {
            State::Sit { idle_left_ms, blinking, .. } if !*blinking => *idle_left_ms = 0,
            State::SideIdle { left_ms } => *left_ms = 0,
            State::Pet { left_ms } => *left_ms = 0,
            // Uyuyan kedi isteği duyunca uyanır (köprüler ters oynar).
            State::Sleeping { left_ms } => *left_ms = 0,
            _ => {}
        }
    }

    /// "Dene" düğmesi: elindeki işi (yürüyüş, yatmaya gidiş, uyku) bırakıp eylemi hemen yapar.
    /// Havadaki ya da tutulan karakterde sıraya alınır.
    pub fn dene(&mut self, action: &str) {
        if self.aloft.is_some() {
            return; // rides on somebody else
        }
        self.settle(None, Vec::new());
        self.request_action(action);
        self.heard();
    }

    /// Tüye yürüyüp pati at ya da atıl. Uyuyan ya da eylemin ortasındaki kedi şimdilik bakmaz.
    pub fn set_prey(&mut self, p: Option<(f32, f32)>) {
        self.prey = p;
    }

    /// The frame of `follow_*` for the height of the feather.
    fn look_at_prey(&mut self) {
        let up = self.prey.map_or(PREY_MID, |p| p.1) / self.size_ratio.max(0.1);
        self.player.seek(if up < PREY_LOW { 0 } else if up < PREY_MID + 15.0 { 1 } else { 2 });
    }

    /// Will the feather be low enough for a sitting hit (`bat_*`, `pin_*`) when the cat gets there?
    fn sits_to_hit(&self, dir: f32) -> bool {
        let Some((x, lift)) = self.prey else { return false };
        let s = if dir > 0.0 { "right" } else { "left" };
        let secs = 1.0 + (x - self.x).abs() / 90.0;
        self.pack.has(&self.clip_for("bat", s))
            && self.pack.has(&self.clip_for("pin", s))
            && lift - PREY_SINK * secs <= PREY_MID * self.size_ratio.max(0.1)
    }

    /// Does a paw touch something at `x`, `lift` pixels above the ground, in this very frame?
    pub fn paw_hits(&self, x: f32, lift: f32) -> bool {
        let k = self.size_ratio.max(0.1);
        let ahead = if self.facing == Facing::Right { x - self.x } else { self.x - x };
        let (ahead, up, frame) = (ahead / k, lift / k, self.frame_index());
        let old = (0.0..=55.0).contains(&ahead);
        let paw = frame == PAW_FRAME && (ahead - PAW_AHEAD).abs() <= PAW_SLACK + 6.0;
        match self.clip.split('_').next().unwrap_or("") {
            "swat" => (2..=5).contains(&frame) && old,
            "reach" => (3..=5).contains(&frame) && old,
            "ballhit" => (2..=5).contains(&frame) && old && up < 30.0,
            "bat" => paw && (20.0..=PREY_MID + 8.0).contains(&up),
            "pin" => paw && up < PREY_LOW + 4.0,
            "pounce" => (3..=6).contains(&frame) && (-10.0..=65.0).contains(&ahead) && up < 45.0,
            _ => false,
        }
    }

    pub fn bat(&mut self, x: f32) {
        if self.asleep || !matches!(self.state, State::Sit { .. } | State::SideIdle { .. }) {
            return;
        }
        self.mouse_target = x;
        self.request_action("bat");
    }

    /// Yalnız dönüp yukarı bakar (tüy başka kedinin).
    pub fn gaze(&mut self, x: f32) {
        if self.asleep || !matches!(self.state, State::Sit { .. } | State::SideIdle { .. }) {
            return;
        }
        self.mouse_target = x;
        self.request_action("gaze");
    }

    /// Diğer kedilerin yatay konumları. Yürüyüş hedefi ve adımı buna göre seçilir.
    /// Gidilen yer: yürüyorsa ya da yürüyüşü sıradaysa hedef, değilse bulunduğu yer.
    pub fn dest_x(&self) -> f32 {
        // Climbing into something: it ends up there, not where it walks to first.
        if let Some(o) = self.queue.iter().find_map(|s| if let Step::InBox(id) = s { self.objects.iter().find(|o| o.id == *id) } else { None }) {
            return o.x;
        }
        if let State::Walk { target, .. } | State::Dash { target } = self.state {
            return target;
        }
        for st in self.queue.iter() {
            match st {
                Step::Walk { target, .. } | Step::WalkTo { target, .. } => return *target,
                _ => {}
            }
        }
        self.x
    }

    pub fn set_dests(&mut self, xs: &[f32]) {
        self.dests.clear();
        self.dests.extend_from_slice(xs);
    }

    pub fn set_neighbors(&mut self, xs: &[f32]) {
        self.neighbors.clear();
        self.neighbors.extend_from_slice(xs);
    }

    /// Diğer kedilerin konumu ve uyku durumu (her karede `update_all` bildirir).
    pub fn set_buddies(&mut self, v: &[(f32, bool)]) {
        self.buddies.clear();
        self.buddies.extend_from_slice(v);
    }

    /// Komşuların eşli eylem maskeleri (`set_buddies` ile aynı sırada).
    pub fn set_buddy_masks(&mut self, v: &[u8]) {
        self.buddy_masks.clear();
        self.buddy_masks.extend_from_slice(v);
    }

    /// Bu kedinin paketinde klibi eksiksiz olan eşli eylemler (bit i = `PAIR_ACTIONS[i]`).
    pub fn pair_mask(&self) -> u8 {
        let mut m = 0u8;
        // Nobody plays with one that is walking off.
        if self.on_stage() || matches!(self.state, State::Walk { .. }) {
            return m;
        }
        for (i, (base, _)) in PAIR_ACTIONS.iter().enumerate() {
            if self.pack.has(&format!("{base}_left")) && self.pack.has(&format!("{base}_right")) {
                m |= 1 << i;
            }
        }
        m
    }

    /// Kabuk saat ve pil durumunu bildirir. Şarj takılınca kısa süre mama iştahı artar.
    pub fn environment(&self) -> Environment {
        self.env
    }

    pub fn set_environment(&mut self, env: Environment) {
        if env.charging && !self.env.charging && self.env.battery_pct.is_some() {
            self.treat_ms = 20_000;
        }
        self.env = env;
    }

    /// Özellik anahtarları: eşli eylemler (selam, yalama, oyun, yan yana oturma), bakım (yalanma, kuyruk, kulak),
    /// saat ve pil etkisi. Kapalı özellik hiç seçilmez.
    pub fn set_features(&mut self, pair: bool, care: bool, clock: bool) {
        self.feat_pair = pair;
        self.feat_care = care;
        self.feat_clock = clock;
    }

    /// Elektrik çarpması gibi ani uyanış: uyuyan kedi uyanır, bekleyen kedi hemen yeni eyleme geçer.
    pub fn shock_wake(&mut self) {
        match &mut self.state {
            State::Sit { idle_left_ms, blinking, .. } if !*blinking => *idle_left_ms = 0,
            State::SideIdle { left_ms } => *left_ms = 0,
            State::Pet { left_ms } => *left_ms = 0,
            State::Sleeping { left_ms } => *left_ms = 0,
            _ => {}
        }
    }

    /// Elektrik şoku: `shock_<yön>` klibi varsa hemen oynar (yoksa yalnız koşuşturma kalır), sonra koşuşturma başlar.
    pub fn start_shock(&mut self, zoomies_ms: i64) {
        self.forced = Some("shock");
        self.start_zoomies(zoomies_ms);
    }

    /// Çok sık dokunuldu: kedi huzursuzlanır, uzaklaşır ve bir süre okşatmaz.
    pub fn annoy(&mut self, ms: i64) {
        self.annoyed_ms = ms;
        self.stroked_ms = 0;
        if let Some((left, _)) = &mut self.halt {
            *left = 0; // goes on at once
        }
        if matches!(self.state, State::Pet { .. }) {
            self.request_action("walk");
        } else {
            self.shock_wake();
        }
    }

    /// Telefon sallandı: kısa şaşkınlık.
    pub fn startle(&mut self) {
        self.start_shock(0);
    }

    /// Kaydırma ya da benzeri bir dürtü: uyuyan kedi uyanır.
    pub fn nudge_awake(&mut self) {
        self.shock_wake();
    }

    /// Koşuşturma modu: `ms` süre boyunca koşma ve yürüme eğilimi çok yüksek, bekleme kısa.
    pub fn start_zoomies(&mut self, ms: i64) {
        self.zoomies_ms = ms;
        self.shock_wake();
    }

    /// Arada bir, koşabilen karakter kendiliğinden kısa bir hızlı tur atar. Yalnız otururken başlar.
    fn kendiliginden_tur(&mut self, dt: i64) {
        if self.tur_kalan_ms == 0 {
            self.tur_kalan_ms = self.tur_rng.range_u32(TUR_ARASI_MS.0, TUR_ARASI_MS.1) as i64;
        }
        let kosabilir = self.pack.has("run_right") && self.actions.is_enabled("run");
        if !kosabilir || self.asleep || self.force_sleep || self.flee || self.test_mode || self.alt > 0.0 || self.lift > 0.0 {
            return;
        }
        self.tur_kalan_ms = (self.tur_kalan_ms - dt).max(1);
        if self.tur_kalan_ms > 1 {
            return;
        }
        if let State::Sit { idle_left_ms, blinking: false, .. } = &mut self.state {
            *idle_left_ms = 0;
            self.tur_kalan_ms = 0;
            self.start_zoomies(TUR_SURESI_MS);
        }
    }

    /// Hızlı turda mı.
    pub fn hizli_turda(&self) -> bool {
        self.zoomies_ms > 0
    }

    /// Komşu esniyor: bir süre esneme eğilimi artar.
    pub fn notice_yawn(&mut self) {
        self.yawn_echo_ms = 9_000;
    }

    /// Joins a drawing for two: ends what it does, turns to `f`, then plays its half. How long that takes (ms).
    /// None: it is asleep, in the air or has no such clip.
    pub fn start_pair(&mut self, base: &str, f: Facing) -> Option<i64> {
        if self.asleep || self.alt > 0.0 || self.lift > 0.0 || self.on_stage() {
            return None;
        }
        let clip = format!("{base}_{}", side(f));
        if !self.pack.has(&clip) {
            return None;
        }
        self.settle(Some(f), Vec::new());
        let ms = self.bridge_ms();
        self.queue.push_back(Step::Play { clip, reverse: false, hold: false });
        self.called = false;
        self.get_going();
        Some(ms)
    }

    /// Its half of a drawing for two waits in the first picture until the other one is ready.
    fn hold_first(&mut self, ms: i64) {
        if let State::OneShot { left_ms, hold_left_ms, peak } = &mut self.state {
            (*left_ms, *hold_left_ms, *peak) = (*left_ms + ms, ms, Some(0));
        }
    }

    /// Yanına gidilecek komşu: yatan (`sleeping`) ya da uyanık en yakın kedi; duruş noktası ve bakış yönü.
    /// Kedi boyundaki yatağa ve kutuya sığmayacak kadar büyük mü.
    pub fn buyuk(&self) -> bool {
        self.cizim_olcusu().0 > BUYUK_OTURUS
    }

    /// (oturuş boyu, en geniş yatış/uyku karesinin eni), çizim pikseli.
    fn cizim_olcusu(&self) -> (u32, u32) {
        let olc = |ad: &str| {
            let Some(c) = self.pack.get(ad) else { return (0, 0) };
            let (w, h) = (c.frame_w as usize, c.frame_h as usize);
            let sayfa = w * c.frame_count as usize;
            let (mut ust, mut alt, mut sol, mut sag) = (h, 0, w, 0);
            for y in 0..h {
                for x in 0..w {
                    if c.rgba.get((y * sayfa + x) * 4 + 3).is_some_and(|a| *a > 0) {
                        (ust, alt, sol, sag) = (ust.min(y), alt.max(y + 1), sol.min(x), sag.max(x + 1));
                    }
                }
            }
            (alt.saturating_sub(ust) as u32, sag.saturating_sub(sol) as u32)
        };
        (olc("sit_breath").0, olc("sleep_right").1)
    }

    fn buddy_target(&self, sleeping: bool, lo: f32, hi: f32) -> Option<(f32, Facing)> {
        let gap = if sleeping { BUDDY_SLEEP_GAP } else { BUDDY_GAP } + self.pay;
        let b = self
            .buddies
            .iter()
            .filter(|b| b.1 == sleeping)
            .min_by(|a, b| (a.0 - self.x).abs().total_cmp(&(b.0 - self.x).abs()))?;
        let dist = (b.0 - self.x).abs();
        let dir = if b.0 >= self.x { 1.0f32 } else { -1.0 };
        let f = if dir > 0.0 { Facing::Right } else { Facing::Left };
        let t = if dist <= gap + 10.0 { self.x } else { (b.0 - dir * gap).clamp(lo, hi) };
        if (t - (b.0 - dir * gap)).abs() > 12.0 && t != self.x {
            return None;
        }
        if !self.can_walk_to(t - self.x, f) {
            return None;
        }
        Some((t, f))
    }

    /// Arkadaşça eylemler: uyanık komşunun yanına gidip yan yana oturmak, uyuyan komşunun yanına yatmak.
    fn social_options(&self, lo: f32, hi: f32) -> Vec<(&'static str, f32)> {
        let mut out = Vec::new();
        if self.buddies.is_empty() || !self.pack.has("sit_breath") {
            return out;
        }
        let near = |sl: bool, min: f32| {
            self.buddies
                .iter()
                .any(|b| b.1 == sl && (b.0 - self.x).abs() >= min && (b.0 - self.x).abs() <= BUDDY_RANGE * self.roam)
        };
        if near(false, BUDDY_GAP + 24.0) && self.buddy_target(false, lo, hi).is_some() {
            out.push(("visit", self.params.w_walk * 0.45));
        }
        // Eşli eylem: yakında uyanık, aynı klibi olan komşu varken.
        if let Some(bi) = self
            .buddies
            .iter()
            .enumerate()
            .filter(|(_, b)| !b.1 && (b.0 - self.x).abs() >= BUDDY_GAP + 24.0 && (b.0 - self.x).abs() <= BUDDY_RANGE * self.roam)
            .min_by(|a, b| (a.1 .0 - self.x).abs().total_cmp(&(b.1 .0 - self.x).abs()))
            .map(|(i, _)| i)
        {
            let theirs = self.buddy_masks.get(bi).copied().unwrap_or(0);
            let mine = self.pair_mask();
            if mine & theirs != 0 && self.buddy_target(false, lo, hi).is_some() {
                for (i, (base, mult)) in PAIR_ACTIONS.iter().enumerate() {
                    if (mine & theirs) & (1 << i) != 0 {
                        out.push((*base, self.params.w_walk * 0.3 * mult));
                    }
                }
            }
        }
        let s = side(self.facing);
        let can_lie = !self.sleep_styles(s).is_empty() && self.pack.has(&format!("lie_{s}"));
        if can_lie && self.params.w_sleep > 0.0 && self.warm_place(lo, hi).is_some() {
            out.push(("snuggle", self.params.w_sleep * 2.2));
        } else if can_lie && self.params.w_sleep > 0.0 && near(true, 0.0) && self.buddy_target(true, lo, hi).is_some() {
            out.push(("snuggle", self.params.w_sleep * 0.9));
        }
        out
    }

    /// Kedi uyku sırasında mı (yatma, uyku, kalkma dahil).
    pub fn is_asleep(&self) -> bool {
        self.asleep
    }

    /// Topa vururken oynatılacak klip: yerdeki topa özel `ballhit_*`, yoksa havaya `swat_*`.
    fn ball_clip(&self, s: &str) -> Option<String> {
        ["ballhit", "swat"]
            .iter()
            .map(|b| format!("{b}_{s}"))
            .find(|c| self.pack.has(c))
    }

    /// Topun yanında duracağı yer: topa `BALL_STOP_DIST` kala; komşu kediye çok yakınsa biraz daha geride
    /// (vuruş menzilinin içinde kalarak) durur, hiçbiri uygun değilse en geri olanı seçer.
    fn ball_stop(&self, bx: f32, dir: f32, lo: f32, hi: f32) -> f32 {
        let mut best = (bx - dir * BALL_STOP_DIST).clamp(lo, hi);
        for off in [BALL_STOP_DIST, BALL_STOP_DIST + 15.0, BALL_REACH - 5.0] {
            let t = (bx - dir * off).clamp(lo, hi);
            best = t;
            if self.clear_of(t, MIN_GAP) {
                break;
            }
        }
        best
    }

    /// Hedef konum tüm komşulardan (uyuyanlar dahil) en az `gap` uzakta mı?
    fn clear_of(&self, x: f32, gap: f32) -> bool {
        if self.insist {
            return true;
        }
        let uzak = |(i, n): (usize, &f32)| (x - n).abs() >= gap + self.pay + self.komsu_pay.get(i).copied().unwrap_or(0.0);
        self.neighbors.iter().enumerate().all(uzak) && self.dests.iter().enumerate().all(uzak)
    }

    /// Hareketsiz kalma süresi: iki zarın ortalaması, uçlara az düşer.
    fn roll_idle(&mut self) -> i64 {
        if self.zoomies_ms > 0 {
            return self.rng.range_u32(150, 500) as i64;
        }
        let (a, b) = self.params.idle_ms;
        let r1 = self.rng.range_u32(a, b);
        let r2 = self.rng.range_u32(a, b);
        ((r1 + r2) / 2) as i64
    }

    pub fn update(&mut self, dt_ms: u32, min_x: f32, max_x: f32) {
        self.roam = ((max_x - min_x).abs() / FULL_HD).clamp(1.0, 3.0);
        self.shown = (self.x, self.lift);
        let (min_x, max_x) = self.arrival(dt_ms as i64, min_x.min(max_x), min_x.max(max_x));
        self.advance(dt_ms, min_x, max_x);
        self.update_ball();
        self.calls_out();
        self.fire_catches();
        self.wet_effects();
        self.update_catch(dt_ms, min_x, max_x);
        self.update_frisbee(dt_ms, min_x, max_x);
        self.update_effects();
    }

    fn advance(&mut self, dt_ms: u32, min_x: f32, max_x: f32) {
        let dt = dt_ms as i64;
        self.now_ms += dt_ms as u64;
        self.yangin.temizle(self.now_ms);
        self.burn_cd_ms = (self.burn_cd_ms - dt).max(0);
        self.cursor_active_ms = (self.cursor_active_ms - dt_ms as i64).max(0);
        self.mouse_cd_ms = (self.mouse_cd_ms - dt_ms as i64).max(0);
        self.treat_ms = (self.treat_ms - dt_ms as i64).max(0);
        self.zoomies_ms = (self.zoomies_ms - dt_ms as i64).max(0);
        self.annoyed_ms = (self.annoyed_ms - dt_ms as i64).max(0);
        self.tease_cd_ms = (self.tease_cd_ms - dt_ms as i64).max(0);
        self.prank_cd_ms = (self.prank_cd_ms - dt_ms as i64).max(0);
        self.welcome_ms = (self.welcome_ms - dt).max(0);
        self.stroked_ms = (self.stroked_ms - dt).max(0);
        if self.chute.as_ref().is_some_and(|c| c.is_over(self.now_ms)) {
            self.chute = None;
        }
        self.old_chutes.retain(|c| !c.is_over(self.now_ms));
        self.yawn_echo_ms = (self.yawn_echo_ms - dt_ms as i64).max(0);
        self.track_cursor(dt_ms as i64);
        self.kendiliginden_tur(dt);
        self.ball_cd_ms = (self.ball_cd_ms - dt).max(0);
        self.ball_rest_ms = if self.ball.is_some_and(|b| b.resting) { self.ball_rest_ms + dt } else { 0 };
        if self.is_carried() {
            let (lo, hi) = if min_x <= max_x { (min_x, max_x) } else { (max_x, min_x) };
            self.update_carry(dt_ms, lo, hi);
            return;
        }
        self.settle_lift(dt_ms);
        // Doruk karesinde tutma: oynatıcı durur, süre geri sayılır.
        let frozen = match &self.state {
            State::OneShot {
                hold_left_ms,
                peak: Some(p),
                ..
            } => *hold_left_ms > 0 && self.player.frame() >= *p,
            State::SideIdle { .. } | State::Hop { .. } | State::Floating { .. } => true,
            State::Leap(_) => !self.clip.starts_with("fly"),
            // It keeps the pose (eating runs on and on).
            State::Waiting { .. } => self.clip.starts_with("eat"),
            State::Walk { .. } => self.halt.is_some(),
            _ => false,
        };
        if !frozen {
            self.player.tick((dt_ms as f32 * self.rush() * self.haste()).round() as u32);
        } else if self.clip.starts_with("follow_") {
            self.look_at_prey();
        }
        let (lo, hi) = if min_x <= max_x {
            (min_x, max_x)
        } else {
            (max_x, min_x)
        };
        self.x = self.x.clamp(lo, hi);

        // Kaçış (iş odağı modu): imleç yakında ve hareket halindeyse uzaklaş. Havadaki, uyuyan ya da
        // zaten kaçan karaktere dokunulmaz.
        self.flee_cd_ms = (self.flee_cd_ms - dt).max(0);
        if self.flee
            && self.flee_cd_ms == 0
            && !self.asleep
            && !self.force_sleep
            && !self.is_airborne()
            && matches!(
                self.state,
                State::Sit { .. } | State::Walk { .. } | State::SideIdle { .. } | State::OneShot { .. } | State::Pet { .. }
            )
        {
            if let Some(c) = self.cursor {
                let dx = c.x - self.x;
                if self.cursor_active_ms > 0
                    && dx.abs() < FLEE_DX
                    && (-WATCH_BELOW..=FLEE_ABOVE).contains(&c.above)
                {
                    self.start_flee(dx, lo, hi);
                    return;
                }
            }
        }

        match self.state.clone() {
            State::Sit {
                idle_left_ms,
                blink_in_ms,
                blinking,
            } => {
                let mut idle = idle_left_ms - dt;
                let mut blink_in = blink_in_ms - dt;
                let mut blinking = blinking;
                if self.force_sleep {
                    if self.can_sleep() {
                        idle = 0;
                        self.forced = Some("sleep");
                    } else {
                        idle = idle.max(1000); // uyuyamayan karakter sakin oturur
                    }
                }
                if blinking && self.player.finished() {
                    blinking = false;
                    blink_in = self.rng.range_u32(3000, 8000) as i64;
                    self.set_clip("sit_breath");
                } else if !blinking && blink_in <= 0 && self.pack.has("sit_blink") {
                    blinking = true;
                    self.set_clip("sit_blink");
                }
                if idle > 0 && !blinking && !self.force_sleep && (self.mouse_trigger(dt) || self.ball_trigger(dt)) {
                    idle = 0;
                }
                if idle <= 0 && !blinking {
                    // Diğer kedinin tam yanında durmuşsa önce biraz açıl.
                    if self.forced.is_none() && !self.clear_of(self.x, MIN_GAP - 8.0) {
                        self.forced = Some("walk");
                    }
                    self.choose_action(lo, hi, false);
                    return;
                }
                if idle < 0 {
                    idle = 0;
                }
                self.state = State::Sit {
                    idle_left_ms: idle,
                    blink_in_ms: blink_in,
                    blinking,
                };
            }
            State::Walk { target, tail_left_ms } => {
                if let Some((left, going)) = self.halt.clone() {
                    self.last_moved_ms = self.now_ms;
                    if left > dt {
                        self.halt = Some((left - dt, going));
                    } else if tail_left_ms.is_some() {
                        // It was there already and stands: the last steps are not needed.
                        self.halt = None;
                        self.next_step(lo, hi);
                    } else {
                        self.set_clip(&going);
                    }
                    return;
                }
                // Ekran daralmış olabilir: ulaşılamayan hedefe sonsuza dek yürümesin.
                let target = self.stalk_aim(target, dt).clamp(lo, hi.max(lo));
                // Ayak kaymasın: klibin ölçülen zemin hızı varsa onu kullan.
                let varsayilan = if self.clip.starts_with("stalk") { STALK_SPEED } else { self.params.walk_px_s };
                let speed = self.current_clip().and_then(|c| c.ground_speed).unwrap_or(varsayilan);
                let step = speed * self.rush() * self.size_ratio * dt as f32 / 1000.0;
                if let Some(t) = tail_left_ms {
                    // Hedefe varıldı; adım döngüsü bitene kadar aynı yönde yürü.
                    let dir = if self.facing == Facing::Left { -1.0 } else { 1.0 };
                    // Obje eylemlerinde kedi hedefte kalır: adım klibi oynar ama ilerlemez.
                    let next = if self.walk_exact { self.x } else { (self.x + step * self.haste() * dir).clamp(lo, hi) };
                    self.x = next;
                    self.last_moved_ms = self.now_ms;
                    // The legs may be quicker than the clock.
                    let t = t - (dt as f32 * self.rush() * self.haste()).round() as i64;
                    if t <= 0 {
                        self.next_step(lo, hi);
                    } else {
                        self.state = State::Walk {
                            target,
                            tail_left_ms: Some(t),
                        };
                    }
                    return;
                }
                let dist = target - self.x;
                // Obje yürüyüşünde son döngüyü hedefe tam varacak hızda bitir: yerinde adım atmasın.
                let step = if self.walk_exact {
                    let rem = self.player.cycle_remaining_ms() as f32;
                    let full = step * rem / dt.max(1) as f32;
                    if rem > dt as f32 && dist.abs() < full && dist.abs() > 0.35 * full {
                        dist.abs() * dt as f32 / rem
                    } else if self.rush() == 1.0 && dist.abs() <= 0.35 * full && rem >= 0.8 * self.player.cycle_ms() as f32 {
                        // Döngü yeni başladı (ayakta duruş karesi) ve kalan yol çok kısa: yerinde adım atmadan bitir.
                        self.x = target.clamp(lo, hi);
                        self.next_step(lo, hi);
                        return;
                    } else {
                        step
                    }
                } else {
                    step
                };
                let next = if dist.abs() <= step {
                    target.clamp(lo, hi)
                } else {
                    (self.x + step * dist.signum()).clamp(lo, hi)
                };
                // Kediler birbirinin yanından geçebilir (önde olan çizimde öne alınır); yalnız
                // duracakları nokta diğer kediden uzak seçilir (`clear_of`).
                if dist.abs() <= step {
                    // Başka kedinin üstünde duracaksa aynı yönde biraz daha yürüyüp açılır.
                    if !self.walk_exact && !self.clear_of(next, STACK_GAP) {
                        let dir = if self.facing == Facing::Left { -1.0f32 } else { 1.0 };
                        let ileri = self
                            .neighbors
                            .iter()
                            .map(|n| n + dir * MIN_GAP)
                            .filter(|c| (c - next) * dir > 0.0 && (c - next).abs() <= 130.0 && *c >= lo && *c <= hi && self.clear_of(*c, STACK_GAP))
                            .min_by(|a, b| (a - next).abs().total_cmp(&(b - next).abs()));
                        if let Some(c) = ileri {
                            self.x = next;
                            self.state = State::Walk { target: c, tail_left_ms: None };
                            return;
                        }
                    }
                    self.x = next;
                    let rem = self.player.cycle_remaining_ms() as i64;
                    if rem <= 0 {
                        self.next_step(lo, hi);
                    } else {
                        self.state = State::Walk {
                            target,
                            tail_left_ms: Some(rem),
                        };
                    }
                } else {
                    self.x = next;
                    self.last_moved_ms = self.now_ms;
                }
            }
            State::OneShot {
                left_ms,
                hold_left_ms,
                peak,
            } => {
                let kick_frame = if self.clip.starts_with("ballhit") { BALLHIT_KICK_FRAME } else { BALL_KICK_FRAME };
                if self.kick_armed
                    && (self.clip.starts_with("swat") || self.clip.starts_with("ballhit"))
                    && self.player.frame() >= kick_frame
                {
                    self.kick_armed = false;
                    if let Some(b) = self.ball {
                        let dx = b.x - self.x;
                        let dir = if self.facing == Facing::Right { 1.0 } else { -1.0 };
                        if dx.abs() <= BALL_REACH + 20.0 && !b.held {
                            self.kick_out = Some(dir * (200.0 + 2.0 * self.play_energy as f32));
                        }
                    }
                }
                if let Some(v) = self.gliding() {
                    let d = if self.facing == Facing::Left { -v } else { v };
                    self.x = (self.x + d * self.size_ratio * dt as f32 / 1000.0).clamp(lo, hi);
                    self.last_moved_ms = self.now_ms;
                }
                if self.drift_px_s != 0.0 && (3..=6).contains(&self.player.frame()) {
                    self.x = (self.x + self.drift_px_s * dt as f32 / 1000.0).clamp(lo, hi);
                    self.last_moved_ms = self.now_ms;
                }
                let dt = (dt as f32 * self.haste()).round() as i64;
                let left = left_ms - dt;
                let hold = if frozen {
                    (hold_left_ms - dt).max(0)
                } else {
                    hold_left_ms
                };
                if left <= 0 {
                    self.next_step(lo, hi);
                } else {
                    self.state = State::OneShot {
                        left_ms: left,
                        hold_left_ms: hold,
                        peak,
                    };
                }
            }
            State::SideIdle { left_ms } => {
                if self.follow_butterfly() {
                    // The jump or the swat is the next step: a new choice would throw it away.
                    return self.next_step(lo, hi);
                }
                let mut left = left_ms - dt;
                if self.force_sleep {
                    if self.can_sleep() {
                        left = 0;
                        self.forced = Some("sleep");
                    } else {
                        left = left.max(1000);
                    }
                } else if left > 0 && (self.mouse_trigger(dt) || self.ball_trigger(dt)) {
                    left = 0;
                }
                if left <= 0 {
                    self.choose_action(lo, hi, true);
                } else {
                    self.state = State::SideIdle { left_ms: left };
                }
            }
            State::Hop { v, to, into } => {
                let sn = dt_ms as f32 / 1000.0;
                let h = self.lift + v * sn - 0.5 * YERCEKIMI * sn * sn;
                let v = v - YERCEKIMI * sn;
                self.last_moved_ms = self.now_ms;
                if v <= 0.0 {
                    // Tepeyi geçti: girerken kenarın arkasına, çıkarken önüne geçer.
                    self.inside = into.clone();
                }
                if v <= 0.0 && h <= to {
                    self.lift = to;
                    self.next_step(lo, hi);
                } else {
                    self.lift = h;
                    self.state = State::Hop { v, to, into };
                }
            }
            State::Aboard => {
                self.last_moved_ms = self.now_ms;
                if self.perch.is_none() {
                    self.next_step(lo, hi);
                }
            }
            State::Floating { left_ms } => match left_ms - dt {
                left if left > 0 && self.in_pool() => self.state = State::Floating { left_ms: left },
                _ => self.next_step(lo, hi),
            },
            State::Leap(l) => self.update_leap(l, dt, lo, hi),
            State::Waiting { left_ms } => {
                // Whoever comes to it stands in front of it.
                self.state = State::Waiting { left_ms: left_ms - dt };
            }
            State::Hidden { host, from, gone } => {
                self.last_moved_ms = self.now_ms;
                self.state = State::Hidden { host, from, gone };
            }
            State::Dash { .. } | State::Slide { .. } => self.update_dash(dt, lo, hi),
            State::Ride { .. } => self.update_ride(dt, lo, hi),
            State::Daring { name, left_ms } => {
                self.last_moved_ms = self.now_ms;
                self.state = State::Daring { name, left_ms: left_ms - dt };
            }
            State::Sleeping { left_ms } => {
                let mut left = left_ms - dt;
                if left <= 0 && self.force_sleep && self.asleep {
                    left = 30_000; // uyku modunda uyanma
                }
                if left <= 0 {
                    self.next_step(lo, hi);
                } else {
                    self.state = State::Sleeping { left_ms: left };
                }
            }
            State::Rise { left_ms, total_ms, to_alt } => {
                let left = left_ms - dt;
                let p = 1.0 - (left.max(0) as f32 / total_ms.max(1) as f32);
                self.alt = to_alt * smooth(p);
                self.last_moved_ms = self.now_ms;
                if left <= 0 {
                    self.alt = to_alt;
                    self.next_step(lo, hi);
                } else {
                    self.state = State::Rise { left_ms: left, total_ms, to_alt };
                }
            }
            State::Fly { target, goal, base_alt, bob_ms, land } => {
                let target = target.clamp(lo, hi.max(lo));
                let speed = self.params.walk_px_s.max(30.0) * FLY_SPEED_MUL * self.size_ratio;
                let dist = target - self.x;
                // Hız ivmeyle artar; hedefe yaklaşırken durabileceği hızı aşmaz.
                let sn = dt as f32 / 1000.0;
                let istenen = speed.min((2.0 * FLY_ACC * 0.8 * dist.abs()).sqrt()) * dist.signum();
                self.fly_v += (istenen - self.fly_v).clamp(-FLY_ACC * sn, FLY_ACC * sn);
                let step = if self.fly_v * dist > 0.0 { self.fly_v.abs() * sn } else { 0.0 };
                // Kanat çırpışı ortasında kesilmesin: hedefe varınca döngü bitene kadar havada asılı kalır.
                let rem = self.player.cycle_remaining_ms() as f32;
                let arrived = dist.abs() <= step.max(0.5) && rem <= dt as f32;
                self.x = if dist.abs() <= step.max(0.5) {
                    self.fly_v = 0.0;
                    target.clamp(lo, hi)
                } else if self.fly_v * dist < 0.0 {
                    (self.x + self.fly_v * sn).clamp(lo, hi) // ters yöndeki hızını harcıyor
                } else {
                    (self.x + step * dist.signum()).clamp(lo, hi)
                };
                self.last_moved_ms = self.now_ms;
                // İnişe yaklaşırken alçalma yükselmeden hızlıdır.
                let rate = if land { 2.0 } else { 1.0 } * ALT_RISE_PX_S * (self.max_alt / TALL).clamp(1.0, 1.8);
                let climb = rate * dt as f32 / 1000.0;
                // Son ayakta: kalan yola göre tavan, böylece iniş klibi yere yakın başlar.
                let ceiling = if land { (target - self.x).abs() / self.size_ratio.max(0.1) * DESCENT_SLOPE } else { f32::MAX };
                let goal_now = goal.min(ceiling);
                let base = if (goal_now - base_alt).abs() <= climb { goal_now } else { base_alt + climb * (goal_now - base_alt).signum() };
                let bob = bob_ms + dt;
                // Gövde kanatla birlikte oynar: aşağı vuruş iter, kanat kalkarken gövde alçalır.
                let itis = self.wing_push() * tasima::CIRPMA_G * tasima::YERCEKIMI;
                let mut kalan = sn;
                while kalan > 0.0 {
                    let h = kalan.min(0.004);
                    kalan -= h;
                    self.bob.1 += (itis - 9.0 * self.bob.0 - 4.0 * self.bob.1) * h;
                    self.bob.0 += self.bob.1 * h;
                }
                let wobble = self.bob.0;
                let floor = if land && ceiling < 8.0 { 0.0 } else { 1.0 };
                // The flight area may shrink on the way: it sinks into the new one.
                let top = self.max_alt.max(1.0).max(self.alt - climb.max(ALT_RISE_PX_S * 3.0 * sn));
                self.alt = (base + wobble * (ceiling / 8.0).clamp(0.0, 1.0)).clamp(floor, top);
                if arrived {
                    self.next_step(lo, hi);
                } else {
                    self.state = State::Fly { target, goal, base_alt: base, bob_ms: bob, land };
                }
            }
            State::Strafe { t, pass, x0, dir, high, low, boy, mut yama } => {
                let t = t + dt;
                let r = self.size_ratio;
                let yon = side(self.facing);
                let along = r * self.squeeze;
                let dalis = gecis::DALIS_DX * along;
                let duz = gecis::HIZ * along * pass as f32 / 1000.0;
                let yol = if t < gecis::DALIS_MS {
                    let u = t as f32 / gecis::DALIS_MS as f32;
                    self.alt = high + (low - high) * smooth(u);
                    dalis * u
                } else if t < gecis::DALIS_MS + pass {
                    self.alt = low;
                    self.klip_degistir(&format!("strafe_{yon}"));
                    dalis + duz * (t - gecis::DALIS_MS) as f32 / pass as f32
                } else {
                    let u = ((t - gecis::DALIS_MS - pass) as f32 / gecis::YUKSELIS_MS as f32).min(1.0);
                    self.alt = low + (high - low) * smooth(u);
                    self.klip_degistir(&format!("strafe_{yon}"));
                    dalis + duz + gecis::YUKSELIS_DX * along * u
                };
                self.x = if let Some(h) = &mut self.hunt { h.fly(self.x, dir, t < gecis::DALIS_MS + pass, r, dt) } else { x0 + dir * yol }.clamp(lo, hi.max(lo));
                self.last_moved_ms = self.now_ms;
                if (gecis::DALIS_MS..gecis::DALIS_MS + pass).contains(&t) {
                    yama -= dt;
                    if yama <= 0 {
                        // As dense behind a quick one as behind a slow one.
                        yama += self.hunt.as_ref().map_or(gecis::YAMA_MS, |h| (20_000.0 * r / h.v.max(1.0)).clamp(80.0, 240.0) as i64);
                        let agiz = self.current_clip().and_then(|c| c.mouth.first().copied()).unwrap_or([0.0, 0.0]);
                        // Akış ağızdan ileri doğru yere iner; alev ucunun değdiği yerde tutuşur.
                        let ileri = 120.0 * boy + (self.rng.next_f32() - 0.5) * 14.0;
                        let x = self.x + (agiz[0] + dir * ileri) * r;
                        self.yangin.ekle(x, self.now_ms, dir > 0.0, &mut self.rng);
                    }
                }
                let sinks = matches!(self.queue.front(), Some(Step::Cruise { land: true, .. }));
                if sinks && t >= gecis::DALIS_MS + pass {
                    self.next_step(lo, hi);
                    self.fly_v = dir * gecis::HIZ * along;
                } else if t >= gecis::DALIS_MS + pass + gecis::YUKSELIS_MS {
                    let v = self.hunt.take().map(|h| h.v);
                    self.next_step(lo, hi);
                    self.fly_v = v.map_or(self.fly_v, |v| v * dir);
                } else {
                    self.state = State::Strafe { t, pass, x0, dir, high, low, boy, yama };
                }
            }
            State::Fall { left_ms, total_ms, from_alt } => {
                let left = left_ms - dt;
                let p = 1.0 - (left.max(0) as f32 / total_ms.max(1) as f32);
                self.alt = from_alt * (1.0 - smooth(p));
                self.last_moved_ms = self.now_ms;
                if left <= 0 {
                    self.alt = 0.0;
                    self.next_step(lo, hi);
                } else {
                    self.state = State::Fall { left_ms: left, total_ms, from_alt };
                }
            }
            State::Held | State::Dropped { .. } | State::Chute { .. } | State::Landing { .. } | State::Skid { .. } => {}
            State::Pet { left_ms } => {
                let left = left_ms - dt;
                if left <= 0 && self.inside.is_some() {
                    self.next_step(lo, hi);
                } else if left <= 0 {
                    self.go_sit();
                } else {
                    if self.player.finished() {
                        self.player.reset();
                    }
                    self.state = State::Pet { left_ms: left };
                }
            }
        }
    }

    /// Fareden uzaklaş: koşar, uçabiliyorsa çoğunlukla uçar.
    fn start_flee(&mut self, dx: f32, lo: f32, hi: f32) {
        if self.perch.is_some() {
            self.leave_perch(); // down first, then it runs
            return;
        }
        self.flee_cd_ms = FLEE_CD_MS;
        let mut dir = if dx > 0.0 {
            -1.0
        } else if dx < 0.0 {
            1.0
        } else if self.rng.next_f32() < 0.5 {
            -1.0
        } else {
            1.0
        };
        let dist = FLEE_DIST.0 + self.rng.next_f32() * (FLEE_DIST.1 - FLEE_DIST.0);
        let mut t = (self.x + dir * dist).clamp(lo, hi);
        if (t - self.x).abs() < 50.0 {
            dir = -dir; // duvara sıkıştı: imlecin öbür yanına koş
            t = (self.x + dir * dist).clamp(lo, hi);
        }
        if (t - self.x).abs() < 20.0 {
            return;
        }
        let was = self.facing;
        self.facing = if dir > 0.0 { Facing::Right } else { Facing::Left };
        let s = side(self.facing);
        let fly = self.actions.fly && self.can_fly_side(s) && self.rng.next_f32() < 0.6;
        let run = self.pack.has(&format!("run_{s}"));
        if !fly && !run && !self.pack.has(&format!("walk_{s}")) {
            return;
        }
        self.queue.clear();
        // Up on the post it comes down first, on the side it went up.
        let new = std::mem::replace(&mut self.facing, was);
        self.climb_down();
        self.facing = new;
        self.pose = Pose::Front;
        self.pending_pet = false;
        self.mouse_req = None;
        self.forced = None;
        self.kick_armed = false;
        self.drift_px_s = 0.0;
        if fly {
            let alt = (self.max_alt * (0.5 + 0.5 * self.rng.next_f32())).max(MIN_FLIGHT_ALT);
            self.queue.push_back(Step::Takeoff { to_alt: 0.0 });
            self.queue.push_back(Step::Cruise { target: t, alt, land: true });
            self.queue.push_back(Step::Land);
        } else {
            self.queue.push_back(Step::Walk { target: t, run });
        }
        self.next_step(lo, hi);
    }

    /// Flames on the ground close by: flinch, run off and groom at a safe distance, with the clips the pet has.
    /// A sleeper wakes first and reacts if the flames are still there. Fire that follows makes it move on.
    fn react_to_fire(&mut self, flames: &[f32], lo: f32, hi: f32) {
        if matches!(self.state, State::Daring { .. }) || self.prank.is_some() {
            return; // it has asked for it, and runs in its own time
        }
        // Whoever breathes fire does not mind it.
        if self.can_fire() || self.is_carried() || self.is_airborne() || self.inside().is_some() || self.is_guest() {
            return;
        }
        let gap = |x: f32| flames.iter().map(|f| (f - x).abs()).fold(f32::MAX, f32::min);
        let fleeing = match &self.state {
            State::Walk { target, .. } => Some(*target),
            _ if self.queue.iter().any(|s| matches!(s, Step::Dash { .. })) => self.queue.iter().find_map(|s| if let Step::Dash { target, .. } = s { Some(*target) } else { None }),
            _ => self.queue.iter().find_map(|s| if let Step::Walk { target, .. } = s { Some(*target) } else { None }),
        };
        if matches!(self.state, State::Dash { .. } | State::Slide { .. }) {
            // Already running as fast as it can: only the tail notices.
            if gap(self.x) < BURN_HOT && self.burn_cd_ms == 0 {
                self.burn_cd_ms = BURN_CD_MS;
                self.singe();
            }
            return;
        }
        let first = self.burn_cd_ms == 0;
        let in_danger = if first {
            gap(self.x) < BURN_NEAR
        } else {
            // Already reacted: move on only if the fire reaches the pet, or the place it is heading to.
            gap(fleeing.unwrap_or(self.x)) < BURN_HOT
        };
        if !in_danger {
            return;
        }
        if self.asleep {
            self.shock_wake();
            return;
        }
        let nearest = flames.iter().copied().min_by(|a, b| (a - self.x).abs().total_cmp(&(b - self.x).abs()));
        let Some(nearest) = nearest else { return };
        let away_dir = if self.x < nearest { -1.0 } else { 1.0 };
        let base = BURN_FLEE.0 + self.rng.next_f32() * (BURN_FLEE.1 - BURN_FLEE.0);
        // The closest safe spot, away from the nearest flame first; past the flames if cornered.
        let spots = [0.0, 120.0, 260.0, 500.0, 900.0]
            .iter()
            .flat_map(|extra| [away_dir, -away_dir].map(|d| (self.x + d * (base + extra)).clamp(lo, hi)))
            .filter(|t| (t - self.x).abs() >= 60.0);
        let target = spots
            .clone()
            .find(|t| gap(*t) >= BURN_NEAR)
            .or_else(|| spots.clone().max_by(|a, b| gap(*a).total_cmp(&gap(*b))));
        let Some(target) = target else { return };
        let to = if target > self.x { Facing::Right } else { Facing::Left };
        let away = side(to);
        if !self.pack.has(&format!("run_{away}")) && !self.pack.has(&format!("walk_{away}")) {
            return;
        }
        let run = self.pack.has(&format!("run_{away}"));
        self.burn_cd_ms = BURN_CD_MS;
        if first {
            self.singe();
        }
        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
        let mut next = Vec::new();
        // Running the right way already: keep going.
        let on = matches!(self.state, State::Walk { tail_left_ms: None, .. }) && self.facing == to && self.halt.is_none();
        if !on {
            if first {
                next.push(play(format!("shock_{away}"), false));
            }
            next.push(play(self.clip_for("stand", away), false));
        }
        let was = std::mem::replace(&mut self.facing, to);
        if self.can_dash(away) {
            next.extend(self.dash_steps(target, None));
        } else {
            next.push(Step::Walk { target, run });
            next.push(play(self.clip_for("stand", away), true));
        }
        next.push(play(self.clip_for("lick", away), false));
        self.pending_pet = false;
        // What it was asked for comes after the fright.
        let asked = if self.called { self.forced } else { None };
        self.forced = asked;
        if on {
            (self.mouse_req, self.kick_armed, self.drift_px_s, self.pose) = (None, false, 0.0, Pose::Side);
            (self.obj_use, self.obj_retry, self.called) = (None, None, false);
            self.queue = next.into();
            self.next_step(lo, hi);
            return;
        }
        self.facing = was;
        self.settle(Some(to), next);
        self.get_going();
    }

    /// The left edge of the roaming area moved (a screen came or went): every stored place moves with it,
    /// so nothing turns around or jumps.
    pub fn shift_x(&mut self, d: f32) {
        self.x += d;
        if let Some(f) = &mut self.floor {
            (f.l, f.r, f.win_l) = (f.l + d, f.r + d, f.win_l + d);
        }
        match &mut self.state {
            State::Walk { target, .. } | State::Fly { target, .. } | State::Dash { target } => *target += d,
            State::Strafe { x0, .. } => *x0 += d,
            State::Leap(l) => l.shift_x(d),
            _ => {}
        }
        self.parcels.iter_mut().for_each(|p| p.shift_x(d));
        self.voyage.iter_mut().for_each(|v| v.shift_x(d));
        for step in self.queue.iter_mut() {
            match step {
                Step::Stalk { target } | Step::Walk { target, .. } | Step::WalkTo { target, .. } | Step::Cruise { target, .. } | Step::Dash { target, .. } => *target += d,
                Step::OutOfBox(_, x) => *x += d,
                Step::Leap { x, .. } | Step::Over { x, .. } => *x += d,
                Step::Invite(inv) => inv.x += d,
                _ => {}
            }
        }
        self.mouse_target += d;
        if let Some(m) = &mut self.melt {
            m.3 .0 += d;
        }
        if let Some(p) = &mut self.prey {
            p.0 += d;
        }
        if let Some(o) = &mut self.obj_use {
            o.2 += d;
        }
        if let Some(t) = &mut self.tasima {
            t.shift_x(d);
        }
        for c in self.chute.iter_mut().chain(&mut self.old_chutes) {
            c.shift_x(d);
        }
        if let Some(a) = &mut self.aloft {
            a.0 += d;
        }
        self.sky.shift_x(d);
        for y in self.yangin.yamalar.iter_mut() {
            y.x += d;
        }
    }

    /// One game pixel is something else on the screen from now on (`k`: old by new): everybody stays where it is there.
    pub fn rescale(&mut self, k: f32) {
        if let Some(f) = &mut self.floor {
            for v in [&mut f.l, &mut f.r, &mut f.h, &mut f.room, &mut f.win_l, &mut f.win_w] {
                *v *= k;
            }
            // `shift_x` moves these along.
            let d = self.x * (k - 1.0);
            (f.l, f.r, f.win_l) = (f.l - d, f.r - d, f.win_l - d);
        }
        self.shift_x(self.x * (k - 1.0));
    }

    /// Sets a flame on the ground, as a fire pass does. For tests.
    pub fn light_fire(&mut self, x: f32) {
        self.yangin.ekle(x, self.now_ms, true, &mut self.rng);
    }

    fn go_sit(&mut self) {
        if self.round_to_sit() {
            return;
        }
        self.alt = 0.0;
        self.pose = Pose::Front;
        let idle = match std::mem::take(&mut self.called) {
            false => self.roll_idle(),
            // Called: it begins at once, or waits to be told where to go.
            true => if self.forced.is_some() { 0 } else { 1500 },
        };
        self.hurry = false;
        let blink = self.rng.range_u32(3000, 8000) as i64;
        self.state = State::Sit {
            idle_left_ms: idle,
            blink_in_ms: blink,
            blinking: false,
        };
        self.set_clip("sit_breath");
    }

    /// Yürürken diğer kediye mesafe altına girmeden bu konuma gidilebilir mi?
    /// Uyku tarzı klip adları: (yatma geçişi, uyku döngüsü). Tarz "" ise kıvrık.
    fn sleep_clips(style: &str, side: &str) -> (String, String) {
        if style.is_empty() {
            (format!("sleepin_{side}"), format!("sleep_{side}"))
        } else {
            (
                format!("sleepin_{style}_{side}"),
                format!("sleep_{style}_{side}"),
            )
        }
    }

    /// Pakette hem geçişi hem döngüsü olan uyku tarzları ("" kıvrık, "flop", "head").
    fn sleep_styles(&self, side: &str) -> Vec<&'static str> {
        ["", "flop", "head"]
            .into_iter()
            .filter(|st| {
                let (d, u) = Self::sleep_clips(st, side);
                self.pack.has(&d) && self.pack.has(&u)
            })
            .collect()
    }

    fn clip_for(&self, base: &str, side: &str) -> String {
        format!("{base}_{side}")
    }

    /// Yan oturuştan önden oturuşa döner (varsa dön klibini tersten oynatır).
    fn return_to_front(&mut self, lo: f32, hi: f32) {
        if self.pose == Pose::Side {
            let turn = self.clip_for("turn", side(self.facing));
            if self.pack.has(&turn) {
                self.queue.clear();
                self.queue.push_back(Step::Play {
                    clip: turn,
                    reverse: true,
                    hold: false,
                });
                self.pose = Pose::Front;
                self.next_step(lo, hi);
                return;
            }
        }
        self.go_sit();
    }

    /// Çıkış adımı kalmadan içeride ya da yüksekte kaldıysa (sıra kesildi, obje çekildi) yere düşer.
    fn settle_lift(&mut self, dt_ms: u32) {
        if self.lift <= 0.0 && self.inside.is_none() || self.perch.is_some() {
            return;
        }
        let duzende = matches!(self.state, State::Hop { .. } | State::Leap(_))
            || (self.inside.is_some() && self.queue.iter().any(|a| matches!(a, Step::Leave | Step::Over { into: false, .. } | Step::OnBox(_) | Step::OutOfBox(..))));
        if duzende {
            return;
        }
        self.inside = None;
        let sn = dt_ms as f32 / 1000.0;
        self.lift_v += YERCEKIMI * sn;
        self.lift -= self.lift_v * sn;
        if self.lift <= 0.0 {
            (self.lift, self.lift_v) = (0.0, 0.0);
        }
    }

    /// Sıradaki adımı başlatır; sıra bitmişse eylemi tamamlar.
    fn next_step(&mut self, lo: f32, hi: f32) {
        self.drift_px_s = 0.0;
        self.walk_exact = false;
        if !self.queue.iter().any(|s| matches!(s, Step::BallSwat | Step::BallNext { .. })) {
            self.kick_armed = false;
        }
        loop {
            if !matches!(self.queue.front(), None | Some(Step::Play { .. } | Step::Part { .. } | Step::Quick { .. } | Step::Back { .. } | Step::Face(_) | Step::Leave | Step::Over { .. } | Step::InBox(_) | Step::OutOfBox(..) | Step::Slide)) {
                self.hurry = false;
            }
            self.round_first();
            match self.queue.pop_front() {
                None => {
                    self.finish_action(lo, hi);
                    return;
                }
                Some(Step::Play { clip, reverse, hold }) => {
                    let Some(c) = self.pack.get(&clip) else {
                        continue;
                    };
                    let dur = c.total_ms() as i64;
                    let frames = c.frame_count;
                    let (hold_ms, peak) = if hold && frames >= 3 {
                        let h = self.rng.range_u32(PEAK_HOLD_MS.0, PEAK_HOLD_MS.1) as i64;
                        (h, Some(frames / 2))
                    } else {
                        (0, None)
                    };
                    self.state = State::OneShot {
                        left_ms: dur + hold_ms,
                        hold_left_ms: hold_ms,
                        peak,
                    };
                    self.set_clip_dir(&clip, reverse);
                    return;
                }
                Some(Step::Quick { clip, reverse }) => {
                    let Some(c) = self.pack.get(&clip) else { continue };
                    let fast = |ms: u32| (ms / frisbee::QUICK as u32).max(1);
                    let times: Vec<u32> = if c.frame_durations.is_empty() { vec![fast(c.frame_ms); c.frame_count as usize] } else { c.frame_durations.iter().map(|t| fast(*t)).collect() };
                    let (count, ms) = (c.frame_count, fast(c.frame_ms));
                    self.set_clip_dir(&clip, reverse);
                    self.state = State::OneShot { left_ms: times.iter().sum::<u32>() as i64, hold_left_ms: 0, peak: None };
                    self.player = Player::new(count, ms, false).with_durations(&times).reversed(reverse);
                    return;
                }
                Some(Step::Part { clip, frames, reverse }) => {
                    let Some(c) = self.pack.get(&clip) else { continue };
                    let frames = frames.clamp(1, c.frame_count);
                    let left_ms = c.first_ms(frames) as i64;
                    self.state = State::OneShot { left_ms, hold_left_ms: 0, peak: None };
                    self.set_clip_dir(&clip, reverse);
                    if reverse {
                        self.player.seek(frames - 1);
                    }
                    return;
                }
                Some(Step::From { clip, frame, x }) => {
                    let Some(c) = self.pack.get(&clip) else { continue };
                    let left_ms = c.total_ms().saturating_sub(c.first_ms(frame)) as i64;
                    self.state = State::OneShot { left_ms, hold_left_ms: 0, peak: None };
                    self.x = x;
                    self.set_clip(&clip);
                    self.player.seek(frame);
                    return;
                }
                Some(Step::Back { clip, frames }) => {
                    let Some(c) = self.pack.get(&clip) else { continue };
                    let frames = frames.clamp(1, c.frame_count);
                    let slow = (c.first_ms(frames) as f32 / settle::back_ms(frames) as f32).max(1.0);
                    let times: Vec<u32> = (0..c.frame_count).map(|f| ((c.first_ms(f + 1) - c.first_ms(f)) as f32 / slow).max(1.0) as u32).collect();
                    let count = c.frame_count;
                    self.set_clip_dir(&clip, true);
                    self.player = Player::new(count, 1, false).with_durations(&times).reversed(true);
                    self.player.seek(frames - 1);
                    self.state = State::OneShot { left_ms: times[..frames as usize].iter().sum::<u32>() as i64, hold_left_ms: 0, peak: None };
                    return;
                }
                Some(Step::Invite(inv)) => {
                    self.start_waiting(inv);
                    return;
                }
                Some(Step::Follow { ms }) => {
                    let clip = self.clip_for("follow", side(self.facing));
                    self.state = State::SideIdle { left_ms: ms };
                    self.set_clip(&clip);
                    self.look_at_prey();
                    return;
                }
                Some(Step::Face(f)) => self.facing = f,
                Some(Step::Fetch) => self.fetch_next(lo, hi),
                Some(Step::Ready { ms }) => {
                    let clip = self.clip_for("stand", side(self.facing));
                    let Some(total) = self.pack.get(&clip).map(|c| c.total_ms()) else { continue };
                    self.state = State::Sleeping { left_ms: ms };
                    self.set_clip(&clip);
                    self.player.tick(total);
                    return;
                }
                Some(Step::Fire) => self.fire_rocket(),
                Some(Step::WaitOut { home, ms }) => {
                    (self.x, self.leaving, self.arriving) = (home, false, Some(ms));
                    self.queue.clear();
                    self.pose = Pose::Front;
                    self.state = State::Sit { idle_left_ms: ms, blink_in_ms: 3000, blinking: false };
                    self.set_clip("sit_breath");
                    return;
                }
                Some(Step::Shake { ms }) => {
                    self.shakes_until = self.now_ms + ms as u64;
                    self.noise = Some(react::Noise::Splash { x: self.x, reach: 90.0 * self.size_ratio.max(0.3) });
                    self.queue.push_front(Step::Ready { ms });
                }
                Some(Step::Tube) => self.bring_tube(),
                Some(Step::Button) => self.push_button(lo, hi),
                Some(Step::LeapOff) => {
                    self.leap_off();
                    return;
                }
                Some(Step::Dash { target, leave }) => {
                    self.start_dash(target, leave);
                    return;
                }
                Some(Step::Around) => self.go_around(lo, hi),
                Some(Step::Slide) => {
                    self.start_slide();
                    return;
                }
                Some(Step::Dare(name)) => {
                    self.start_daring(name);
                    return;
                }
                Some(Step::Float { ms }) => {
                    self.state = State::Floating { left_ms: ms };
                    return;
                }
                Some(Step::Splash) => self.shake_off(),
                Some(Step::Lift { up }) => self.lift = up,
                Some(Step::Out { ahead }) => {
                    let to = (self.x + ahead).clamp(lo, hi);
                    let steps = self.leap_steps(self.facing, to, 0.0, None);
                    steps.into_iter().rev().for_each(|s| self.queue.push_front(s));
                    self.queue.push_front(Step::Play { clip: self.clip_for("stand", side(self.facing)), reverse: false, hold: false });
                    self.queue.push_front(Step::Play { clip: self.clip_for("turn", side(self.facing)), reverse: false, hold: false });
                }
                Some(Step::Douse) => self.throw_water(),
                Some(Step::Unbox) => self.unboxed = true,
                Some(Step::Leap { x, lift, perch }) => {
                    self.start_leap(x, lift, perch);
                    return;
                }
                Some(Step::Over { x, into }) => {
                    if !self.start_over(x, into) {
                        continue;
                    }
                    return;
                }
                Some(Step::Vanish { host, from }) => {
                    self.state = State::Hidden { host, from, gone: false };
                    return;
                }
                Some(Step::InBox(id)) => {
                    if !self.put_in_box(&id, true) {
                        self.queue.clear();
                    }
                    self.pose = Pose::Front;
                }
                Some(Step::OnBox(id)) => {
                    if !self.put_in_box(&id, false) {
                        self.queue.clear();
                    }
                }
                Some(Step::OutOfBox(id, at)) => {
                    if self.put_in_box(&id, false) {
                        self.x = at;
                    }
                    self.pose = Pose::Side;
                    self.obj_use = None;
                }
                Some(Step::Pair { base }) => {
                    // Yanımda uyanık, aynı klibi olan komşu yoksa adımı atla.
                    let ok = self.buddies.iter().enumerate().any(|(i, b)| {
                        let bit = PAIR_ACTIONS.iter().position(|p| p.0 == base).unwrap_or(0);
                        !b.1
                            && (20.0..=PAIR_GAP + 40.0).contains(&(b.0 - self.x).abs())
                            && self.buddy_masks.get(i).copied().unwrap_or(0) & (1 << bit) != 0
                    });
                    let f = self.facing;
                    // Komşu bakış yönümün tarafındaysa o tarafa bak.
                    let toward = self
                        .buddies
                        .iter()
                        .filter(|b| !b.1)
                        .min_by(|a, b| (a.0 - self.x).abs().total_cmp(&(b.0 - self.x).abs()))
                        .map(|b| if b.0 >= self.x { Facing::Right } else { Facing::Left })
                        .unwrap_or(f);
                    let clip = format!("{base}_{}", side(toward));
                    let Some(c) = self.pack.get(&clip) else {
                        continue;
                    };
                    if !ok {
                        continue;
                    }
                    if side(toward) != side(f) {
                        // The friend is behind it: it turns round first.
                        let play = |clip: String, reverse: bool| Step::Play { clip, reverse, hold: false };
                        for s in [Step::Pair { base }, play(self.clip_for("turn", side(toward)), false), Step::Face(toward), play(self.clip_for("turn", side(f)), true)] {
                            self.queue.push_front(s);
                        }
                        continue;
                    }
                    let dur = c.total_ms() as i64;
                    self.facing = toward;
                    self.pose = Pose::Side;
                    self.state = State::OneShot { left_ms: dur, hold_left_ms: 0, peak: None };
                    self.set_clip_dir(&clip, false);
                    self.pair_out = Some(base);
                    return;
                }
                Some(Step::Watch { ms }) => {
                    // Dönüş klibinin son karesinde (yan oturuş) donarak imlece bakar.
                    let clip = self.clip_for("turn", side(self.facing));
                    if let Some(c) = self.pack.get(&clip) {
                        let total = c.total_ms() as u32;
                        self.state = State::SideIdle { left_ms: ms };
                        self.set_clip(&clip);
                        self.player.tick(total);
                        return;
                    }
                }
                Some(Step::SwatIfNear) => {
                    let clip = self.clip_for("swat", side(self.facing));
                    let near = self.cursor.is_some_and(|c| {
                        let dx = c.x - self.x;
                        dx.abs() <= SWAT_DX + 25.0
                            && (SWAT_MIN - 10.0..=SWAT_MAX + 25.0).contains(&c.above)
                            && (dx.abs() < 12.0 || (dx >= 0.0) == (self.facing == Facing::Right))
                    });
                    if near && self.pack.has(&clip) {
                        self.queue.push_front(Step::Play {
                            clip,
                            reverse: false,
                            hold: false,
                        });
                    }
                }
                Some(Step::Consume { id }) => {
                    self.obj_events.push(ObjEvent::Consumed(id));
                }
                Some(Step::Strike) => {
                    let Some((px, lift)) = self.prey else { continue };
                    let onde = if self.facing == Facing::Right { px - self.x } else { self.x - px };
                    let k = self.size_ratio.max(0.1);
                    if !(-10.0..=(PAW_AHEAD + PAW_SLACK).max(70.0 / k)).contains(&(onde / k)) {
                        continue;
                    }
                    let s = side(self.facing);
                    // The two sitting hits only when the feather is where their paw lands, else the older clips.
                    let paw = (onde / k - PAW_AHEAD).abs() <= PAW_SLACK;
                    let dene: &[&str] = match lift / k {
                        l if l < PREY_LOW && paw => &["pin", "ballhit", "swat"],
                        l if l < PREY_LOW => &["ballhit", "swat"],
                        l if l <= PREY_MID && paw => &["bat", "reach", "swat"],
                        _ => &["reach", "swat"],
                    };
                    let Some(clip) = dene.iter().map(|b| self.clip_for(b, s)).find(|c| self.pack.has(c)) else { continue };
                    // `pin` starts half risen: through the first frames of standing up, and back the same way.
                    let half = clip.starts_with("pin").then(|| self.clip_for("stand", s)).filter(|c| self.pack.has(c));
                    if let Some(stand) = &half {
                        self.queue.push_front(Step::Part { clip: stand.clone(), frames: 2, reverse: true });
                    }
                    self.queue.push_front(Step::Play { clip, reverse: false, hold: false });
                    if let Some(clip) = half {
                        self.queue.push_front(Step::Part { clip, frames: 2, reverse: false });
                    }
                }
                Some(Step::WalkTo { target, .. }) if (target - self.x).abs() < 1.5 => continue,
                Some(Step::Walk { target, .. }) if (target - self.x).abs() < 1.5 => continue,
                Some(Step::WalkTo { target, run }) => {
                    let clip = format!("{}_{}", if run { "run" } else { "walk" }, side(self.facing));
                    if !self.pack.has(&clip) {
                        continue;
                    }
                    self.state = State::Walk { target, tail_left_ms: None };
                    self.set_clip(&clip);
                    self.walk_exact = true;
                    return;
                }
                Some(Step::Leave) if self.way_out(lo, hi) => {}
                Some(gec @ (Step::Enter | Step::Leave)) => {
                    let giris = self
                        .obj_use
                        .as_ref()
                        .and_then(|u| self.objects.iter().find(|o| o.id == u.1))
                        .and_then(|o| o.giris.map(|g| (o.id.clone(), g)));
                    let Some((id, (kenar, taban))) = giris else { continue };
                    let gir = matches!(gec, Step::Enter);
                    let (to, into) = if gir { (taban, Some(id)) } else { (0.0, None) };
                    let v = (2.0 * YERCEKIMI * (kenar + HOP_PAY - self.lift).max(1.0)).sqrt();
                    self.state = State::Hop { v, to, into };
                    return;
                }
                Some(Step::Sleep { clip, ms }) => {
                    if !self.pack.has(&clip) {
                        continue;
                    }
                    self.state = State::Sleeping { left_ms: ms };
                    self.set_clip(&clip);
                    return;
                }
                Some(Step::BallSwat) => {
                    let Some(clip) = self.ball_clip(side(self.facing)) else { continue };
                    let near = self.ball.is_some_and(|b| {
                        let dx = b.x - self.x;
                        dx.abs() <= BALL_REACH
                            && b.h <= 40.0
                            && !b.held
                            && (dx.abs() < 12.0 || (dx >= 0.0) == (self.facing == Facing::Right))
                    });
                    if near && self.pack.has(&clip) {
                        self.kick_armed = true;
                        self.queue.push_front(Step::Play { clip, reverse: false, hold: false });
                    }
                }
                Some(Step::BallNext { left }) => {
                    let Some(b) = self.ball else { continue };
                    if left == 0 || b.held {
                        continue;
                    }
                    let dx = b.x - self.x;
                    let ahead = (dx >= 0.0) == (self.facing == Facing::Right);
                    if dx.abs() > 420.0 || (!ahead && dx.abs() > 30.0) {
                        continue;
                    }
                    let dir = if self.facing == Facing::Right { 1.0 } else { -1.0 };
                    let t = if dx.abs() <= BALL_STOP_DIST + 25.0 { self.x } else { self.ball_stop(b.x, dir, lo, hi) };
                    let s = side(self.facing);
                    let run = (t - self.x).abs() > CHASE_RUN_DIST && self.pack.has(&format!("run_{s}"));
                    let stand = self.clip_for("stand", s);
                    if !self.pack.has(&stand) {
                        continue;
                    }
                    let seq = [
                        Step::Play { clip: stand.clone(), reverse: false, hold: false },
                        Step::Walk { target: t, run },
                        Step::Play { clip: stand, reverse: true, hold: false },
                        Step::BallSwat,
                        Step::BallNext { left: left - 1 },
                    ];
                    for st in seq.into_iter().rev() {
                        self.queue.push_front(st);
                    }
                }
                Some(Step::Stalk { target }) => {
                    let clip = self.clip_for("stalk", side(self.facing));
                    if !self.pack.has(&clip) {
                        continue;
                    }
                    self.state = State::Walk { target, tail_left_ms: None };
                    self.set_clip(&clip);
                    self.stalk_ms = STALK_MS;
                    return;
                }
                Some(Step::Pounce { dir }) => {
                    // A butterfly up in the air is worth the high jump.
                    let high = self.bfly.clone().and_then(|id| self.objects.iter().find(|o| o.id == id).map(|o| (id, o.x - self.x, o.lift)));
                    if let Some((id, dx, lift)) = high {
                        let after = std::mem::take(&mut self.queue);
                        if dx * dir > 0.0 && self.jump_at(&id, dx, lift) {
                            // It lands sitting: no sitting down after this one.
                            self.bfly_swatted = true;
                            continue;
                        }
                        self.queue = after;
                    }
                    let clip = self.clip_for("pounce", side(self.facing));
                    let Some(c) = self.pack.get(&clip) else {
                        continue;
                    };
                    let dur = c.total_ms() as i64;
                    let jump_ms = (4 * c.frame_ms) as f32;
                    if let Some(id) = self.bfly.take() {
                        self.obj_events.push(ObjEvent::Startle(id, self.x as i32));
                    }
                    self.drift_px_s = dir * POUNCE_DRIFT_PX * 1000.0 / jump_ms;
                    self.state = State::OneShot { left_ms: dur, hold_left_ms: 0, peak: None };
                    self.set_clip_dir(&clip, false);
                    return;
                }
                Some(Step::Takeoff { to_alt }) => {
                    let clip = self.clip_for("takeoff", side(self.facing));
                    let Some(c) = self.pack.get(&clip) else { continue };
                    let dur = c.total_ms() as i64;
                    self.fly_v = 0.0;
                    self.bob = (0.0, 0.0);
                    self.state = State::Rise { left_ms: dur, total_ms: dur, to_alt };
                    self.set_clip(&clip);
                    return;
                }
                Some(Step::Ride) => {
                    self.start_ride(lo, hi);
                    return;
                }
                Some(Step::FlyDown) => self.fly_down(lo, hi),
                Some(Step::Cruise { target, alt, land }) => {
                    self.facing = if target >= self.x { Facing::Right } else { Facing::Left };
                    let clip = self.clip_for("fly", side(self.facing));
                    if !self.pack.has(&clip) {
                        continue;
                    }
                    self.state = State::Fly { target, goal: alt, base_alt: self.alt, bob_ms: 0, land };
                    self.set_clip(&clip);
                    return;
                }
                Some(Step::Strafe { dir, pass, low, boy }) => {
                    self.facing = if dir > 0.0 { Facing::Right } else { Facing::Left };
                    let clip = format!("dive_{}", side(self.facing));
                    let high = self.alt.max(low);
                    self.state = State::Strafe { t: 0, pass, x0: self.x, dir, high, low, boy, yama: 0 };
                    self.set_clip(&clip);
                    return;
                }
                Some(Step::Land) => {
                    let clip = self.clip_for("land", side(self.facing));
                    let Some(c) = self.pack.get(&clip) else {
                        self.alt = 0.0;
                        continue;
                    };
                    let dur = c.total_ms() as i64;
                    self.state = State::Fall { left_ms: dur, total_ms: dur, from_alt: self.alt };
                    self.set_clip(&clip);
                    return;
                }
                Some(Step::Walk { target, run }) => {
                    let clip = format!("{}_{}", if run { "run" } else { "walk" }, side(self.facing));
                    if !self.pack.has(&clip) {
                        continue;
                    }
                    self.state = State::Walk {
                        target,
                        tail_left_ms: None,
                    };
                    self.set_clip(&clip);
                    let _ = (lo, hi);
                    return;
                }
            }
        }
    }

    /// Eylem bitti: yan oturuştaysa ya kısa bekler ya da önden oturuşa döner.
    fn finish_action(&mut self, lo: f32, hi: f32) {
        self.asleep = false;
        self.bed.warm = false;
        self.alt = 0.0;
        if self.pending_pet {
            if self.pose == Pose::Side && self.pack.has(&self.clip_for("turn", side(self.facing))) {
                self.return_to_front(lo, hi);
                return;
            }
            self.pending_pet = false;
            self.pet_now();
            return;
        }
        if self.pose == Pose::Side && self.forced.is_none() && self.called {
            self.return_to_front(lo, hi);
            return;
        }
        if self.pose == Pose::Side && self.forced.is_some() {
            // İstenen eylem varsa önden oturuşa dönmeden yan oturuştan başla.
            self.choose_action(lo, hi, true);
            return;
        }
        if self.pose == Pose::Side {
            let yawn = self.clip_for("yawn", side(self.facing));
            if self.pack.has(&yawn) && self.rng.next_f32() < 0.5 {
                let wait = self.rng.range_u32(1000, 3000) as i64;
                self.state = State::SideIdle { left_ms: wait };
                self.set_clip(&yawn);
                self.player.reset();
                return;
            }
            self.return_to_front(lo, hi);
        } else {
            self.go_sit();
        }
    }

    /// Objeye bakış yönü (neredeyse üstündeyse mevcut yön).
    fn obj_face(&self, ox: f32) -> Facing {
        if (ox - self.x).abs() < 6.0 {
            if self.facing == Facing::Left { Facing::Left } else { Facing::Right }
        } else if ox > self.x {
            Facing::Right
        } else {
            Facing::Left
        }
    }

    /// `ox`'e yürümek gerekiyorsa o yönde yürüme klibi var mı.
    fn can_walk_to(&self, from_to: f32, f: Facing) -> bool {
        from_to.abs() < 1.0 || self.pack.has(&format!("walk_{}", side(f)))
    }

    /// Zeminde (ve `fill0` ise dolu) en yakın `role` objesi.
    fn nearest_obj(&self, role: Role, fill0: bool) -> Option<&ObjInfo> {
        self.objects
            .iter()
            .filter(|o| o.role == role && o.on_ground() && !(role == Role::Scratch && o.fill != 0) && (!fill0 || (o.fill == 0 && !o.bekle)))
            .min_by(|a, b| (a.x - self.x).abs().total_cmp(&(b.x - self.x).abs()))
    }

    /// Kap ve direk için duruş noktası: obje yüzü `reach` kadar önde. Kedi menzilin içindeyse yerinde kalır
    /// (geri geri yürümez). Aralığa kıstırılır; obje aralığın çok dışındaysa `None`.
    fn reach_target(&self, o: &ObjInfo, reach: f32, lo: f32, hi: f32) -> Option<(f32, Facing)> {
        let dir = if o.x >= self.x { 1.0f32 } else { -1.0 };
        let ideal = o.x - dir * reach;
        let ideal = if (ideal - self.x) * dir < -2.0 { self.x } else { ideal };
        let t = ideal.clamp(lo, hi);
        if (t - ideal).abs() > OBJ_RANGE_SLACK {
            return None;
        }
        let t = if (t - self.x) * dir < -2.0 { self.x } else { t };
        let f = if dir > 0.0 { Facing::Right } else { Facing::Left };
        if !self.can_walk_to(t - self.x, f) {
            return None;
        }
        Some((t, f))
    }

    /// Yatak ya da güneş lekesine gidip yatılabilir mi (yürüyüş aralığında, klipler tamam).
    fn lie_target(&self, role: Role, lo: f32, hi: f32) -> Option<&ObjInfo> {
        if role == Role::Bed && self.buyuk() {
            return None;
        }
        let o = self.nearest_obj(role, false)?;
        if o.x < lo || o.x > hi {
            return None;
        }
        // Yatak ya da leke başka kedi tarafından doluysa üst üste yatma (yanına yatmak ayrı eylem).
        if !self.insist && self.buddies.iter().any(|b| b.1 && (b.0 - o.x).abs() < 60.0) {
            return None;
        }
        let f = self.obj_face(o.x);
        let s = side(f);
        // Yatağa yalnız kıvrık uyku sığar; o klibi olmayan karakter yatağı kullanmaz.
        let styles = self.sleep_styles(s);
        let ok = (if role == Role::Bed { styles.contains(&"") } else { !styles.is_empty() })
            && self.pack.has(&format!("lie_{s}"))
            && self.can_walk_to(o.x - self.x, f);
        ok.then_some(o)
    }

    /// İzlerken gözü kelebekte: öteki yana geçince döner, yanına alçalırsa bir pati savurur.
    /// `true`: pati savurmaya geçti.
    fn follow_butterfly(&mut self) -> bool {
        let Some(id) = self.bfly.clone() else { return false };
        let Some((bx, lift)) = self.objects.iter().find(|o| o.id == id).map(|o| (o.x, o.lift)) else {
            self.bfly = None;
            return false;
        };
        self.mouse_target = bx;
        let dx = bx - self.x;
        let toward = if dx >= 0.0 { Facing::Right } else { Facing::Left };
        if toward != self.facing && dx.abs() > 30.0 * self.size_ratio.clamp(0.1, 1.0) {
            let (old, new) = (self.clip_for("turn", side(self.facing)), self.clip_for("turn", side(toward)));
            if let (true, State::SideIdle { left_ms }) = (self.pack.has(&new), &self.state) {
                // Over the front to the other side, and on with watching.
                let ms = (*left_ms).max(1000);
                for s in [Step::Watch { ms }, Step::Quick { clip: new, reverse: false }, Step::Face(toward), Step::Quick { clip: old, reverse: true }] {
                    self.queue.push_front(s);
                }
                return true;
            }
        }
        if !self.bfly_swatted && toward == self.facing && self.jump_at(&id, dx, lift) {
            self.bfly_swatted = true;
            return true;
        }
        let swat = self.clip_for("swat", side(self.facing));
        // Small paws reach less far.
        let reach = self.size_ratio.clamp(0.1, 1.0);
        if !self.bfly_swatted && toward == self.facing && dx.abs() < (SWAT_DX + 20.0) * reach && lift < 55.0 * reach && self.pack.has(&swat) {
            self.bfly_swatted = true;
            self.obj_events.push(ObjEvent::Startle(id, self.x as i32));
            self.queue.push_front(Step::Watch { ms: 3000 });
            self.queue.push_front(Step::Play { clip: swat, reverse: false, hold: false });
            return true;
        }
        false
    }

    /// Kelebek ve ona ne yapılabileceği: (kelebek x, izleyebilir, avlanabilir).
    fn butterfly_info(&self) -> Option<(String, f32, bool, bool)> {
        let b = self
            .objects
            .iter()
            // Tüy her uzaklıktan ilgi çeker ve kelebeğin önüne geçer.
            // "Kelebeği izle" denince uzaktakine de bakar.
            .filter(|o| o.role == Role::Butterfly && ((o.x - self.x).abs() < BUTTERFLY_DX * self.roam || self.insist || self.forced == Some("butterfly")))
            .min_by_key(|o| (o.x - self.x).abs() as i32)?;
        let f = self.obj_face(b.x);
        let s = side(f);
        let watch = self.pack.has(&format!("turn_{s}"));
        let hunt = (b.x - self.x).abs() >= HUNT_MIN_DX
            && self.pack.has(&format!("stalk_{s}"))
            && self.pack.has(&format!("pounce_{s}"))
            && self.pack.has(&format!("stand_{s}"));
        (watch || hunt).then_some((b.id.clone(), b.x, watch, hunt))
    }

    /// Objeyle ilgili eylem seçenekleri ve ağırlıkları (obje yoksa boş).
    fn object_options(&self, lo: f32, hi: f32) -> Vec<(&'static str, f32)> {
        let mut out: Vec<(&'static str, f32)> = Vec::new();
        if self.objects.is_empty() {
            return out;
        }
        let forced = self.forced;
        // Zorlanan eylemin ağırlığı sıfır olamaz (seçilebilsin).
        let wt = |name: &'static str, w: f32| if forced == Some(name) { w.max(1.0) } else { w };
        let w_walk = self.params.w_walk;
        let w_sleep = self.params.w_sleep;
        for (name, role, mult, clip) in [("eat", Role::Food, 0.5, "eat"), ("drink", Role::Water, 0.4, "drink"), ("scratch", Role::Scratch, 0.35, "scratch")] {
            let Some(o) = self.nearest_obj(role, role != Role::Scratch) else { continue };
            let plan = if role == Role::Scratch {
                self.scratch_target(o, lo, hi).map(|(t, f, _)| (t, f))
            } else {
                self.bowl_target(clip, o, lo, hi).map(|(t, f, _)| (t, f))
            };
            let Some((_, f)) = plan else { continue };
            if self.pack.has(&format!("{clip}_{}", side(f))) {
                out.push((name, wt(name, w_walk * mult)));
            }
        }
        if let Some(o) = self.nearest_obj(Role::Box, false) {
            if (!self.buyuk() || self.pack.has("boxpeek")) && self.pack.has("sit_breath") && self.box_way(o, lo, hi).is_some() {
                out.push(("box", wt("box", w_walk * 0.3)));
            }
        }
        if forced == Some("scorch") && self.scorch_place(lo, hi).is_some() {
            out.push(("scorch", 1.0));
        }
        if self.pool_target(lo, hi).is_some() {
            out.push(("pool", wt("pool", w_walk * 0.5)));
        }
        for (name, role, mult) in [("bed", Role::Bed, 1.5), ("sun", Role::Sun, 0.8)] {
            if self.lie_target(role, lo, hi).is_some() && (w_sleep > 0.0 || forced == Some(name)) {
                out.push((name, wt(name, w_sleep * mult)));
            }
        }
        if self.butterfly_info().is_some() {
            out.push(("butterfly", wt("butterfly", w_walk * 0.8)));
        }
        out
    }

    /// A long way on a wide screen is run.
    fn is_far(&self, to: f32) -> bool {
        let s = if to < self.x { "left" } else { "right" };
        self.roam > 1.0 && (to - self.x).abs() > LONG_WAY && self.pack.has(&format!("run_{s}"))
    }

    /// Mostly a stroll of the usual length, on a wide screen now and then a longer one.
    fn farther(&mut self) -> f32 {
        if self.roam <= 1.0 { 1.0 } else { 1.0 + (self.roam - 1.0) * self.rng.next_f32() }
    }

    /// Bakış yönünü değiştirir; yan oturuştaysa önce dönüş klibini tersten oynatacak adımı ekler.
    fn turn_to(&mut self, f: Facing, steps: &mut Vec<Step>) {
        if f == self.facing {
            return;
        }
        if self.pose == Pose::Side {
            let old = self.clip_for("turn", side(self.facing));
            if self.pack.has(&old) {
                steps.push(Step::Play { clip: old, reverse: true, hold: false });
                self.pose = Pose::Front;
            }
        }
        self.facing = f;
    }

    /// It sits sideways and is about to fly the other way: it turns round first.
    fn face_for_takeoff(&mut self, f: Facing, steps: &mut Vec<Step>) {
        if f != self.facing {
            self.turn_to(f, steps);
            steps.push(Step::Play { clip: self.clip_for("turn", side(f)), reverse: false, hold: false });
            self.pose = Pose::Side;
        }
    }

    /// `side_only`: yan oturuştan devam, yalnızca bakılan yöne eylem seç.
    fn choose_action(&mut self, lo: f32, hi: f32, side_only: bool) {
        self.plan_action(lo, hi, side_only);
        self.insist = false;
    }

    /// The freest place to walk to when chance found none: it was asked to go, so it goes. At least 40 px away.
    fn freest_place(&self, lo: f32, hi: f32, only: Option<Facing>) -> Option<f32> {
        let room = |t: f32| self.neighbors.iter().chain(&self.dests).map(|n| (t - n).abs()).fold(MIN_GAP, f32::min);
        let ok = |t: &f32| (t - self.x).abs() >= 40.0 && only.is_none_or(|f| (*t > self.x) == (f == Facing::Right));
        (0..=((hi - lo) / 10.0).max(0.0) as i32)
            .map(|i| lo + 10.0 * i as f32)
            .filter(ok)
            // Room first, then the shorter way.
            .max_by(|a, b| (room(*a), -(a - self.x).abs()).partial_cmp(&(room(*b), -(b - self.x).abs())).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// Nothing comes of what it wanted: it still sits as it did before.
    fn think_better(&mut self, (facing, pose): (Facing, Pose), lo: f32, hi: f32) {
        (self.facing, self.pose) = (facing, pose);
        self.return_to_front(lo, hi);
    }

    fn plan_action(&mut self, lo: f32, hi: f32, side_only: bool) {
        self.summoned = false; // from here on it is its own idea again
        (self.called, self.hurry) = (false, false);
        let was = (self.facing, self.pose);
        let mut steps: Vec<Step> = Vec::new();
        // Fare oyunu: önce imlecin yönüne dön (yan oturuştan ters yöne ise önden oturuşa).
        if let Some((_, f)) = self.mouse_req.take() {
            if f != self.facing {
                if self.pose == Pose::Side {
                    let old = self.clip_for("turn", side(self.facing));
                    if self.pack.has(&old) {
                        steps.push(Step::Play {
                            clip: old,
                            reverse: true,
                            hold: false,
                        });
                        self.pose = Pose::Front;
                    }
                }
                self.facing = f;
            }
        }
        let s = side(self.facing);
        let walk_ok = hi - lo > 24.0
            && if side_only {
                self.pack.has(&format!("walk_{s}"))
            } else {
                self.pack.has("walk_right") || self.pack.has("walk_left")
            };
        // (eylem, ağırlık). Klibi olmayan eylem hiç girmez; kapalı eylem yalnız test isteğiyle seçilir.
        let mut options: Vec<(&'static str, f32)> = Vec::new();
        if walk_ok {
            options.push(("walk", self.params.w_walk));
        }
        let run_ok = hi - lo > 60.0
            && if side_only {
                self.pack.has(&format!("run_{s}"))
            } else {
                self.pack.has("run_right") || self.pack.has("run_left")
            };
        if run_ok && self.params.w_run > 0.0 {
            options.push(("run", self.params.w_run));
        }
        for (base, w) in [
            ("stretch", self.params.w_stretch),
            ("yawn", self.params.w_yawn),
            ("roll", self.params.w_roll),
        ] {
            if self.pack.has(&format!("{base}_{s}")) && w > 0.0 {
                options.push((base, w));
            }
        }
        let sleep_ok = !self.sleep_styles(s).is_empty()
            && self.pack.has(&format!("lie_{s}"))
            && (self.params.w_sleep > 0.0 || self.forced == Some("sleep"))
            // Başka kedinin üstüne yatmaz; önce açılır (yan yana yatma "snuggle" ile ayrı).
            && (self.forced == Some("sleep") || self.clear_of(self.x, SLEEP_CLEAR));
        if sleep_ok {
            options.push(("sleep", self.params.w_sleep));
        }
        // Uçuş, ateş ve kanat çırpma: yalnız bu klipleri olan karakterler (ağırlıkları yürüyüşe oranlı).
        if self.can_fly_side(s) && hi - lo > 120.0 {
            options.push(("fly", self.params.w_walk * 0.7));
        }
        if self.pack.has(&format!("breath_{s}")) {
            options.push(("fire", self.params.w_walk * 0.35));
        }
        let siklik = match self.strafe_play {
            Frequency::Off => 0.0,
            Frequency::Rare => 0.12,
            Frequency::Normal => 0.35,
            Frequency::Often => 1.2,
        };
        if (siklik > 0.0 || self.forced == Some("strafe")) && self.gecis_mumkun(lo, hi) {
            options.push(("strafe", self.params.w_walk * siklik));
        }
        if self.pack.has(&format!("flap_{s}")) {
            options.push(("flap", self.params.w_walk * 0.5));
        }
        // Pati vurma rastgele seçilmez; yalnız istekle (test menüsü, ileride imleç ilgisi).
        if self.forced == Some("swat") && self.pack.has(&format!("swat_{s}")) {
            options.push(("swat", 1.0));
        }
        if self.forced == Some("watch") && self.pack.has(&format!("turn_{s}")) {
            options.push(("watch", 1.0));
        }
        if self.forced == Some("chase")
            && (self.pack.has(&format!("walk_{s}")) || self.pack.has(&format!("run_{s}")))
        {
            options.push(("chase", 1.0));
        }
        if self.forced == Some("hunt")
            && self.pack.has(&format!("stalk_{s}"))
            && self.pack.has(&format!("pounce_{s}"))
        {
            options.push(("hunt", 1.0));
        }
        if self.forced == Some("ball")
            && self.ball.is_some()
            && self.ball_clip(s).is_some()
            && (self.pack.has(&format!("walk_{s}")) || self.pack.has(&format!("run_{s}")))
        {
            options.push(("ball", 1.0));
        }
        options.extend(self.object_options(lo, hi));
        options.extend(self.social_options(lo, hi));
        if self.forced == Some("shock") && self.pack.has(&format!("shock_{s}")) {
            options.push(("shock", 1.0));
        }
        // Bakım hareketleri: yalanma, kuyruk sallama, kulak oynatma (yalnız klibi olan karakterler).
        if self.feat_care {
            for (base, w) in [("lick", 0.9f32), ("tail", 0.6), ("ear", 0.6)] {
                if self.pack.has(&format!("{base}_{s}")) {
                    options.push((base, self.params.w_yawn.max(self.params.w_stretch) * w));
                }
            }
        }
        let tease = self.tease_weight(lo, hi);
        if tease > 0.0 {
            options.push(("tease", tease));
        }
        let (rocket, raid) = self.prank_weights(lo, hi);
        if self.can_voyage(lo, hi) && (self.forced == Some("balloon") || self.prank_cd_ms <= 0 && !self.stage_taken() && self.others.len() >= 2) {
            options.push(("balloon", if self.forced == Some("balloon") { 1.0 } else { self.params.w_yawn.max(self.params.w_stretch) * 0.2 }));
        }
        for (name, w) in [("rocket", rocket), ("raid", raid)] {
            if w > 0.0 {
                options.push((name, w));
            }
        }
        let scenes = self.scene_weight(lo, hi, side_only);
        if scenes > 0.0 {
            options.push(("scene", self.params.w_yawn.max(self.params.w_stretch) * scenes.min(2.0) * 0.6));
        }
        if !self.feat_pair {
            options.retain(|o| !matches!(o.0, "visit" | "snuggle") && !o.0.starts_with("pair_"));
        }
        // Saat, pil, bulaşıcı esneme ve şarj ikramı ağırlıkları kaydırır (zorlanan eylem etkilenmez).
        for o in options.iter_mut() {
            if self.feat_clock {
                o.1 *= self.env.factor(o.0);
            }
            if self.zoomies_ms > 0 {
                o.1 *= match o.0 {
                    "run" => 12.0,
                    "walk" => 3.0,
                    _ => 0.15,
                };
            }
            if o.0 == "yawn" && self.yawn_echo_ms > 0 {
                o.1 *= 3.5;
            }
            if matches!(o.0, "eat" | "drink") && self.treat_ms > 0 {
                o.1 *= 3.0;
            }
        }
        let asked = self.forced;
        let wants_bat = self.forced.filter(|f| *f == "bat" || *f == "gaze");
        if let Some(f) = self.forced.take() {
            if options.iter().any(|o| o.0 == f) {
                options.retain(|o| o.0 == f);
            } else {
                let actions = self.actions;
                options.retain(|o| actions.is_enabled(o.0));
            }
        } else {
            let actions = self.actions;
            options.retain(|o| actions.is_enabled(o.0) && !self.pack.card.avoids.iter().any(|a| a == o.0));
            if options.len() > 1 {
                // Aynı hareketi art arda seçme (tek seçenek kalırsa izin ver).
                options.retain(|o| o.0 != self.last_action);
            }
        }
        if let Some(istek) = wants_bat {
            options = vec![(istek, 1.0)];
        }
        let total: f32 = options.iter().map(|o| o.1).sum();
        if options.is_empty() || total <= 0.0 {
            self.think_better(was, lo, hi);
            return;
        }
        let mut pick = self.rng.next_f32() * total;
        let mut chosen = options[0].0;
        for (name, w) in &options {
            if pick < *w {
                chosen = name;
                break;
            }
            pick -= *w;
        }
        // Uyku (uyku modu dahil): uygun bir yatak varsa çoğunlukla orada uyu.
        let warms = chosen == "sleep" && self.warms_bed(lo, hi);
        if chosen == "sleep"
            && !warms
            && !self.insist // asked to sleep, not to go to bed
            && self.actions.is_enabled("bed")
            && !self.objects.is_empty()
            && self.lie_target(Role::Bed, lo, hi).is_some_and(|o| (o.x - self.x).abs() < 1.0 || self.clear_of(o.x, STACK_GAP))
            && self.rng.next_f32() < BED_CHANCE
        {
            chosen = "bed";
        }
        self.last_action = chosen;
        self.bfly = None;
        if chosen == "balloon" {
            self.prank_cd_ms = prank::PRANK_CD_MS;
            self.start_voyage(lo, hi);
            self.think_better(was, lo, hi);
            return;
        }
        if matches!(chosen, "scene" | "tease" | "rocket" | "raid") {
            self.obj_use = None;
            let ok = if chosen == "rocket" || chosen == "raid" { self.prank_steps(chosen == "rocket", lo, hi, &mut steps) } else if chosen == "tease" { self.tease_steps(lo, hi, &mut steps) } else { self.scene_steps(lo, hi, side_only, &mut steps) };
            if ok.is_none() {
                self.think_better(was, lo, hi);
                return;
            }
            self.queue = steps.into();
            self.next_step(lo, hi);
            return;
        }
        // Kelebek: izleme ya da pusuya çevrilir (mevcut fare oyunu kodu çalışır), hedef kelebeğin x'i.
        if chosen == "butterfly" {
            self.insist |= asked == Some("butterfly"); // also one that is far away
            let Some((id, bx, watch, hunt)) = self.butterfly_info() else {
                self.think_better(was, lo, hi);
                return;
            };
            self.mouse_target = bx;
            self.bfly = Some(id);
            self.bfly_swatted = false;
            // Somebody sits where the hunt would end: it only watches.
            let stalk = (bx - self.x).signum() * ((bx - self.x).abs() - HUNT_STOP_DIST).clamp(0.0, HUNT_MAX_STALK);
            let hunt = hunt && (!watch || self.clear_of((self.x + stalk).clamp(lo, hi), MIN_GAP));
            chosen = if hunt && (!watch || self.rng.next_f32() >= 0.65) { "hunt" } else { "watch" };
            if chosen == "watch" {
                let f = self.obj_face(bx);
                self.turn_to(f, &mut steps);
            }
        }
        let mut walk_target = None;
        let mut ball_run = false;
        let is_chase = chosen == "chase";
        let is_hunt = chosen == "hunt";
        let is_ball = chosen == "ball";
        if is_ball {
            let bx = self.ball.map(|b| b.x).unwrap_or(self.mouse_target);
            let ball_dir = if bx >= self.x { 1.0f32 } else { -1.0 };
            let stop = self.ball_stop(bx, ball_dir, lo, hi);
            // Topa yakınsa olduğu yerde kalır.
            let t = if (bx - self.x).abs() <= BALL_STOP_DIST + 25.0 { self.x } else { stop.clamp(lo, hi) };
            let new_facing = if ball_dir > 0.0 { Facing::Right } else { Facing::Left };
            let run = (t - self.x).abs() > CHASE_RUN_DIST && self.pack.has(&format!("run_{}", side(new_facing)));
            let clip = if run { "run" } else { "walk" };
            if !self.pack.has(&format!("{clip}_{}", side(new_facing))) && t != self.x {
                self.think_better(was, lo, hi);
                return;
            }
            if self.pose == Pose::Side && new_facing != self.facing {
                let old = self.clip_for("turn", side(self.facing));
                if self.pack.has(&old) {
                    steps.push(Step::Play { clip: old, reverse: true, hold: false });
                    self.pose = Pose::Front;
                }
            }
            self.facing = new_facing;
            walk_target = Some(t);
            ball_run = run;
        }
        let chase_target = self.mouse_target.clamp(lo, hi);
        let is_run = chosen == "run"
            || (is_chase
                && (chase_target - self.x).abs() > CHASE_RUN_DIST
                && self.pack.has(&format!("run_{s}")));
        let mut hunt_dir = 1.0;
        if is_hunt {
            let dx = self.mouse_target - self.x;
            hunt_dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            let stalk = ((dx.abs() - HUNT_STOP_DIST).clamp(0.0, HUNT_MAX_STALK)) * hunt_dir;
            let t = (self.x + stalk).clamp(lo, hi);
            walk_target = Some(t);
            let new_facing = if hunt_dir > 0.0 { Facing::Right } else { Facing::Left };
            if !self.pack.has(&format!("stalk_{}", side(new_facing)))
                || !self.pack.has(&format!("pounce_{}", side(new_facing)))
                || !self.clear_of(t, MIN_GAP)
            {
                self.think_better(was, lo, hi);
                return;
            }
            if self.pose == Pose::Side && new_facing != self.facing {
                let old = self.clip_for("turn", side(self.facing));
                if self.pack.has(&old) {
                    steps.push(Step::Play { clip: old, reverse: true, hold: false });
                    self.pose = Pose::Front;
                }
            }
            self.facing = new_facing;
        }
        if chosen == "walk" || chosen == "run" || is_chase {
            // Kısa yürüyüş: 50 ile 180 piksel, diğer kediye çok yaklaşmayan bir hedef.
            let mut found = None;
            if is_chase {
                if (chase_target - self.x).abs() >= 20.0
                    && self.clear_of(chase_target, if is_run { RUN_GAP } else { MIN_GAP })
                {
                    found = Some(chase_target);
                }
            }
            for _ in 0..(if is_chase { 0 } else { 8 }) {
                let dir = if side_only {
                    if self.facing == Facing::Left { -1.0 } else { 1.0 }
                } else if self.rng.next_f32() < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                let dist = if is_run { 120.0 + self.rng.next_f32() * 280.0 } else { 50.0 + self.rng.next_f32() * 130.0 } * self.farther();
                let t = (self.x + dir * dist).clamp(lo, hi);
                if (t - self.x).abs() >= 20.0 && self.clear_of(t, if is_run { RUN_GAP } else { MIN_GAP }) {
                    found = Some(t);
                    break;
                }
            }
            let only = side_only.then_some(self.facing);
            let Some(target) = found.or_else(|| self.freest_place(lo, hi, only).filter(|_| asked == Some(chosen) && !is_chase)) else {
                self.think_better(was, lo, hi);
                return;
            };
            let new_facing = if target >= self.x {
                Facing::Right
            } else {
                Facing::Left
            };
            if !self.pack.has(&format!("{}_{}", if is_run { "run" } else { "walk" }, side(new_facing))) {
                self.think_better(was, lo, hi);
                return;
            }
            // Yön değişiyorsa ve yan oturuştaysak önce önden oturuşa dön.
            if self.pose == Pose::Side && new_facing != self.facing {
                let old = self.clip_for("turn", side(self.facing));
                if self.pack.has(&old) {
                    steps.push(Step::Play {
                        clip: old,
                        reverse: true,
                        hold: false,
                    });
                    self.pose = Pose::Front;
                }
            }
            self.facing = new_facing;
            walk_target = Some(target);
        }
        // Arkadaşça eylemler: komşunun yanına yürü (yatana yatmak için de).
        if matches!(chosen, "visit" | "snuggle" | "pair_greet" | "pair_groom" | "pair_play") {
            let warm = if chosen == "snuggle" { self.warm_place(lo, hi) } else { None };
            let Some((t, f)) = warm.or_else(|| self.buddy_target(chosen == "snuggle", lo, hi)) else {
                self.think_better(was, lo, hi);
                return;
            };
            self.turn_to(f, &mut steps);
            walk_target = Some(t);
        }
        // Obje eylemleri: hedef ve yön. Obje kümesi karar anında yeniden bakılır.
        self.obj_use = None;
        let mut obj_id: Option<String> = None;
        let mut step_back = false;
        if matches!(chosen, "eat" | "drink" | "scratch" | "bed" | "sun" | "box") {
            let (role, fill0) = match chosen {
                "eat" => (Role::Food, true),
                "drink" => (Role::Water, true),
                "scratch" => (Role::Scratch, false),
                "bed" => (Role::Bed, false),
                "sun" => (Role::Sun, false),
                _ => (Role::Box, false),
            };
            let found = self.nearest_obj(role, fill0).cloned();
            let plan = found.as_ref().and_then(|o| match chosen {
                "box" => self.box_way(o, lo, hi).map(|w| (w.at, w.facing)),
                "eat" | "drink" | "scratch" => if chosen == "scratch" { self.scratch_target(o, lo, hi) } else { self.bowl_target(chosen, o, lo, hi) }.map(|(t, f, ready)| {
                    step_back = !ready;
                    (t, f)
                }),
                _ => Some((o.x.clamp(lo, hi), self.obj_face(o.x))),
            });
            // Kapta ya da direkte öteki kedi varsa üstüne binmez, sonra gelir.
            // Obje başında (yatak, kutu, güneş dahil) başka kedi varsa üstüne binmez.
            let plan = plan.filter(|p| (p.0 - self.x).abs() < 1.0 || self.clear_of(p.0, STACK_GAP));
            let (Some(o), Some((t, f))) = (found, plan) else {
                self.think_better(was, lo, hi);
                return;
            };
            if chosen == "box" {
                self.back_up(t, f, &mut steps);
            }
            self.turn_to(f, &mut steps);
            walk_target = Some(t);
            self.obj_use = Some((chosen, o.id.clone(), o.x));
            self.obj_retry = None;
            obj_id = Some(o.id);
        }
        if chosen == "pool" {
            let target = self.pool_target(lo, hi).filter(|p| (p.0 - self.x).abs() < 1.0 || self.clear_of(p.0, STACK_GAP));
            let Some(((at, f), (id, x))) = target.zip(self.nearest_obj(Role::Pool, false).map(|o| (o.id.clone(), o.x))) else {
                self.think_better(was, lo, hi);
                return;
            };
            self.back_up(at, f, &mut steps);
            self.turn_to(f, &mut steps);
            walk_target = Some(at);
            self.obj_use = Some((chosen, id, x));
            self.obj_retry = None;
        }
        if chosen == "scorch" {
            let Some((at, f)) = self.scorch_place(lo, hi) else {
                self.think_better(was, lo, hi);
                return;
            };
            self.back_up(at, f, &mut steps);
            self.turn_to(f, &mut steps);
            walk_target = Some(at);
        }
        let is_bat = chosen == "bat";
        if is_bat {
            // Tüyün bir pati boyu gerisinde dur; her seferinde biraz farklı.
            let dir = if self.mouse_target >= self.x { 1.0f32 } else { -1.0 };
            let r = self.rng.next_f32();
            let gap = if self.sits_to_hit(dir) { (PAW_AHEAD - 6.0 + r * 12.0) * self.size_ratio.max(0.1) } else { 18.0 + r * 18.0 };
            let t = if (self.mouse_target - self.x).abs() <= gap + 8.0 { self.x } else { (self.mouse_target - dir * gap).clamp(lo, hi) };
            let f = if dir > 0.0 { Facing::Right } else { Facing::Left };
            self.turn_to(f, &mut steps);
            walk_target = Some(t);
        }
        if chosen == "gaze" {
            let f = if self.mouse_target >= self.x { Facing::Right } else { Facing::Left };
            self.turn_to(f, &mut steps);
        }
        let s = side(self.facing);
        let drawn = match (chosen, &obj_id) {
            ("box", Some(id)) => self.objects.iter().find(|o| o.id == *id).cloned().map(|o| self.box_steps(&o, walk_target.unwrap_or(self.x), lo, hi)).unwrap_or_default(),
            _ => Vec::new(),
        };
        // Önden oturuştan yan oturuşa dön.
        if self.pose == Pose::Front {
            let turn = self.clip_for("turn", s);
            if self.pack.has(&turn) {
                steps.push(Step::Play {
                    clip: turn,
                    reverse: false,
                    hold: false,
                });
                self.pose = Pose::Side;
            }
        }
        let play = |clip: String, reverse: bool, hold: bool| Step::Play { clip, reverse, hold };
        match chosen {
            "gaze" => {
                let gaze = self.clip_for("gaze", s);
                if self.prey.is_some() && self.pack.has(&self.clip_for("follow", s)) {
                    steps.push(Step::Follow { ms: self.rng.range_u32(2200, 4200) as i64 });
                } else if self.pack.has(&gaze) {
                    steps.push(play(gaze, false, false));
                }
            }
            "bat" => {
                // Önce fark eder: başını kaldırıp bir an bakar, sonra yaklaşır (uzaksa koşar).
                let gaze = self.clip_for("gaze", s);
                if self.pack.has(&gaze) {
                    steps.push(play(gaze, false, false));
                }
                let stand = self.clip_for("stand", s);
                let hedef = walk_target.unwrap_or(self.x);
                let run = (hedef - self.x).abs() > BAT_RUN_DIST && self.pack.has(&format!("run_{s}"));
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::WalkTo { target: hedef, run });
                steps.push(play(stand, true, false));
                steps.push(Step::Strike);
            }
            "walk" | "run" | "chase" => {
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::Walk {
                    target: walk_target.unwrap_or(self.x),
                    run: is_run,
                });
                steps.push(play(stand, true, false));
                if is_chase {
                    steps.push(Step::SwatIfNear);
                }
            }
            "ball" => {
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::Walk { target: walk_target.unwrap_or(self.x), run: ball_run });
                steps.push(play(stand, true, false));
                steps.push(Step::BallSwat);
                let rounds = self.rng.range_u32(BALL_ROUNDS.0, BALL_ROUNDS.1);
                steps.push(Step::BallNext { left: rounds - 1 });
            }
            "eat" | "drink" | "scratch" => {
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::WalkTo { target: walk_target.unwrap_or(self.x), run: self.is_far(walk_target.unwrap_or(self.x)) });
                if step_back {
                    // Too close to it: walk off, then the same action starts again from there.
                    steps.push(play(stand, true, false));
                    self.forced = Some(chosen);
                    self.queue = steps.into();
                    self.next_step(lo, hi);
                    return;
                }
                let climb = self.clip_for("scratchin", s);
                let climb = (chosen == "scratch" && self.pack.has(&climb)).then_some(climb);
                let (a, b) = match (chosen, &climb) {
                    ("scratch", Some(_)) => SCRATCH_REPS_CLIMB,
                    ("scratch", None) => SCRATCH_REPS,
                    _ => EAT_REPS,
                };
                if let Some(c) = &climb {
                    steps.push(play(c.clone(), false, false));
                }
                for _ in 0..self.rng.range_u32(a, b) {
                    steps.push(play(self.clip_for(chosen, s), false, false));
                }
                if let Some(c) = climb {
                    steps.push(play(c, true, false));
                }
                if chosen != "scratch" {
                    if let Some(id) = obj_id {
                        steps.push(Step::Consume { id });
                    }
                }
                steps.push(play(stand, true, false));
            }
            "bed" | "sun" | "snuggle" => {
                let mut styles = self.sleep_styles(s);
                if chosen == "bed" {
                    styles.retain(|st| st.is_empty());
                }
                if styles.is_empty() {
                    self.think_better(was, lo, hi);
                    return;
                }
                let stand = self.clip_for("stand", s);
                let lie = self.clip_for("lie", s);
                let style = styles[self.rng.range_u32(0, styles.len() as u32 - 1) as usize];
                let (down, up) = Self::sleep_clips(style, s);
                let (a, b) = self.params.sleep_ms;
                let ms = self.rng.range_u32(a, b.max(a)) as i64;
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::WalkTo { target: walk_target.unwrap_or(self.x), run: self.is_far(walk_target.unwrap_or(self.x)) });
                steps.push(play(stand, true, false));
                if chosen == "bed" {
                    steps.push(Step::Enter);
                }
                steps.push(play(lie.clone(), false, false));
                steps.push(play(down.clone(), false, false));
                steps.push(Step::Sleep { clip: up, ms });
                steps.push(play(down, true, false));
                steps.push(play(lie, true, false));
                if chosen == "bed" {
                    steps.push(Step::Leave);
                }
                self.asleep = true;
            }
            "pair_greet" | "pair_groom" | "pair_play" => {
                let base = PAIR_ACTIONS.iter().find(|p| p.0 == chosen).map(|p| p.0).unwrap_or("pair_greet");
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::WalkTo { target: walk_target.unwrap_or(self.x), run: self.is_far(walk_target.unwrap_or(self.x)) });
                steps.push(play(stand, true, false));
                steps.push(Step::Pair { base });
            }
            "visit" => {
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::WalkTo { target: walk_target.unwrap_or(self.x), run: self.is_far(walk_target.unwrap_or(self.x)) });
                steps.push(play(stand, true, false));
                // Yanına önden oturur ve nefes alır.
                let turn = self.clip_for("turn", s);
                if self.pose == Pose::Side && self.pack.has(&turn) {
                    steps.push(play(turn, true, false));
                    self.pose = Pose::Front;
                }
                let ms = self.rng.range_u32(BUDDY_SIT_MS.0, BUDDY_SIT_MS.1) as i64;
                steps.push(Step::Sleep { clip: "sit_breath".to_string(), ms });
            }
            "pool" => {
                let more = self.pool_steps(walk_target.unwrap_or(self.x));
                steps.extend(more);
            }
            "box" => steps.extend(drawn),
            "hunt" => {
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(Step::Stalk { target: walk_target.unwrap_or(self.x) });
                steps.push(Step::Pounce { dir: hunt_dir });
                steps.push(play(stand, true, false));
            }
            "swat" => {
                steps.push(play(self.clip_for("swat", s), false, false));
            }
            "watch" => {
                // Kelebek hareketli: daha uzun izlenir.
                let (a, b) = if self.bfly.is_some() { (7000, 14000) } else { (2500, 6000) };
                let ms = self.rng.range_u32(a, b) as i64;
                steps.push(Step::Watch { ms });
            }
            "lick" | "tail" | "ear" | "shock" => {
                steps.push(play(self.clip_for(chosen, s), false, false));
            }
            "stretch" => {
                let stand = self.clip_for("stand", s);
                steps.push(play(stand.clone(), false, false));
                steps.push(play(self.clip_for("stretch", s), false, true));
                steps.push(play(stand, true, false));
            }
            "roll" => {
                let lie = self.clip_for("lie", s);
                steps.push(play(lie.clone(), false, false));
                steps.push(play(self.clip_for("roll", s), false, false));
                steps.push(play(lie, true, false));
            }
            "fly" => {
                // Bir ya da iki uçuş ayağı, sonra iniş. İniş noktası diğer karakterlerden uzak seçilir.
                let legs = if self.rng.next_f32() < 0.5 { 2 } else { 1 };
                let mut pts: Vec<(f32, f32)> = Vec::new();
                let mut cur = self.x;
                let mut dir = if side_only {
                    if self.facing == Facing::Left { -1.0 } else { 1.0 }
                } else if self.rng.next_f32() < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                for i in 0..legs {
                    let mut t = cur;
                    for _ in 0..8 {
                        let dist = (160.0 + self.rng.next_f32() * 300.0) * self.farther();
                        let cand = (cur + dir * dist).clamp(lo, hi);
                        if (cand - cur).abs() >= 60.0 && (i + 1 < legs || self.clear_of(cand, MIN_GAP)) {
                            t = cand;
                            break;
                        }
                        dir = -dir;
                    }
                    if (t - cur).abs() < 60.0 {
                        break;
                    }
                    let alt = (self.max_alt * (0.45 + 0.55 * self.rng.next_f32())).max(MIN_FLIGHT_ALT);
                    pts.push((t, alt));
                    cur = t;
                    dir = -dir;
                }
                let Some(first) = pts.first().copied() else {
                    self.think_better(was, lo, hi);
                    return;
                };
                let new_facing = if first.0 >= self.x { Facing::Right } else { Facing::Left };
                self.face_for_takeoff(new_facing, &mut steps);
                // Havalanma yüksekliği ilk ayağın yüksekliği; iniş son ayağın konumunda.
                // Havalanma klibi sanatı zaten ~10 piksel kaldırır; ek yükselme uçuş sırasında olur.
                steps.push(Step::Takeoff { to_alt: 0.0 });
                let n = pts.len();
                for (k, (t, a)) in pts.into_iter().enumerate() {
                    steps.push(Step::Cruise { target: t, alt: a, land: k + 1 == n });
                }
                steps.push(Step::Land);
            }
            "scorch" => {
                let (stand, breath) = (self.clip_for("stand", s), self.clip_for("breath", s));
                self.scorched = false;
                steps.extend([play(stand.clone(), false, false), Step::WalkTo { target: walk_target.unwrap_or(self.x), run: false }, play(stand, true, false), play(breath, false, false)]);
            }
            "fire" => {
                if let Some(melt) = self.melts_snow(s, lo, hi) {
                    let stand = self.clip_for("stand", s);
                    steps.extend([play(stand.clone(), false, false), play(melt, false, false), play(stand, true, false)]);
                } else {
                    steps.push(play(self.clip_for("breath", s), false, false));
                }
            }
            "strafe" => {
                if !self.gecis_planla(lo, hi, &mut steps) {
                    self.think_better(was, lo, hi);
                    return;
                }
            }
            "flap" => {
                let n = self.rng.range_u32(2, 4);
                for _ in 0..n {
                    steps.push(play(self.clip_for("flap", s), false, false));
                }
            }
            "sleep" if warms => {
                let (a, b) = self.params.sleep_ms;
                let ms = self.rng.range_u32(a, b.max(a)) as i64;
                steps.extend(self.warm_bed_steps(ms));
                self.asleep = true;
            }
            "sleep" => {
                let lie = self.clip_for("lie", s);
                let styles = self.sleep_styles(s);
                let style = styles[self.rng.range_u32(0, styles.len() as u32 - 1) as usize];
                let (down, up) = Self::sleep_clips(style, s);
                let (a, b) = self.params.sleep_ms;
                let ms = self.rng.range_u32(a, b.max(a)) as i64;
                steps.push(play(lie.clone(), false, false));
                steps.push(play(down.clone(), false, false));
                steps.push(Step::Sleep { clip: up, ms });
                steps.push(play(down, true, false));
                steps.push(play(lie, true, false));
                self.asleep = true;
            }
            _ => {
                steps.push(play(self.clip_for("yawn", s), false, true));
            }
        }
        self.queue = steps.into();
        self.next_step(lo, hi);
    }
}

/// Tüm kedileri bir adım ilerletir; her kediye diğerlerinin konumunu bildirir.
pub fn update_all(cats: &mut [Cat], dt_ms: u32, min_x: f32, max_x: f32) {
    let xs: Vec<f32> = cats.iter().map(|c| c.x).collect();
    // Flames that are still burning (not just smoke and soot).
    let flames: Vec<f32> = cats
        .iter()
        .filter(|c| c.active)
        .flat_map(|c| c.yangin.yamalar.iter().filter(|y| c.now_ms < y.dogum + y.omur).map(|y| y.x))
        // A fast one with fire in its mouth is heard from afar.
        .chain(cats.iter().filter(|c| c.active).filter_map(|c| c.fire_ahead()))
        .chain(cats.iter().find(|c| c.active).into_iter().flat_map(|c| c.objects.iter().filter(|o| o.role == Role::Scratch && o.fill >= 2).map(|o| o.x)))
        .collect();
    for i in 0..cats.len() {
        if !cats[i].active {
            continue;
        }
        let others: Vec<f32> = xs
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i && cats[*j].active)
            .map(|(_, x)| *x)
            .collect();
        let buddies: Vec<(f32, bool)> = (0..cats.len())
            .filter(|j| *j != i && cats[*j].active)
            .map(|j| (cats[j].x, cats[j].asleep && (cats[j].clip.starts_with("lie") || cats[j].clip.starts_with("sleep"))))
            .collect();
        let masks: Vec<u8> = (0..cats.len()).filter(|j| *j != i && cats[*j].active).map(|j| cats[j].pair_mask()).collect();
        let yawning = (0..cats.len()).any(|j| j != i && cats[j].active && cats[j].clip.starts_with("yawn"));
        cats[i].set_neighbors(&others);
        let dests: Vec<f32> = (0..cats.len()).filter(|j| *j != i && cats[*j].active).map(|j| cats[j].dest_x()).collect();
        cats[i].set_dests(&dests);
        let paylar: Vec<f32> = (0..cats.len()).filter(|j| *j != i && cats[*j].active).map(|j| cats[j].pay).collect();
        cats[i].komsu_pay = paylar;
        cats[i].set_buddies(&buddies);
        cats[i].set_buddy_masks(&masks);
        let others: Vec<_> = cats
            .iter()
            .enumerate()
            .filter(|(j, c)| *j != i && c.active)
            .map(|(_, c)| scenes::Other { name: c.name.clone(), x: c.x, free: c.free_guest(), size: c.size_ratio, burns: c.ready_to_burn(), stage: c.on_stage() || c.parcels.is_some() || c.voyage.is_some(), target: c.is_target(), warm: c.is_warm() })
            .collect();
        cats[i].set_others(others);
        if yawning {
            cats[i].notice_yawn();
        }
        cats[i].update(dt_ms, min_x, max_x);
        if !flames.is_empty() {
            cats[i].react_to_fire(&flames, min_x.min(max_x), min_x.max(max_x));
        }
        // Eşli eylem başladı: en yakın uygun komşu aynı anda karşılık klibini oynar.
        if let Some(base) = cats[i].pair_out.take() {
            let bit = PAIR_ACTIONS.iter().position(|p| p.0 == base).unwrap_or(0);
            let xi = cats[i].x;
            let partner = (0..cats.len())
                .filter(|j| *j != i && cats[*j].active && (20.0..=PAIR_GAP + 40.0).contains(&(cats[*j].x - xi).abs()))
                .filter(|j| cats[*j].pair_mask() & (1 << bit) != 0)
                .min_by(|a, b| (cats[*a].x - xi).abs().total_cmp(&(cats[*b].x - xi).abs()));
            if let Some(j) = partner {
                let f = if xi >= cats[j].x { Facing::Right } else { Facing::Left };
                if let Some(ms) = cats[j].start_pair(base, f) {
                    cats[i].hold_first(ms);
                }
            }
        }
    }
    scenes::link(cats);
    react::direct(cats);
    leap::nobody_hangs(cats);
    voyage::direct(cats, dt_ms, min_x.min(max_x), min_x.max(max_x));
    show::direct(cats, dt_ms, min_x.min(max_x), min_x.max(max_x));
    prank::direct(cats, dt_ms, min_x.min(max_x), min_x.max(max_x));
    chase::direct(cats, min_x.min(max_x), min_x.max(max_x));
    ride::direct(cats);
    night::direct(cats);
}
