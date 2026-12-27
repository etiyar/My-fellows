//! Pictures of the big scenes that belong to nobody's pack: parcels, parachutes, gifts, the box that lands on a head
//! (data/efektler/props.png, made by kod/uretim/objeler/props.py). Who does what with them is in `behavior/show.rs`.
use std::sync::OnceLock;

pub const CELL: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pic {
    Canopy,
    CanopySinks,
    CanopyLies,
    Parcel,
    ParcelOpen,
    Fish,
    Mouse,
    Bone,
    Stick,
    Corn,
    Chili,
    HeadBox,
    HeadBoxBent,
    HeadBoxFlat,
    ParcelFlat,
    /// The big box to climb into: all of it, and the front wall alone.
    Carton,
    CartonFront,
    CartonFlat,
}

/// A thing in the picture: the middle of its lower edge, in game px over the floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub pic: Pic,
    pub x: f32,
    pub h: f32,
    pub flip: bool,
    /// 0 to 100.
    pub shown: u32,
    /// In front of the pets, or behind them.
    pub front: bool,
}

fn sheet() -> &'static (Vec<u8>, u32) {
    static S: OnceLock<(Vec<u8>, u32)> = OnceLock::new();
    S.get_or_init(|| {
        let i = image::load_from_memory(include_bytes!("../data/efektler/props.png")).expect("our own picture").to_rgba8();
        let w = i.width();
        (i.into_raw(), w)
    })
}

/// Width and height of a picture.
pub fn dims(pic: Pic) -> (u32, u32) {
    match pic {
        Pic::Carton | Pic::CartonFront | Pic::CartonFlat => crate::objeler::def("kutu").map_or((1, 1), |d| (d.frame_w, d.frame_h)),
        _ => (CELL, CELL),
    }
}

/// The colour of one pixel of a picture.
pub fn pixel(pic: Pic, x: u32, y: u32) -> [u8; 4] {
    if matches!(pic, Pic::Carton | Pic::CartonFront | Pic::CartonFlat) {
        let Some(d) = crate::objeler::def("kutu") else { return [0; 4] };
        return match pic {
            Pic::CartonFront if y < d.front_y.unwrap_or(0) => [0; 4],
            // Pressed down to a quarter of its height.
            Pic::CartonFlat => (d.frame_h - 1 - y).checked_mul(4).filter(|u| *u < d.frame_h).map_or([0; 4], |u| d.pixel(0, x, d.frame_h - 1 - u)),
            _ => d.pixel(0, x, y),
        };
    }
    let (px, w) = sheet();
    let i = ((y * w + pic as u32 * CELL + x) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

/// One picture on the screen: `foot` is the middle of its lower edge.
pub fn draw(out: &mut [u8], w: u32, h: u32, pic: Pic, foot: (f32, f32), s: f32) {
    let (pw, ph) = dims(pic);
    let at = ((foot.0 - pw as f32 / 2.0 * s).round() as i32, (foot.1 - ph as f32 * s).round() as i32);
    crate::scene::blit(out, w, h, at, s, (pw, ph), (0, ph), 100, &|x, y| pixel(pic, x, y));
}
