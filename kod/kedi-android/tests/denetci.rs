//! Sanal denetçi: ekransız, hızlı simülasyonla davranış hatalarını sayar.
//! Çalıştır: cargo test -p kedi-android --release --test denetci -- --ignored --nocapture
use kedi_android::Engine;
use std::collections::HashMap;

fn ayir(s: &str) -> Vec<(String, f32)> {
    s.split(' ').map(|p| {
        let (_, r) = p.split_once(':').unwrap();
        let (c, x) = r.split_once('@').unwrap();
        (c.to_string(), x.parse().unwrap())
    }).collect()
}
fn yon(c: &str) -> Option<char> {
    if c.ends_with("_left") { Some('L') } else if c.ends_with("_right") { Some('R') } else { None }
}
fn hareketli(c: &str) -> bool { c.starts_with("walk") || c.starts_with("run") || c.starts_with("stalk") }

/// Hızlı kapı: her sürümde çalışır. Büyük kusurlar (ışınlanma, takılma, çift tüy, aşırı çakışma) testi kırar.
#[test]
fn hizli_denetim_esikleri_asilmaz() {
    let r = kos(3, 1);
    assert_eq!(r.isinlanma, 0, "kediler isinlandi");
    assert_eq!(r.takili, 0, "bir hareket takildi");
    assert_eq!(r.cift_tuy, 0, "tek dokunusta iki tuy");
    assert_eq!(r.geri, 0, "kedi yuzunun ters yonune kaydi");
    assert_eq!(r.donussuz, 0, "kedi donus klibi olmadan yon degistirdi");
    // Olculen: 40 saatte 488 (saatte 12). Artarsa kirilir, sifira indirmek acik is.
    assert!(r.yerinde <= 3 * 25, "yerinde yuruyen cok: {}", r.yerinde);
    assert!(r.ic_ice_yuzde < 8.0, "kediler cok ic ice: %{:.2}", r.ic_ice_yuzde);
}

#[test]
#[ignore]
fn denetle() {
    let n = std::env::var("DENETIM_TOHUM").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    kos(n, 2);
}

struct Rapor { isinlanma: u32, takili: u32, cift_tuy: u32, ic_ice_yuzde: f64, yerinde: u32, geri: u32, donussuz: u32 }

