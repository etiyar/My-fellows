//! Masaüstü objeleriyle kedi davranışı: kap, direk, yatak, kutu, güneş, kelebek.
use kedi_core::behavior::Cat;
use kedi_core::objeler::{ObjEvent, ObjInfo, Role};
use kedi_core::pack::{Clip, Facing, Pack};
use kedi_core::rng::Rng;
use kedi_core::settings::CatSettings;
use kedi_core::temperament::{Params, Temperament};
use std::sync::Arc;

const LO: f32 = 56.0;
const HI: f32 = 1400.0;

fn clip(name: &str, count: u32, looped: bool, facing: Facing) -> Clip {
    Clip {
        name: name.into(),
        frame_w: 16,
        frame_h: 16,
        frame_count: count,
        ground_y: 14,
        frame_ms: 100,
        looped,
        facing,
        ground_speed: None,
        grip: None,
        frame_durations: Vec::new(),
        mouth: Vec::new(),
        contact: None,
        bite: None,
        order: Vec::new(),
        scene: None,
        rgba: vec![255; (16 * count * 16 * 4) as usize],
    }
}

fn pack(names: &[&str]) -> Arc<Pack> {
    let mut p = Pack::default();
    for n in names {
        let facing = if n.ends_with("_right") {
            Facing::Right
        } else if n.ends_with("_left") {
            Facing::Left
        } else {
            Facing::None
        };
        let looped = n.starts_with("sleep_") || n.starts_with("walk") || *n == "sit_breath";
        let frames = if n.starts_with("scratch") { 6 } else { 4 };
        p.clips.insert(n.to_string(), clip(n, frames, looped, facing));
    }
    Arc::new(p)
}

/// Tam bir kedi: yürüme, ayakta, dönme, yeme, içme, tırmalama, uyku, avlanma klipleri.
const CAT: [&str; 24] = [
    "sit_breath",
    "sit_blink",
    "walk_right",
    "walk_left",
    "stand_right",
    "stand_left",
    "turn_right",
    "turn_left",
    "eat_right",
    "eat_left",
    "drink_right",
    "drink_left",
    "scratch_right",
    "scratch_left",
    "lie_right",
    "lie_left",
    "sleepin_right",
    "sleepin_left",
    "sleep_right",
    "sleep_left",
    "stalk_right",
    "stalk_left",
    "pounce_right",
    "pounce_left",
];

fn cat(seed: u64) -> Cat {
    let params = Params::from_temperament(&Temperament::dengeli());
    Cat::new("kedi", pack(&CAT), params, Rng::new(seed), 600.0)
}

fn obj(id: &str, role: Role, x: f32) -> ObjInfo {
    ObjInfo { id: id.into(), role, x, half_w: 20.0, h: 20.0, lift: 0.0, fill: 0, bekle: false, giris: matches!(role, Role::Bed | Role::Box).then_some((40.0, 20.0)) }
}

/// Kediyi `ms` kadar ilerletir (her karede objeleri bildirir); karede `f(kedi, olaylar)` çağrılır.
fn run(c: &mut Cat, objs: &[ObjInfo], ms: u32, mut f: impl FnMut(&Cat, &[ObjEvent])) {
    for i in 0..(ms / 40) {
        c.feed_objects(objs);
        c.update(if i % 3 == 0 { 16 } else { 40 }, LO, HI);
        let ev = c.take_object_events();
        f(c, &ev);
    }
}

#[test]
fn kap_yokken_yeme_ve_icme_secilmez() {
    for seed in 0..4 {
        let mut c = cat(seed);
        c.request_action("eat");
        c.request_action("drink");
        let mut bad = false;
        run(&mut c, &[], 120_000, |c, ev| {
            bad |= c.clip_name().starts_with("eat") || c.clip_name().starts_with("drink") || !ev.is_empty();
        });
        assert!(!bad, "obje yokken eat/drink oynadı (seed {seed})");
    }
}

