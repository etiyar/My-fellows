//! The speed gate. It runs first in `gonder_oncesi.py`: a slow engine drains the computer of the user, and makes every other
//! test slow too. The time is compared with a fixed piece of work on the same machine, so a slow machine is no excuse.
mod common;
use common::Desk;
use std::time::Instant;

/// How much longer than the yardstick an hour of five pets may take. Measured: see the message of the test (`--nocapture`).
/// Twice what was measured in 0.21 (29). Raise it only for something the user can see, and say so in `docs/kararlar.md`.
const LIMIT: f64 = 60.0;

/// Work that never changes: mixes numbers over a table.
fn yardstick() -> u64 {
    let mut t = vec![0u32; 1 << 14];
    let mut x = 0x9E37_79B9u32;
    for i in 0..40_000_000usize {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let j = (x as usize ^ i) & (t.len() - 1);
        t[j] = t[j].wrapping_add(x);
    }
    t.iter().map(|v| *v as u64).sum()
}

fn quickest(mut work: impl FnMut()) -> f64 {
    (0..3)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}

#[test]
fn an_hour_with_five_pets_takes_no_longer_than_it_did() {
    let unit = quickest(|| {
        std::hint::black_box(yardstick());
    });
    let mut d = Desk::with_objects(1920.0, 30, 7);
    // Twenty minutes, three times: each one goes on where the last one ended.
    let hour = quickest(|| {
        for _ in 0..20 * 60 * 25 {
            d.tick(None);
        }
    }) * 3.0;
    let ratio = hour / unit;
    println!("one hour {hour:.2} s, yardstick {unit:.3} s, ratio {ratio:.1}, limit {LIMIT}");
    assert!(ratio < LIMIT, "the engine got slow: ratio {ratio:.1}, limit {LIMIT}. Look for work that is done on every tick though nobody needs it");
}
