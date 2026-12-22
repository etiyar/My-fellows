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
    ObjInfo { id: id.into(), role, x, half_w: 20.0, h: 20.0, lift: 0.0, fill: 0, bekle: false }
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