#[test]
fn kapla_yan_yana_yer_ve_tam_bir_kez_olay_uretir() {
    for (bowl_x, dir, clip_name) in [(900.0f32, 1.0f32, "eat_right"), (300.0, -1.0, "eat_left")] {
        let mut c = cat(7);
        let bowl = obj("mama", Role::Food, bowl_x);
        c.request_action("eat");
        let (mut saw, mut x_at_eat, mut events, mut done) = (false, None, 0, false);
        run(&mut c, &[bowl.clone()], 40_000, |c, ev| {
            if done {
                return;
            }
            if c.clip_name() == clip_name && x_at_eat.is_none() {
                x_at_eat = Some(c.x);
            }
            saw |= c.clip_name() == clip_name;
            events += ev.iter().filter(|e| **e == ObjEvent::Consumed("mama".into())).count();
            if saw && c.clip_name() == "sit_breath" {
                done = true;
            }
        });
        assert!(saw, "{clip_name} oynamadı");
        let x = x_at_eat.unwrap();
        assert!((x - (bowl_x - dir * 38.0)).abs() < 3.0, "x={x} kap={bowl_x}");
        assert_eq!(events, 1, "tam bir kez Consumed beklenir");
    }
}

#[test]
fn su_kabi_icme_klibini_oynatir() {
    let mut c = cat(2);
    c.request_action("drink");
    let mut saw = false;
    run(&mut c, &[obj("su", Role::Water, 800.0)], 30_000, |c, _| saw |= c.clip_name() == "drink_right");
    assert!(saw);
}

#[test]
fn bos_kap_yeme_icin_secilmez() {
    for seed in 0..3 {
        let mut c = cat(seed);
        let mut bowl = obj("mama", Role::Food, 800.0);
        bowl.fill = 1;
        c.request_action("eat");
        let mut bad = false;
        run(&mut c, &[bowl], 90_000, |c, ev| bad |= c.clip_name().starts_with("eat") || !ev.is_empty());
        assert!(!bad);
    }
}

#[test]
fn yatak_istegi_kediyi_yatagin_yanina_goturur() {
    let bed = obj("yatak", Role::Bed, 900.0);
    let mut c = cat(1);
    c.request_action("bed");
    let (mut x_at_sleep, mut asleep) = (None, false);
    run(&mut c, &[bed], 40_000, |c, _| {
        if c.clip_name().starts_with("sleep_") {
            x_at_sleep.get_or_insert(c.x);
            asleep |= c.is_asleep();
        }
    });
    let x = x_at_sleep.expect("uyku klibi oynamadı");
    assert!((x - 900.0).abs() < 4.0, "x={x}");
    assert!(asleep);
}

#[test]
fn uyku_modunda_yatak_varsa_cogunlukla_yatakta_uyur() {
    let bed = obj("yatak", Role::Bed, 900.0);
    let (mut on_bed, mut elsewhere) = (0, 0);
    for seed in 0..12 {
        let mut c = cat(seed);
        c.set_force_sleep(true);
        let mut x_at_sleep = None;
        run(&mut c, &[bed.clone()], 40_000, |c, _| {
            if c.clip_name().starts_with("sleep_") {
                x_at_sleep.get_or_insert(c.x);
            }
        });
        let x = x_at_sleep.expect("uyku modunda uyku klibi oynamadı");
        if (x - 900.0).abs() < 4.0 {
            on_bed += 1;
        } else {
            assert!((x - 600.0).abs() < 30.0, "ne yatakta ne yerinde: {x}");
            elsewhere += 1;
        }
    }
    assert!(on_bed >= 5, "yatakta={on_bed} başka={elsewhere}");
}

#[test]
fn kutuya_gidip_oturur() {
    let mut c = cat(3);
    c.request_action("box");
    let (mut sat_ms, mut ever_asleep) = (0u32, false);
    run(&mut c, &[obj("kutu", Role::Box, 800.0)], 40_000, |c, _| {
        ever_asleep |= c.is_asleep();
        if c.clip_name() == "sit_breath" && (c.x - 800.0).abs() < 4.0 {
            sat_ms += 30;
        }
    });
    assert!(sat_ms >= 8000, "kutuda oturma süresi {sat_ms}");
    assert!(!ever_asleep, "kutuda uyku bayrağı olmamalı");
}

