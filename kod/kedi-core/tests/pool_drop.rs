//! Let go over the paddling pool: a splash, out again at once, a short run, shaking and licking itself dry.
mod common;
use common::Desk;

#[test]
fn whoever_falls_into_the_pool_splashes_gets_out_and_dries() {
    for i in 0..5 {
        for (width, seed) in [(1400.0, 3), (700.0, 1), (455.0, 2)] {
            let mut d = Desk::with_objects(width, 30, seed);
            (0..5).filter(|j| *j != i).for_each(|j| d.cats[j].set_active(false));
            for _ in 0..50 {
                d.tick(None);
            }
            let Some(pool) = d.world.objs.iter().find(|o| o.id == "havuz").map(|o| o.x) else { continue };
            let x = d.cats[i].x;
            d.cats[i].grab(x, 60.0);
            for q in 0..90 {
                d.cats[i].drag_to(x + (pool - x) * (q as f32 / 59.0).min(1.0), 160.0);
                d.tick(None);
            }
            d.cats[i].let_go();
            let (mut wet, mut out, mut shaken) = (false, false, false);
            for _ in 0..500 {
                d.tick(None);
                let c = &d.cats[i];
                wet |= c.inside() == Some("havuz");
                out |= wet && c.inside().is_none() && c.lift() < 0.5;
                shaken |= c.shiver() != 0.0 || c.clip_name().starts_with("tail");
                assert!(!wet || !c.is_carried(), "{} hangs", c.name);
            }
            assert!(wet && out && shaken, "{} width {width}: wet {wet}, out {out}, shaken {shaken}", d.cats[i].name);
        }
    }
}
