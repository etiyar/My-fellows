//! The menu of the tray icon: what it looks like and what is under the mouse. The shell owns the window and the click.
use crate::dil::t;
use crate::typo::{width, Canvas, Face, Rgb};

/// One line of the menu. Texts are shown as they are (already translated).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Line,
    /// Something to press: (text, ticked).
    Item(String, bool),
    /// A heading and buttons under it that stay on or off: (text, on). What does not fit goes to the next line.
    Tags(&'static str, Vec<(String, bool)>),
}

const BACK: Rgb = (30, 30, 34);
const EDGE: Rgb = (62, 62, 70);
const HOVER: Rgb = (52, 52, 59);
const INK: Rgb = (236, 236, 240);
const SOFT: Rgb = (150, 150, 160);
const ACCENT: Rgb = (242, 140, 40);
const ON_ACCENT: Rgb = (28, 20, 12);

const PAD: i32 = 8;
const ITEM_H: i32 = 32;
const LINE_H: i32 = 11;
const HEAD_H: i32 = 26;
const TAG_H: i32 = 26;
const GAP: i32 = 6;
const LEFT: i32 = 14;
const LEAST: i32 = 268;
const SIZE: f32 = 13.5;
const TAG: f32 = 12.5;

fn text_w(s: &str, size: f32, face: Face) -> i32 {
    width(s, size, face).ceil() as i32
}

fn menu_w(rows: &[Row]) -> i32 {
    rows.iter()
        .map(|r| match r {
            Row::Line => 0,
            Row::Item(s, _) => text_w(s, SIZE, Face::Regular) + LEFT + 44,
            Row::Tags(_, v) => v.iter().map(|d| text_w(&d.0, TAG, Face::Bold) + 22 + 2 * LEFT).max().unwrap_or(0),
        })
        .fold(LEAST, i32::max)
}

/// Where the buttons of a line are: (x, y, width).
fn tags(v: &[(String, bool)], w: i32) -> Vec<(i32, i32, i32)> {
    let (mut x, mut y) = (LEFT, HEAD_H);
    v.iter()
        .map(|(s, _)| {
            let b = text_w(s, TAG, Face::Bold) + 22;
            if x > LEFT && x + b > w - LEFT {
                (x, y) = (LEFT, y + TAG_H + GAP);
            }
            let place = (x, y, b);
            x += b + GAP;
            place
        })
        .collect()
}

fn row_h(r: &Row, w: i32) -> i32 {
    match r {
        Row::Line => LINE_H,
        Row::Item(..) => ITEM_H,
        Row::Tags(_, v) => tags(v, w).last().map_or(0, |b| b.1 + TAG_H + GAP),
    }
}

/// Size in units (pixels on a screen at 100 %).
pub fn size(rows: &[Row]) -> (i32, i32) {
    let w = menu_w(rows);
    (w, 2 * PAD + rows.iter().map(|r| row_h(r, w)).sum::<i32>())
}

/// What is there: (row, button). An item has only the button 0.
pub fn hit(rows: &[Row], x: i32, y: i32) -> Option<(usize, usize)> {
    let w = menu_w(rows);
    let mut top = PAD;
    for (i, r) in rows.iter().enumerate() {
        let h = row_h(r, w);
        if (top..top + h).contains(&y) {
            return match r {
                Row::Line => None,
                Row::Item(..) => Some((i, 0)),
                Row::Tags(_, v) => tags(v, w).iter().position(|b| (b.0..b.0 + b.2).contains(&x) && (top + b.1..top + b.1 + TAG_H).contains(&y)).map(|j| (i, j)),
            };
        }
        top += h;
    }
    None
}

/// Opaque BGRA pixels at `s` pixels per unit: (pixels, width, height).
pub fn draw(rows: &[Row], over: Option<(usize, usize)>, s: f32) -> (Vec<u8>, i32, i32) {
    let (w, h) = size(rows);
    let mut c = Canvas::default();
    c.start(w as f32, h as f32, s, EDGE);
    let px = 1.0 / s.max(1.0);
    c.round(px, px, w as f32 - 2.0 * px, h as f32 - 2.0 * px, 0.0, BACK);
    let mut top = PAD;
    for (i, r) in rows.iter().enumerate() {
        let y = top as f32;
        match r {
            Row::Line => c.round(LEFT as f32, y + 5.0, (w - 2 * LEFT) as f32, px, 0.0, EDGE),
            Row::Item(text, ticked) => {
                let mid = y + ITEM_H as f32 / 2.0;
                if over == Some((i, 0)) {
                    c.round(6.0, y, w as f32 - 12.0, ITEM_H as f32, 6.0, HOVER);
                }
                c.text(text, LEFT as f32, mid, SIZE, Face::Regular, INK);
                if *ticked {
                    let x = (w - LEFT) as f32 - 12.0;
                    c.stroke((x, mid), (x + 4.0, mid + 4.0), 1.8, ACCENT);
                    c.stroke((x + 4.0, mid + 4.0), (x + 11.0, mid - 4.0), 1.8, ACCENT);
                }
            }
            Row::Tags(head, v) => {
                c.text(t(head), LEFT as f32, y + 11.0, 12.0, Face::Regular, SOFT);
                for (j, ((text, on), b)) in v.iter().zip(tags(v, w)).enumerate() {
                    let (bx, by, bw) = (b.0 as f32, y + b.1 as f32, b.2 as f32);
                    let fill = if *on { ACCENT } else if over == Some((i, j)) { EDGE } else { HOVER };
                    c.round(bx, by, bw, TAG_H as f32, 7.0, fill);
                    c.text(text, bx + 11.0, by + TAG_H as f32 / 2.0, TAG, Face::Bold, if *on { ON_ACCENT } else { INK });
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
    fn finds_items_and_buttons_but_no_lines_and_headings() {
        let m = vec![Row::Item("a".into(), false), Row::Line, Row::Tags("Mod", vec![("one".into(), true), ("two".into(), false)])];
        assert_eq!(hit(&m, 30, PAD + 3), Some((0, 0)));
        assert_eq!(hit(&m, 30, PAD + ITEM_H + 4), None);
        let y = PAD + ITEM_H + LINE_H;
        assert_eq!(hit(&m, LEFT + 3, y + 4), None);
        assert_eq!(hit(&m, LEFT + 3, y + HEAD_H + 4), Some((2, 0)));
        let second = tags(&[("one".into(), true), ("two".into(), false)], LEAST)[1];
        assert_eq!(hit(&m, second.0 + 3, y + HEAD_H + 4), Some((2, 1)));
        let (px, w, h) = draw(&m, Some((0, 0)), 1.5);
        assert_eq!(px.len(), (w * h * 4) as usize);
        assert_eq!((w, h), ((LEAST as f32 * 1.5).round() as i32, (size(&m).1 as f32 * 1.5).round() as i32));
    }
}