#[test]
fn tirmalama_klibi_direge_yaslanarak_oynar() {
    let mut c = cat(4);
    c.request_action("scratch");
    let mut x_at = None;
    run(&mut c, &[obj("direk", Role::Scratch, 850.0)], 30_000, |c, _| {
        if c.clip_name() == "scratch_right" {
            x_at.get_or_insert(c.x);
        }
    });
    let x = x_at.expect("scratch_right oynamadı");
    assert!((x - (850.0 - 30.0)).abs() < 3.0, "x={x}");
}

#[test]
fn objeler_kapaliysa_kendiliginden_secilmez_ama_istekle_secilir() {
    let objs = [
        obj("mama", Role::Food, 700.0),
        obj("su", Role::Water, 760.0),
        obj("direk", Role::Scratch, 500.0),
        obj("yatak", Role::Bed, 900.0),
        obj("kutu", Role::Box, 300.0),
    ];
    let objclip = |n: &str| n.starts_with("eat") || n.starts_with("drink") || n.starts_with("scratch");
    // Kontrol: açıkken uzun sürede biri oynar.
    let mut c = cat(5);
    let mut seen = false;
    run(&mut c, &objs, 600_000, |c, _| seen |= objclip(c.clip_name()));
    assert!(seen, "kontrol: açıkken hiç obje eylemi seçilmedi");
    // Kapalı.
    let mut c = cat(5);
    let mut cs = CatSettings::default();
    cs.actions.objects = false;
    c.apply_settings(&cs);
    let (mut bad, mut ev_n) = (false, 0);
    run(&mut c, &objs, 600_000, |c, ev| {
        bad |= objclip(c.clip_name());
        ev_n += ev.len();
    });
    assert!(!bad && ev_n == 0, "kapalıyken obje eylemi seçildi");
    // İstekle (forced) yine de çalışır.
    c.request_action("eat");
    let mut saw = false;
    run(&mut c, &objs, 40_000, |c, _| saw |= c.clip_name().starts_with("eat"));
    assert!(saw);
}

#[test]
fn kelebek_izleme_ya_da_pusu_baslatir() {
    let mut butterfly = obj("kelebek", Role::Butterfly, 800.0);
    butterfly.lift = 90.0;
    let (mut hunts, mut watches) = (0, 0);
    for seed in 0..14 {
        let mut c = cat(seed);
        c.request_action("butterfly");
        let (mut stalk, mut turn) = (false, false);
        run(&mut c, &[butterfly.clone()], 30_000, |c, _| {
            stalk |= c.clip_name().starts_with("stalk");
            turn |= c.clip_name().starts_with("turn");
        });
        assert!(turn || stalk, "seed {seed}: kelebeğe tepki yok");
        if stalk {
            hunts += 1;
        } else {
            watches += 1;
        }
    }
    assert!(hunts > 0 && watches > 0, "pusu={hunts} izleme={watches}");
}

#[test]
fn uzak_kelebege_tepki_verilmez() {
    let mut butterfly = obj("kelebek", Role::Butterfly, 1300.0);
    butterfly.lift = 90.0;
    let mut c = cat(1);
    c.request_action("butterfly");
    let mut stalk = false;
    run(&mut c, &[butterfly], 20_000, |c, _| stalk |= c.clip_name().starts_with("stalk"));
    assert!(!stalk);
}

