//! The balloon and everybody who sits on something: whatever happens in between, nobody stays in the air.
mod common;
use common::Desk;
use kedi_core::behavior::together::Together;

fn begin(seed: u64) -> (Desk, Together) {
    let mut d = Desk::new(1000.0, 20, seed);
    let show = Together::new(&mut d.cats, "heat", None, 56.0, d.hi).unwrap();
    (d, show)
}

fn aboard(d: &Desk) -> usize {
    d.cats.iter().filter(|c| c.lift() > 5.0).count()
}

/// Runs on for a minute and a half; then everybody stands on the floor and no balloon is left.
fn ends_well(d: &mut Desk, what: &str) {
    for _ in 0..2600 {
        d.tick(None);
    }
    // It may lie in the bed by now, or ride on somebody: but not for ever.
    let mut down = vec![false; d.cats.len()];
    for _ in 0..2500 {
        d.tick(None);
        d.cats.iter().zip(&mut down).for_each(|(c, ok)| *ok |= c.lift() < 0.5 || c.inside() == Some("yatak"));
    }
    for (c, ok) in d.cats.iter().zip(down) {
        assert!(ok && c.inside() != Some("balloon"), "{what}: {} hangs at {} in {:?}", c.name, c.lift(), c.inside());
        assert!(c.sky().balloon.is_none(), "{what}: the balloon stays");
    }
}

#[test]
fn it_rises_over_the_screen_and_lets_everybody_out() {
    for seed in 1..=6 {
        let (mut d, mut show) = begin(seed);
        let (mut most, mut high) = (0, 0.0f32);
        for _ in 0..3600 {
            d.tick(Some(&mut show));
            most = most.max(aboard(&d));
            high = d.cats.iter().fold(high, |h, c| h.max(c.lift()));
        }
        assert!(most >= 4 && high > 80.0, "seed {seed}: {most} on board, {high} px high");
        ends_well(&mut d, &format!("seed {seed}"));
    }
}

#[test]
fn switched_off_or_called_away_at_any_moment_nobody_hangs() {
    for (n, at) in (0..24).map(|n| (n, 300 + n * 75)) {
        let (mut d, mut show) = begin(1 + n as u64 % 4);
        for _ in 0..at {
            d.tick(Some(&mut show));
        }
        let i = n % 5;
        match n % 3 {
            0 => {
                d.cats[3].set_active(false);
                d.cats[i].set_active(false);
                for _ in 0..100 {
                    d.tick(None);
                }
                d.cats[i].set_active(true);
                d.cats[3].set_active(true);
            }
            1 => d.cats[i].dene("yawn"),
            _ => d.cats.iter_mut().for_each(|c| c.shift_x(-40.0)),
        }
        ends_well(&mut d, &format!("case {n} at {at}"));
    }
}

/// Whoever gets into the basket goes over its rim: it is behind the front of the basket only from the highest point on.
#[test]
fn nobody_appears_in_the_basket_from_in_front_of_it() {
    use kedi_core::balloon::RIM;
    for seed in 1..=6 {
        let (mut d, mut show) = begin(seed);
        let mut came = vec![0; d.cats.len()];
        for _ in 0..1500 {
            let before: Vec<bool> = d.cats.iter().map(|c| c.inside() == Some("balloon")).collect();
            d.tick(Some(&mut show));
            for (i, c) in d.cats.iter().enumerate() {
                if c.inside() == Some("balloon") && !before[i] && !c.clip_name().starts_with("rim") {
                    came[i] += 1;
                    // The burner and the ones without a drawing for the rim sit down behind it when they are aboard already.
                    assert!(c.lift() > RIM * c.size_ratio() * 0.9, "seed {seed}: {} {} is in the basket at once, {} px up", c.name, c.clip_name(), c.lift());
                }
            }
        }
        assert!(came.iter().filter(|n| **n > 0).count() >= 4, "seed {seed}: {came:?}");
    }
}

#[test]
fn a_bird_flies_behind_the_basket() {
    let mut met = 0;
    for seed in 1..=6 {
        let (mut d, mut show) = begin(seed);
        for _ in 0..3000 {
            d.tick(Some(&mut show));
            let Some(b) = d.cats.iter().find_map(|c| c.sky().balloon.clone()).filter(|b| b.h > 60.0) else { continue };
            for c in d.cats.iter().filter(|c| c.is_airborne() && (c.x - b.x).abs() < 80.0 * b.k) {
                assert!(c.is_behind(), "seed {seed}: {} {} in front of the basket", c.name, c.clip_name());
                met += 1;
            }
        }
    }
    assert!(met > 50, "the bird never came near: {met}");
}

/// The balloon has the size the screen has room for, and stays on it.
#[test]
fn the_balloon_fits_on_every_screen() {
    use kedi_core::balloon::{Balloon, SIZES};
    let mut seen = std::collections::BTreeSet::new();
    for ceiling in [300.0, 330.0, 380.0, 440.0, 520.0, 700.0, 1000.0] {
        for width in [420.0, 700.0, 1900.0] {
            let mut d = Desk::new(width, 20, 3);
            d.cats.iter_mut().for_each(|c| c.set_ceiling(ceiling));
            let Ok(mut show) = Together::new(&mut d.cats, "heat", None, 56.0, d.hi) else { continue };
            for _ in 0..3600 {
                d.tick(Some(&mut show));
                let Some(b) = d.cats.iter().find_map(|c| c.sky().balloon.clone()) else { continue };
                seen.insert(b.size);
                // The wind takes it away over the top in the end.
                if d.cats.iter().any(|c| c.lift() > 30.0) {
                    assert!(b.top() <= ceiling * b.k.max(1.0) + 12.0, "ceiling {ceiling}, width {width}: size {}, top {}", b.size, b.top());
                }
            }
        }
    }
    assert!(seen.len() >= 4, "{seen:?} of {}, smallest {}", SIZES.len(), Balloon::tall(SIZES.len() - 1));
}
