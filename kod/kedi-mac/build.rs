use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

include!("../embed_pets.rs");

fn main() {
    println!("cargo:rerun-if-changed=../embed_pets.rs");
    gomulu_zip_uret();
}