/// Kabı taşınan kedi yeni yerinden yer; eski yerde boşluktan yemez. `gizli`: düzenleme kipinde objeler
/// bir süre görünmez.
fn tasinan_kap(rol: Role, eylem: &str, an: &str, yeni_x: f32, gizli: bool) {
    for seed in 0..6 {
        let mut c = cat(seed);
        c.request_action(eylem);
        let mut kap = obj("kap", rol, 900.0);
        let (mut tasindi, mut bosta, mut yedi, mut gorunmez) = (false, 0u32, false, 0u32);
        for _ in 0..3000 {
            let liste = if gorunmez > 0 { vec![] } else { vec![kap.clone()] };
            gorunmez = gorunmez.saturating_sub(1);
            c.feed_objects(&liste);
            c.update(40, LO, HI);
            let yiyor = c.clip_name().starts_with(eylem);
            if !tasindi && c.clip_name().starts_with(an) && (an != "walk" || c.x > 700.0) {
                tasindi = true;
                kap.x = yeni_x;
                gorunmez = if gizli { 50 } else { 0 };
            } else if tasindi && yiyor {
                if (c.x - yeni_x).abs() < 45.0 {
                    yedi = true;
                    break;
                }
                bosta += 1;
            }
        }
        assert!(tasindi && yedi, "{eylem}/{an}/{yeni_x}/{gizli} seed {seed}: yeni yerden yemedi");
        // Lokmanın ortasında çekilirse yalnız o lokma biter.
        assert!(bosta <= if an == eylem { 50 } else { 0 }, "{eylem}/{an} seed {seed}: {bosta} kare boşluktan yedi");
    }
}

#[test]
fn yolda_kabi_tasinan_kedi_yeni_yerine_gider() {
    for (rol, eylem) in [(Role::Food, "eat"), (Role::Water, "drink"), (Role::Scratch, "scratch")] {
        for yeni in [300.0, 1050.0] {
            for gizli in [false, true] {
                tasinan_kap(rol, eylem, "walk", yeni, gizli);
                tasinan_kap(rol, eylem, "stand", yeni, gizli);
                tasinan_kap(rol, eylem, eylem, yeni, gizli);
            }
        }
    }
}

/// Bir obje eylemini oynatır; her karede (yükseklik, içinde mi, klip, x) kaydeder.
fn obje_kaydi(eylem: &str, o: &ObjInfo, seed: u64, ms: u32) -> Vec<(f32, bool, String, f32)> {
    let mut c = cat(seed);
    c.request_action(eylem);
    let mut k = Vec::new();
    run(&mut c, &[o.clone()], ms, |c, _| k.push((c.lift(), c.inside().is_some(), c.clip_name().to_string(), c.x)));
    k
}

#[test]
fn yataga_ve_kutuya_kenarin_ustunden_girip_cikar() {
    for (eylem, o) in [("bed", obj("yatak", Role::Bed, 800.0)), ("box", obj("kutu", Role::Box, 800.0))] {
        for seed in 0..6 {
            let k = obje_kaydi(eylem, &o, seed, 600_000);
            let ilk = k.iter().position(|a| a.1).expect("içine girmedi");
            let cikis = ilk + k[ilk..].iter().position(|a| !a.1).expect("çıkmadı");
            // Ön kenarın önüne ya da arkasına yalnız kenarın üstündeyken geçilir (kenar 40).
            assert!(k[ilk].0 > 38.0 && k[cikis].0 > 38.0, "{eylem}: giriş {} çıkış {}", k[ilk].0, k[cikis].0);
            // In the air it comes from the side, but whoever sits in it sits in the middle.
            assert!(k[ilk..cikis].iter().filter(|a| a.0 <= 20.0 && eylem == "box" || eylem == "bed").all(|a| (a.3 - 800.0).abs() < 4.0));
            if eylem == "box" {
                let way = k[..ilk].iter().rposition(|a| a.0 == 0.0).unwrap();
                assert!((k[way].3 - 800.0).abs() > 20.0, "leaps from in front of the box: {}", k[way].3);
            }
            // İçeride 20 yüksekliğinde oturur, çıkınca zemindedir.
            assert!(k[ilk..cikis].iter().filter(|a| a.0 == 20.0).count() > 100);
            assert!(k[cikis..].iter().any(|a| a.0 == 0.0));
            // Hiçbir karede ışınlanmaz (30 ms'de yerçekimiyle en çok bu kadar).
            for w in k.windows(2) {
                assert!((w[0].0 - w[1].0).abs() < 18.0, "{eylem}: {} -> {}", w[0].0, w[1].0);
            }
        }
    }
}

#[test]
fn yatakta_yalniz_kivrik_uyur() {
    for seed in 0..20 {
        for a in obje_kaydi("bed", &obj("yatak", Role::Bed, 800.0), seed, 60_000).iter().filter(|a| a.1) {
            assert!(!a.2.contains("flop") && !a.2.contains("head"), "yatakta {}", a.2);
        }
    }
}

