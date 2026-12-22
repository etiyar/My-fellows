//! Fareyle taşıma fiziği: kurallar `fareyle-tasima-plani` belgesinden.
use kedi_core::rng::Rng;
use kedi_core::tasima::*;

const KEDI: Beden = Beden { sarkac: 35.0, gogus: 60.0, gecikme: 0.05 };

fn asili(h: f32) -> Tutus {
    let mut t = Tutus::new(KEDI, 400.0, KEDI.gogus + h, 400.0, KEDI.gogus + h);
    t.elde(200);
    t
}

/// Salınım enerjisi (birim kütle): hareketsiz elde hiç artmamalı.
fn enerji(t: &Tutus) -> f32 {
    let l = t.beden.sarkac;
    0.5 * (l * t.acisal).powi(2) + YERCEKIMI * l * (1.0 - t.aci.cos())
}

#[test]
fn dusus_suresi_yercekimine_uyar() {
    for h in [20.0f32, 50.0, 200.0, 500.0, 900.0] {
        let mut t = asili(h);
        t.birak();
        let mut ms = 0;
        let v = loop {
            ms += 4;
            if let Some(v) = t.havada(4, 0.0, 0.0, 0.0, 2000.0) {
                break v;
            }
        };
        let beklenen = (2.0 * h / YERCEKIMI).sqrt();
        assert!((ms as f32 / 1000.0 / beklenen - 1.0).abs() < 0.05, "{h} px: {ms} ms, beklenen {beklenen}");
        assert!((v / (2.0 * YERCEKIMI * h).sqrt() - 1.0).abs() < 0.03, "{h} px çarpma {v}");
        assert_eq!(t.ayak(), 0.0, "ayak tam zeminde");
    }
}

#[test]
fn tutunca_ziplamaz_ve_imlece_yetisir() {
    // Kuyruğundan tutulsa da ilk karede yerinden oynamaz.
    let mut t = Tutus::new(KEDI, 400.0, 60.0, 440.0, 30.0);
    t.elde(16);
    assert!((t.x - 400.0).abs() < 3.0 && (t.h - 60.0).abs() < 3.0, "{} {}", t.x, t.h);
    t.hedefle(500.0, 260.0);
    let mut once = (t.x, t.h);
    for _ in 0..40 {
        t.elde(16);
        assert!((t.x - once.0).abs() < 45.0 && (t.h - once.1).abs() < 70.0, "sıçradı");
        once = (t.x, t.h);
    }
    assert!((t.x - 500.0).abs() < 1.0 && (t.h - 260.0).abs() < 1.0);
}

#[test]
fn saga_cekince_govde_solda_kalir_sonra_durulur() {
    let mut t = asili(200.0);
    let mut en_geri = 0.0f32;
    for i in 1..=15 {
        t.hedefle(400.0 + i as f32 * 10.0, 260.0);
        t.elde(16);
        en_geri = en_geri.min(t.aci);
    }
    assert!(en_geri < -0.2, "gövde geride kalmadı: {en_geri}");
    let mut one = 0.0f32;
    let mut onceki = f32::MAX;
    let mut gecis = 0;
    let mut isaret = t.aci.signum();
    for i in 0..190 {
        t.elde(16);
        one = one.max(t.aci);
        if t.aci.signum() != isaret && t.aci.abs() > 0.01 {
            isaret = t.aci.signum();
            gecis += 1;
        }
        if i > 25 {
            let e = enerji(&t);
            assert!(e <= onceki + 1.0, "duran elde salınım büyüdü: {onceki} -> {e}");
            onceki = e;
        }
    }
    assert!(one > 0.1, "durunca öne savrulmadı: {one}");
    assert!((2..=8).contains(&gecis), "salınım sayısı {gecis}");
    assert!(t.aci.abs() < 0.02 && t.acisal.abs() < 0.1, "3 sn'de durmadı");
}

#[test]
fn salinim_suresi_boyla_uyusur() {
    let mut t = asili(300.0);
    t.aci = 0.15;
    let (mut ms, mut son, mut gecis) = (0, t.aci, Vec::new());
    while gecis.len() < 3 {
        t.elde(2);
        ms += 2;
        if son > 0.0 && t.aci <= 0.0 || son < 0.0 && t.aci >= 0.0 {
            gecis.push(ms);
        }
        son = t.aci;
    }
    let t_olc = (gecis[2] - gecis[0]) as f32 / 1000.0;
    let bek = std::f32::consts::TAU * (KEDI.sarkac / YERCEKIMI).sqrt();
    assert!((t_olc / bek - 1.0).abs() < 0.08, "{t_olc} {bek}");
}

#[test]
fn birakinca_konum_ve_hiz_sicramaz() {
    let mut r = Rng::new(7);
    for _ in 0..300 {
        let mut t = asili(300.0);
        let (mut x, mut h) = (400.0, 360.0);
        for _ in 0..30 {
            x += (r.next_f32() - 0.5) * 16.0;
            h += (r.next_f32() - 0.5) * 12.0;
            t.hedefle(x, h);
            t.elde(16);
        }
        let once = (t.x, t.h, t.vx, t.vh, t.aci);
        t.birak();
        t.havada(2, 0.0, 0.0, -9e3, 9e3);
        assert!((t.x - once.0).abs() < 2.0 && (t.h - once.1).abs() < 2.0 && (t.aci - once.4).abs() < 0.05);
        assert!((t.vx - once.2).abs() < 80.0 && (t.vh - once.3).abs() < 80.0, "{:?} -> {} {}", once, t.vx, t.vh);
    }
}

