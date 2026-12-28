use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Exe'ye gömülen karakterler. Yalnız bunlar paketlenir: depoda ya da yerelde başka karakter
/// (ör. yalnız kendi bilgisayarında duran bir karakter) olsa bile exe'ye girmez.
const GOMULU: &[&str] = &["hanim", "refik"];
/// Characters that the app offers for download (`.karakter` files on the release page, made in android.yml).
const TO_DOWNLOAD: &[&str] = &["bal", "ejderya", "berk"];

fn temel_dosyalar(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) {
    // Yalnız kedi.json, runtime.json ve sheets/*.png. Fotoğraf, taslak, not gibi hiçbir şey girmez.
    for ad in ["kedi.json", "paketler/temel/runtime.json"] {
        let p = dir.join(ad);
        if p.is_file() {
            out.push((format!("{rel}/{ad}"), p));
        }
    }
    let sheets = dir.join("paketler/temel/sheets");
    let mut pngler: Vec<_> = fs::read_dir(&sheets)
        .unwrap_or_else(|e| panic!("{} okunamadı: {e}", sheets.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("png"))
        .collect();
    pngler.sort();
    for p in pngler {
        let ad = p.file_name().unwrap().to_string_lossy().to_string();
        out.push((format!("{rel}/paketler/temel/sheets/{ad}"), p));
    }
}

fn gomulu_zip_uret() {
    let kediler = Path::new("../../kediler");
    println!("cargo:rerun-if-changed=../../kediler");
    let mut dosyalar = Vec::new();
    for k in GOMULU {
        let dir = kediler.join(k);
        if !dir.join("paketler/temel/runtime.json").is_file() {
            panic!("gömülecek karakter bulunamadı: {} (depodaki kediler/{k} klasörü eksik)", dir.display());
        }
        temel_dosyalar(&dir, k, &mut dosyalar);
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("varsayilan_karakterler.zip");
    let f = fs::File::create(&out).unwrap();
    let mut z = zip::ZipWriter::new(f);
    // Sabit zaman damgası: aynı girdiden aynı zip çıkar.
    let opt = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    // Paket özeti (FNV-1a, 64 bit): kurulu telefonda paketlerin yenilenip yenilenmeyeceğini belirler.
    let mut ozet: u64 = 0xcbf2_9ce4_8422_2325;
    for (ad, yol) in &dosyalar {
        for b in ad.bytes().chain(fs::read(yol).unwrap()) {
            ozet = (ozet ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!("cargo:rustc-env=PAKET_OZETI={ozet:016x}");
    for (ad, yol) in &dosyalar {
        z.start_file(ad.as_str(), opt).unwrap();
        z.write_all(&fs::read(yol).unwrap()).unwrap();
    }
    z.finish().unwrap();
}

/// The list of characters to download: key, name, size and the sitting picture for its card, as one JSON text.
fn catalogue() {
    let mut out = Vec::new();
    for key in TO_DOWNLOAD {
        let dir = Path::new("../../kediler").join(key);
        let read = |p: &str| fs::read(dir.join(p)).unwrap_or_else(|e| panic!("{key}/{p}: {e}"));
        let json = |p: &str| serde_json::from_slice::<serde_json::Value>(&read(p)).unwrap();
        let (pet, pack) = (json("kedi.json"), json("paketler/temel/runtime.json"));
        let sit = &pack["clips"]["sit_breath"];
        let sheet = read(&format!("paketler/temel/{}", sit["sheet"].as_str().unwrap()));
        let bytes: u64 = fs::read_dir(dir.join("paketler/temel/sheets")).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).sum();
        let hex: String = sheet.iter().map(|b| format!("{b:02x}")).collect();
        out.push(serde_json::json!({
            "key": key, "name": pet["name"], "mb": (bytes as f64 / 1e6).ceil() as u64,
            "w": sit["frame_w"], "h": sit["frame_h"], "sheet": hex,
        }));
    }
    let to = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("catalogue.json");
    fs::write(to, serde_json::Value::Array(out).to_string()).unwrap();
}

fn main() {
    gomulu_zip_uret();
    catalogue();
}
