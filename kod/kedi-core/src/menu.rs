//! The menu of the tray icon: what it looks like and what is under the mouse. The shell owns the window and the click.
//! It is a small copy of the settings window: the same colours, portraits, mode list and switches.
use crate::dil::t;
use crate::panel::view::{ACCENT, CARD, FAINT, FIELD, FIELD_HOVER, INK, LINE, ON_ACCENT, PICK, SIDE_BG, SOFT};
use crate::pet::Thumb;
use crate::typo::{fit, width, Canvas, Face};

/// One line of the menu. Texts are shown as they are (already translated).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Line,
    /// Something to press.
    Item(String),
    /// Something to press that stays on or off.
    Switch(String, bool),
    /// The pets with their portraits: (portrait, name, on).
    Pets(Vec<(Option<Thumb>, String, bool)>),
    /// A heading and a list of which one is chosen: (text, chosen).
    Pick(&'static str, Vec<(String, bool)>),
}

impl Row {
    /// The menu stays open after a press here, so that the change can be seen.
    pub fn stays_open(&self) -> bool {
        matches!(self, Row::Pets(_) | Row::Pick(..))
    }
}

const PAD: i32 = 10;
const ITEM_H: i32 = 32;
const LINE_H: i32 = 13;
const HEAD_H: i32 = 26;
const PICK_H: i32 = 26;
const LEFT: i32 = 14;
const TILE: (i32, i32) = (72, 78);
const GAP: i32 = 8;
const PER: usize = 4;
/// As wide as four portraits.
const LEAST: i32 = 2 * LEFT + PER as i32 * (TILE.0 + GAP) - GAP;
const SIZE: f32 = 13.5;

fn text_w(s: &str) -> i32 {
    width(s, SIZE, Face::Regular).ceil() as i32
}

fn menu_w(rows: &[Row]) -> i32 {
    rows.iter()
        .map(|r| match r {
            Row::Item(s) => text_w(s) + 2 * LEFT,
            Row::Switch(s, _) => text_w(s) + 2 * LEFT + 50,
            _ => 0,
        })
        .fold(LEAST, i32::max)
}

/// Where the parts of a row are, from its upper left corner: (x, y, width, height).
fn parts(r: &Row, w: i32) -> Vec<(i32, i32, i32, i32)> {
    match r {
        Row::Line => Vec::new(),
        Row::Item(_) | Row::Switch(..) => vec![(6, 0, w - 12, ITEM_H)],
        Row::Pets(v) => (0..v.len()).map(|i| (LEFT + (i % PER) as i32 * (TILE.0 + GAP), (i / PER) as i32 * (TILE.1 + GAP), TILE.0, TILE.1)).collect(),
        Row::Pick(_, v) => {
            let half = (w - 12) / 2;
            (0..v.len()).map(|i| (6 + (i % 2) as i32 * half, HEAD_H + (i / 2) as i32 * PICK_H, half, PICK_H)).collect()
        }
    }
}

fn row_h(r: &Row, w: i32) -> i32 {
    let end = parts(r, w).iter().map(|p| p.1 + p.3).max().unwrap_or(0);
    match r {
        Row::Line => LINE_H,
        Row::Pets(_) => end + GAP,
        _ => end,
    }
}

/// Size in units (pixels on a screen at 100 %).
pub fn size(rows: &[Row]) -> (i32, i32) {
    let w = menu_w(rows);
    (w, 2 * PAD + rows.iter().map(|r| row_h(r, w)).sum::<i32>())
}

/// What is there: (row, part of it). An item has only the part 0.
pub fn hit(rows: &[Row], x: i32, y: i32) -> Option<(usize, usize)> {
    let w = menu_w(rows);
    let mut top = PAD;
    for (i, r) in rows.iter().enumerate() {
        let h = row_h(r, w);
        if (top..top + h).contains(&y) {
            return parts(r, w).iter().position(|p| (p.0..p.0 + p.2).contains(&x) && (top + p.1..top + p.1 + p.3).contains(&y)).map(|j| (i, j));
        }
        top += h;
    }
    None
}

