use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

include!("../embed_pets.rs");

fn main() {
    println!("cargo:rerun-if-changed=../embed_pets.rs");
    println!("cargo:rerun-if-changed=ikon/ikon.rc");
    println!("cargo:rerun-if-changed=ikon/ikon.ico");
    gomulu_zip_uret();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Başarısız olursa (rc.exe yoksa) ikonsuz derlenir, uygulama yine çalışır.
        let _ = embed_resource::compile("ikon/ikon.rc", embed_resource::NONE);
    }
}