#[test]
fn yana_firlatma_kavis_cizer_ve_kenarda_durur() {
    let mut t = asili(300.0);
    for i in 1..=12 {
        t.hedefle(400.0 + i as f32 * 8.0, 360.0);
        t.elde(16);
    }
    t.birak();
    let x0 = t.x;
    while t.havada(16, 0.0, 0.0, 0.0, 5000.0).is_none() {}
    assert!(t.x > x0 + 100.0, "yatay hız aktarılmadı: {}", t.x - x0);
    assert!(t.aci.abs() < 0.05, "ayak üstü inmedi");
    let mut d = asili(300.0);
    d.vx = 600.0;
    d.birak();
    while d.havada(16, 0.0, 0.0, 0.0, 450.0).is_none() {
        assert!(d.x <= 450.0);
    }
    assert_eq!(d.x, 450.0);
}

#[test]
fn rastgele_savurma_hep_yere_iner_ve_sinirda_kalir() {
    let mut r = Rng::new(3);
    for _ in 0..500 {
        let mut t = asili(r.next_f32() * 600.0);
        for _ in 0..40 {
            t.hedefle(r.next_f32() * 1000.0, r.next_f32() * 800.0);
            t.elde(16);
            assert!(t.aci.abs() <= EN_YATIK + 1e-3 && t.ayak() >= -0.01 && t.x.is_finite());
        }
        t.birak();
        let mut ms = 0;
        while t.havada(33, 0.0, 0.0, 0.0, 1000.0).is_none() {
            ms += 33;
            assert!(ms < 4000, "havada kaldı");
            assert!((0.0..=1000.0).contains(&t.x));
        }
    }
}

#[test]
fn ejderha_once_duser_sonra_kanatla_yumusak_iner() {
    const E: Beden = Beden { sarkac: 50.0, gogus: 60.0, gecikme: 0.09 };
    let ust = [34, 49, 56, 51, 38, 34];
    for h in [90.0f32, 200.0, 400.0, 700.0] {
        let mut t = Tutus::new(E, 400.0, 60.0 + h, 400.0, 60.0 + h);
        t.birak();
        let (mut ms, mut en_hizli, mut vh) = (0i64, 0.0f32, 0.0f32);
        let mut dususte = false;
        let carpma = loop {
            let kare = (ms.max(120) - 120) / 110 % 6;
            let a = kanat_ivmesi(ms, t.ayak(), t.vh, kanat_itisi(&ust, kare as usize));
            let c = t.havada(16, 0.0, a, 0.0, 2000.0);
            ms += 16;
            if ms <= 112 {
                dususte = t.vh < -150.0;
            }
            // Düşüş bir anda kesilmez: ivme 2,5 g'yi geçmez.
            assert!((t.vh - vh).abs() / 0.016 < 2.6 * YERCEKIMI || c.is_some(), "{h}: {vh} -> {}", t.vh);
            vh = t.vh;
            en_hizli = en_hizli.max(-t.vh);
            if let Some(c) = c {
                break c;
            }
            assert!(ms < 12_000, "{h}: havada kaldı, ayak {}", t.ayak());
        };
        assert!(dususte, "önce serbest düşmeliydi");
        // Alçaktan kanat ancak biraz frenler; yeterli yükseklikte iniş yumuşaktır.
        let sinir = if h < 150.0 { 0.75 * (2.0 * YERCEKIMI * h).sqrt() } else { 110.0 };
        assert!(carpma < sinir, "{h} px'ten sert indi: {carpma} (en hızlı {en_hizli})");
    }
}

#[test]
fn kanat_asagi_inerken_iter() {
    let ust = [34, 49, 56, 51, 38, 34];
    let i: Vec<f32> = (0..6).map(|k| kanat_itisi(&ust, k)).collect();
    assert!(i[0] > 0.0 && i[1] > 0.0 && i[3] < 0.0 && i[4] < 0.0);
    assert!(i.iter().sum::<f32>().abs() < 1e-4, "bir döngüde bedava yükselme yok");
    assert_eq!(kanat_itisi(&[5, 5, 5], 1), 0.0);
}

#[test]
fn kenara_dayali_yatik_govde_kendiliginden_hizlanmaz() {
    let mut t = asili(400.0);
    t.aci = 0.8;
    t.acisal = -4.0;
    let mut en_yuksek = t.h;
    for _ in 0..200 {
        if t.havada(16, 0.0, 0.0, 0.0, 380.0).is_some() {
            break;
        }
        en_yuksek = en_yuksek.max(t.h);
    }
    assert!(en_yuksek < 480.0, "duvarda bedava enerji: {en_yuksek}");
}
