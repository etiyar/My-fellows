//! Cuts a big picture into tiles and says which of them have changed. A pet that flies moves a few of them; the rest of the
//! screen need not be handed to the system again.
use crate::desk::Picture;

pub const SIDE: i32 = 256;

/// A tile that looks different now. Rows count from the bottom, because the picture grows upwards.
pub struct Tile {
    pub col: i32,
    pub row: i32,
    pub w: i32,
    pub h: i32,
    /// None: there is nothing on it any more.
    pub bgra: Option<Vec<u8>>,
}

#[derive(Default)]
pub struct Tiles {
    last: Option<Picture>,
}

/// Row `y` from the bottom between columns `x0` and `x1`; None above the picture.
fn line(p: &Picture, y: i32, x0: i32, x1: i32) -> Option<&[u8]> {
    let start = (p.h - 1 - y).max(-1) * p.w * 4;
    (y < p.h && x1 <= p.w).then(|| &p.bgra[(start + x0 * 4) as usize..(start + x1 * 4) as usize])
}

fn is_empty(l: Option<&[u8]>) -> bool {
    l.is_none_or(|l| l.iter().all(|b| *b == 0))
}

impl Tiles {
    /// Everything counts as new again (the width of the screen has changed).
    pub fn forget(&mut self) {
        self.last = None;
    }

    pub fn changed(&mut self, p: Picture) -> Vec<Tile> {
        let last = self.last.take().filter(|l| l.w == p.w);
        let rows = p.h.max(last.as_ref().map_or(0, |l| l.h));
        let mut out = Vec::new();
        for (row, y0) in (0..rows).step_by(SIDE as usize).enumerate() {
            for (col, x0) in (0..p.w).step_by(SIDE as usize).enumerate() {
                let (x1, y1) = ((x0 + SIDE).min(p.w), y0 + SIDE);
                let same = |y: i32| match (last.as_ref().and_then(|l| line(l, y, x0, x1)), line(&p, y, x0, x1)) {
                    (Some(a), Some(b)) => a == b,
                    (a, b) => is_empty(a) && is_empty(b),
                };
                if (y0..y1.min(rows)).all(same) {
                    continue;
                }
                let w = x1 - x0;
                let bgra = (!(y0..y1).all(|y| is_empty(line(&p, y, x0, x1)))).then(|| {
                    let mut out = vec![0u8; (w * SIDE * 4) as usize];
                    for (k, to) in out.chunks_mut((w * 4) as usize).enumerate() {
                        if let Some(from) = line(&p, y1 - 1 - k as i32, x0, x1) {
                            to.copy_from_slice(from);
                        }
                    }
                    out
                });
                out.push(Tile { col: col as i32, row: row as i32, w, h: SIDE, bgra });
            }
        }
        self.last = Some(p);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: i32, h: i32, dots: &[(i32, i32)]) -> Picture {
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for (x, up) in dots {
            bgra[(((h - 1 - up) * w + x) * 4) as usize] = 9;
        }
        Picture { x: 0, y: 0, w, h, bgra }
    }

    #[test]
    fn only_what_has_changed_is_handed_over() {
        let mut t = Tiles::default();
        let places = |v: &[Tile]| v.iter().map(|t| (t.col, t.row, t.bgra.is_some())).collect::<Vec<_>>();
        let first = t.changed(picture(600, 300, &[(5, 3), (599, 299)]));
        assert_eq!(places(&first), [(0, 0, true), (2, 1, true)]);
        assert_eq!((first[1].w, first[1].h), (600 - 512, SIDE));
        // Where the dot is: column 5, three rows above the lower edge.
        assert_eq!(first[0].bgra.as_ref().unwrap()[(((SIDE - 1 - 3) * SIDE + 5) * 4) as usize], 9);
        assert!(t.changed(picture(600, 300, &[(5, 3), (599, 299)])).is_empty());
        // A lower picture: the dot on the floor stays, the one high up is gone.
        assert_eq!(places(&t.changed(picture(600, 100, &[(5, 3)]))), [(2, 1, false)]);
        // A higher one again changes nothing by itself.
        assert!(t.changed(picture(600, 900, &[(5, 3)])).is_empty());
        // Another screen: from the beginning.
        assert_eq!(places(&t.changed(picture(400, 100, &[(5, 3)]))), [(0, 0, true)]);
        t.forget();
        assert_eq!(t.changed(picture(400, 100, &[(5, 3)])).len(), 1);
    }
}