/// Opaque BGRA pixels at `s` pixels per unit: (pixels, width, height).
pub fn draw(rows: &[Row], over: Option<(usize, usize)>, s: f32) -> (Vec<u8>, i32, i32) {
    let (w, h) = size(rows);
    let mut c = Canvas::default();
    c.start(w as f32, h as f32, s, LINE);
    let px = 1.0 / s.max(1.0);
    c.round(px, px, w as f32 - 2.0 * px, h as f32 - 2.0 * px, 0.0, SIDE_BG);
    let mut top = PAD;
    for (i, r) in rows.iter().enumerate() {
        let y = top as f32;
        if let Row::Pick(head, _) = r {
            c.text(t(head), LEFT as f32, y + 12.0, 14.0, Face::Bold, INK);
        }
        if *r == Row::Line {
            c.round(LEFT as f32, y + 6.0, (w - 2 * LEFT) as f32, px, 0.0, LINE);
        }
        for (j, p) in parts(r, w).into_iter().enumerate() {
            let (x, y, pw, ph) = (p.0 as f32, y + p.1 as f32, p.2 as f32, p.3 as f32);
            let (mid, hover) = (y + ph / 2.0, over == Some((i, j)));
            if hover && !matches!(r, Row::Pets(_)) {
                c.round(x, y, pw, ph, 7.0, CARD);
            }
            match r {
                Row::Line => {}
                Row::Item(text) => c.text(text, LEFT as f32, mid, SIZE, Face::Regular, INK),
                Row::Switch(text, on) => {
                    c.text(text, LEFT as f32, mid, SIZE, Face::Regular, INK);
                    let (fill, knob) = if *on { (ACCENT, ON_ACCENT) } else { (FIELD_HOVER, INK) };
                    c.switch((w - LEFT) as f32 - 38.0, mid - 10.0, *on, fill, knob);
                }
                Row::Pets(v) => {
                    let (face, name, on) = &v[j];
                    let fill = if *on { PICK } else if hover { FIELD } else { CARD };
                    c.frame(x, y, pw, ph, 9.0, if *on || hover { ACCENT } else { LINE }, fill, if *on { 2.0 } else { 1.0 });
                    if let Some(face) = face {
                        c.portrait(face, (x + 8.0, y + 8.0, pw - 16.0, 46.0), (!on).then_some(fill));
                    }
                    let name = fit(name, 12.0, Face::Bold, pw - 8.0);
                    c.text(&name, x + (pw - width(&name, 12.0, Face::Bold)) / 2.0, y + 66.0, 12.0, Face::Bold, if *on { INK } else { SOFT });
                }
                Row::Pick(_, v) => {
                    let (text, on) = &v[j];
                    let x = x + 8.0;
                    c.frame(x, mid - 6.0, 12.0, 12.0, 6.0, if *on { ACCENT } else { FAINT }, SIDE_BG, 1.5);
                    if *on {
                        c.round(x + 3.0, mid - 3.0, 6.0, 6.0, 3.0, ACCENT);
                    }
                    c.text(&fit(text, 13.0, Face::Regular, pw - 36.0), x + 20.0, mid, 13.0, Face::Regular, if *on { INK } else { SOFT });
                }
            }
        }
        top += row_h(r, w);
    }
    (c.buf, c.w, c.h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_everything_that_can_be_pressed_and_nothing_else() {
        let pet = |n: &str| (None, n.to_string(), true);
        let m = vec![
            Row::Pets((0..5).map(|i| pet(&format!("p{i}"))).collect()),
            Row::Pick("Mod", vec![("one".into(), true), ("two".into(), false), ("three".into(), false)]),
            Row::Line,
            Row::Switch("s".into(), true),
            Row::Item("a".into()),
        ];
        let (w, h) = size(&m);
        let mut found = std::collections::BTreeSet::new();
        for y in 0..h {
            found.extend((0..w).filter_map(|x| hit(&m, x, y)));
        }
        let all: Vec<(usize, usize)> = (0..5).map(|j| (0, j)).chain((0..3).map(|j| (1, j))).chain([(3, 0), (4, 0)]).collect();
        assert_eq!(found.into_iter().collect::<Vec<_>>(), all);
        // The fifth pet begins a new line under the first one.
        assert_eq!(hit(&m, LEFT + 3, PAD + TILE.1 + GAP + 3), Some((0, 4)));
        // Between the headings there is nothing to press.
        assert_eq!(hit(&m, LEFT + 3, PAD + 2 * (TILE.1 + GAP) + 4), None);
        let (px, dw, dh) = draw(&m, Some((0, 0)), 1.5);
        assert_eq!(px.len(), (dw * dh * 4) as usize);
        assert_eq!((dw, dh), ((w as f32 * 1.5).round() as i32, (h as f32 * 1.5).round() as i32));
    }
}
