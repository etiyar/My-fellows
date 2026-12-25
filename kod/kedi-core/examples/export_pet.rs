//! Writes characters of the repository as `.karakter` files (used by android.yml for the release page).
//! cargo run --release -p kedi-core --example export_pet -- FOLDER bal ejderya
use kedi_core::karakter::export;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kediler");
    std::fs::create_dir_all(&a[0]).unwrap();
    for key in &a[1..] {
        let out = Path::new(&a[0]).join(format!("{key}.karakter"));
        export(&root, key, &out).unwrap();
        println!("{} {}", out.display(), std::fs::metadata(&out).unwrap().len());
    }
}
