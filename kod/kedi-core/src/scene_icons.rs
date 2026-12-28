//! Little pictures that recall a scene, for its button in the settings (drawn by `kod/araclar/scene_icons.py`).
use crate::pet::Thumb;
use std::collections::HashMap;
use std::sync::OnceLock;

macro_rules! icons {
    ($($name:literal),* $(,)?) => { &[$(($name, include_bytes!(concat!("../data/scene_icons/", $name, ".png")) as &[u8])),*] };
}

const FILES: &[(&str, &[u8])] = icons!["aim", "backnap", "button", "carry", "catch", "duel", "heat", "hello", "honk", "mount", "pile", "rough", "smokering", "snatch", "tailpull", "tails", "tease", "underwing", "wingnap", "yinyang"];

/// `scene`: the clip without its side. A scene that is not ours has no icon.
pub fn icon(scene: &str) -> Option<&'static Thumb> {
    static ALL: OnceLock<HashMap<&str, Thumb>> = OnceLock::new();
    ALL.get_or_init(|| {
        let read = |b: &[u8]| {
            let i = image::load_from_memory(b).expect("our own picture").to_rgba8();
            Thumb { w: i.width(), h: i.height(), rgba: i.into_raw() }
        };
        FILES.iter().map(|(n, b)| (*n, read(b))).collect()
    })
    .get(scene)
}