fn kos(tohum_sayisi: u32, saat: u32) -> Rapor {
    let mut sayac: HashMap<&str, u32> = HashMap::new();
    let mut ornek: HashMap<&str, Vec<String>> = HashMap::new();
    let mut gecis: HashMap<String, u32> = HashMap::new();
    let mut ikili: HashMap<String, u32> = HashMap::new();
    let mut kova: HashMap<i32, u32> = HashMap::new();
    let mut toplam = 0u64;
    let mut kareli: HashMap<String, u32> = HashMap::new(); // GECIS_TSV: klip#kare > klip#kare
    let mut tuy_tek = (0u32, 0u32); // dokunuş, iki tüy görülen
    for tohum in 0..tohum_sayisi {
        let d = tempfile::tempdir().unwrap();
        let mut e = Engine::new(d.path(), 1200, 2608, 3, 120, "yatak,mama,su,kutu,direk", 35).unwrap();
        let (_, sh) = e.strip_size();
        let ust = 2608 - sh - 120;
        let mut onceki: Vec<(String, f32)> = Vec::new();
        let mut onceki_kare: Vec<String> = Vec::new();
        let mut ayni_ms = vec![0i64; 2];
        let mut yerinde_ms = vec![0i64; 2];
        for i in 0..(saat * 3600 * 1000 / 80) as u32 {
            // rastgele dokunuş: bazen boşluğa (tüy), bazen şeride
            if std::env::var("NOTAP").is_err() && i % 400 == 137 + tohum {
                let x = ((i * 7919 + tohum * 131) % 1100 + 50) as f32;
                let y = if (i / 400) % 2 == 0 { ust as f32 - 300.0 } else { (ust + sh - 60) as f32 };
                let once = (e.feather_at(0).is_some(), e.feather_at(1).is_some());
                e.touch(x, y);
                if y < ust as f32 {
                    tuy_tek.0 += 1;
                    if once.0 == false && e.feather_at(1).is_some() { tuy_tek.1 += 1; }
                }
            }
            e.step(80);
            toplam += 1;
            let simdi: Vec<String> = e.durum_ayrinti().split(' ').map(|p| p.split('@').next().unwrap().to_string()).collect();
            for (a, b) in onceki_kare.iter().zip(&simdi) {
                let ((ad, a), (_, b)) = (a.split_once(':').unwrap(), b.split_once(':').unwrap());
                if a.split('#').next() != b.split('#').next() { *kareli.entry(format!("{ad}\t{a}\t{b}")).or_default() += 1; }
            }
            onceki_kare = simdi;
            let v = ayir(&e.durum());
            let mut bayrak = |k: &'static str, s: String| {
                *sayac.entry(k).or_default() += 1;
                let l = ornek.entry(k).or_default();
                if l.len() < 3 { l.push(format!("t={}dk {}", toplam * 80 / 60000, s)); }
            };
            if v.len() == onceki.len() {
                for (k, (c, x)) in v.iter().enumerate() {
                    let (pc, px) = &onceki[k];
                    // The drawn way in ends and the way out starts 122 px from the box, in the drawing itself: the pet does not
                    // move on the screen, only the point it is drawn from changes, and by exactly this much.
                    let climb = pc.starts_with("boxin") && (c.starts_with("sit") || c.starts_with("turn")) || c.starts_with("boxout") && !pc.starts_with("walk");
                    let jump = (x - px).abs() - if climb { 122.0 } else { 0.0 };
                    if jump.abs() > if climb { 3.0 } else { 45.0 } && !c.starts_with("fly") && !pc.starts_with("fly") { bayrak("isinlanma", format!("{pc}->{c} {px:.0}->{x:.0}")); }
                    // Yürüme klibi oynarken yerinde saymak ve yüzüne ters yöne kaymak.
                    if (c.starts_with("walk") || c.starts_with("run")) && c == pc {
                        let dx = x - px;
                        if dx.abs() < 0.05 { yerinde_ms[k] += 80; } else { yerinde_ms[k] = 0; }
                        if yerinde_ms[k] == 480 { bayrak("yerinde_yuruyen", format!("{c} @{x:.0}")); }
                        if (c.ends_with("_left") && dx > 0.3) || (c.ends_with("_right") && dx < -0.3) { bayrak("geri_kayan", format!("{c} dx={dx:.1}")); }
                    } else { yerinde_ms[k] = 0; }
                    if pc != c {
                        *gecis.entry(format!("{pc} > {c}")).or_default() += 1;
                        if let (Some(a), Some(b)) = (yon(pc), yon(c)) {
                            if a != b && !pc.starts_with("turn") && !c.starts_with("turn") && !pc.starts_with("pair") && !c.starts_with("pair") {
                                bayrak("yon_degisimi_donussuz", format!("{pc}->{c}"));
                            }
                        }
                        ayni_ms[k] = 0;
                    } else { ayni_ms[k] += 80; }
                    if ayni_ms[k] > 90_000 && !c.starts_with("sleep") && !c.starts_with("lie") && !c.starts_with("sit") {
                        bayrak("takili", format!("{c} 90 sn"));
                        ayni_ms[k] = 0;
                    }
                }
                if v.len() >= 2 {
                    let dx = (v[0].1 - v[1].1).abs();
                    let h = hareketli(&v[0].0) || hareketli(&v[1].0);
                    if dx < 32.0 && !h && !v[0].0.starts_with("pair") { let mut a = [v[0].0.split('_').next().unwrap(), v[1].0.split('_').next().unwrap()]; a.sort(); *ikili.entry(a.join("+")).or_default() += 1; *kova.entry(((v[0].1 + v[1].1) / 2.0 / 40.0) as i32 * 40).or_default() += 1; bayrak("ic_ice_duran", format!("{} + {} dx={dx:.0}", v[0].0, v[1].0)); }
                    if dx < 40.0 && h { bayrak("ic_ice_yuruyen", format!("{} + {} dx={dx:.0}", v[0].0, v[1].0)); }
                }
            }
            onceki = v;
        }
    }
    if let Ok(yol) = std::env::var("GECIS_TSV") {
        let mut g: Vec<String> = kareli.iter().map(|(k, n)| format!("{k}\t{n}")).collect(); g.sort();
        std::fs::write(yol, g.join("\n")).unwrap();
    }
    println!("\n=== DENETIM RAPORU ({:.1} saat simulasyon) ===", toplam as f32 * 0.08 / 3600.0);
    println!("dokunus basina iki tuy: {} / {}", tuy_tek.1, tuy_tek.0);
    let mut k: Vec<_> = sayac.iter().collect(); k.sort();
    for (a, n) in k { println!("{a}: {n}  (%{:.3} kare)  ornek: {:?}", *n as f64 * 100.0 / toplam as f64, ornek[a]); }
    let mut g: Vec<_> = gecis.into_iter().collect(); g.sort_by_key(|a| std::cmp::Reverse(a.1));
    let mut q: Vec<_> = ikili.into_iter().collect(); q.sort_by_key(|a| std::cmp::Reverse(a.1));
    println!("--- ic ice duran ciftler");
    for (a, n) in q.iter().take(14) { println!("{n:6} {a}"); }
    let mut kk: Vec<_> = kova.into_iter().collect(); kk.sort();
    println!("--- x kovasi {:?}", kk);
    println!("--- en sik gecisler");
    for (a, n) in g.iter().take(25) { println!("{n:6} {a}"); }
    let n = |k: &str| sayac.get(k).copied().unwrap_or(0);
    Rapor { isinlanma: n("isinlanma"), takili: n("takili"), cift_tuy: tuy_tek.1, ic_ice_yuzde: n("ic_ice_duran") as f64 * 100.0 / toplam as f64, yerinde: n("yerinde_yuruyen"), geri: n("geri_kayan"), donussuz: n("yon_degisimi_donussuz") }
}


/// Test modunda iki kedi aynı yatağa ya da objeye aynı anda gitmemeli.
#[test]
fn test_modunda_ayni_objeye_yigilma_az() {
    let mut yigin = 0u32;
    let mut toplam = 0u32;
    for tohum in 0..4u32 {
        let d = tempfile::tempdir().unwrap();
        let mut e = Engine::new(d.path(), 1200, 2608, 3, 120, "yatak,mama,su,kutu,direk", 35).unwrap();
        e.set_demo(true);
        for i in 0..(1800 * 1000 / 80) {
            e.step(80);
            let v = ayir(&e.durum());
            let lie = |c: &str| c.starts_with("lie") || c.starts_with("sleep");
            if v.len() >= 2 && lie(&v[0].0) && lie(&v[1].0) && (v[0].1 - v[1].1).abs() < 30.0 { yigin += 1; }
            toplam += 1;
            let _ = (tohum, i);
        }
    }
    assert!((yigin as f64) * 100.0 / (toplam as f64) < 3.0, "iki kedi ayni yerde uyuyor: {yigin}/{toplam}");
}