#[test]
fn icindeki_obje_kalkinca_ya_da_tutulunca_havada_kalmaz() {
    for (eylem, rol, id) in [("bed", Role::Bed, "yatak"), ("box", Role::Box, "kutu")] {
        for tut in [false, true] {
            let o = obj(id, rol, 700.0);
            let mut c = cat(2);
            c.request_action(eylem);
            let mut girdi = false;
            for _ in 0..3000 {
                c.feed_objects(std::slice::from_ref(&o));
                c.update(30, 0.0, 1200.0);
                if c.lift() == 20.0 && c.inside().is_some() {
                    girdi = true;
                    break;
                }
            }
            assert!(girdi);
            if tut {
                c.grab(c.x, 40.0);
                assert_eq!((c.lift(), c.inside()), (0.0, None));
                continue;
            }
            for _ in 0..20 {
                c.feed_objects(&[]);
                c.update(30, 0.0, 1200.0);
            }
            assert_eq!((c.lift(), c.inside()), (0.0, None), "{eylem}");
        }
    }
}

#[test]
fn kutudaki_kedi_iceride_oksanir() {
    let o = obj("kutu", Role::Box, 700.0);
    let mut c = cat(5);
    c.request_action("box");
    let mut oksandi = 0;
    for _ in 0..4000 {
        c.feed_objects(std::slice::from_ref(&o));
        c.update(30, 0.0, 1200.0);
        if c.clip_name() == "sit_breath" && c.inside().is_some() && oksandi == 0 {
            c.pet();
            oksandi = 1;
        }
        if oksandi == 1 && c.clip_name() == "sit_blink" {
            assert!(c.inside().is_some());
            oksandi = 2;
        }
    }
    assert_eq!(oksandi, 2);
    assert_eq!(c.inside(), None, "sonunda çıkar");
}

fn ucan(n: u8) -> kedi_core::objeler::World {
    let mut s = kedi_core::settings::Settings::default();
    s.ensure_objects();
    for o in s.objects.iter_mut() {
        o.enabled = o.id == "kelebek";
    }
    s.butterflies = n;
    let mut w = kedi_core::objeler::World::new();
    w.sync(&s, true, LO, HI);
    w
}

/// Kelebek ekranın öbür ucuna gidecek olsa da fırlamaz; birkaç kelebek ayrı ayrı uçar.
#[test]
fn kelebekler_yumusak_ve_bagimsiz_ucar() {
    let mut w = ucan(3);
    assert_eq!(w.objs.len(), 3);
    let mut prev: Vec<(f32, f32)> = w.objs.iter().map(|o| (o.x, o.lift)).collect();
    let mut yol = 0.0;
    for _ in 0..10_000 {
        w.update(33, LO, HI);
        for (o, p) in w.objs.iter().zip(prev.iter_mut()) {
            let adim = ((o.x - p.0).powi(2) + (o.lift - p.1).powi(2)).sqrt();
            assert!(adim / 0.033 < 60.0, "hızlı: {}", adim / 0.033);
            assert!((LO..=HI).contains(&o.x) && (10.0..=115.0).contains(&o.lift));
            yol += adim;
            *p = (o.x, o.lift);
        }
    }
    assert!(yol > 3000.0, "uçmuyor: {yol}");
    assert!((w.objs[0].x - w.objs[1].x).abs() + (w.objs[0].lift - w.objs[1].lift).abs() > 1.0);
}

/// İzlenen kelebek öteki yana geçince karakter de döner.
#[test]
fn izlerken_kelebege_doner() {
    let mut c = cat(1);
    let mut b = obj("kelebek", Role::Butterfly, c.x + 60.0);
    b.lift = 80.0;
    c.request_action("butterfly");
    run(&mut c, std::slice::from_ref(&b), 3000, |_, _| {});
    assert_eq!(c.clip_name(), "turn_right");
    b.x = c.x - 80.0;
    run(&mut c, std::slice::from_ref(&b), 500, |_, _| {});
    assert_eq!(c.clip_name(), "turn_left");
}
