mod common;

use common::close;
use leatwright::screw::Screw;
use std::f64::consts::PI;

#[test]
fn a_level_screw_holds_the_ring_below_the_top_of_its_core() {
    // laid level, every bucket fills to the top of the core: per turn that is the ring
    // between core and trough over one pitch, less the cap of the trough above the core
    let (ro, ri, pitch) = (1.0, 0.5, 1.2);
    let s = Screw::new(ro, ri, pitch, 3, 1e-9).unwrap();
    let theta = 2.0 * (ri / ro).acos();
    let cap = ro * ro / 2.0 * (theta - theta.sin());
    let want = pitch * (PI * (ro * ro - ri * ri) - cap);
    close(s.volume_per_turn(), want, 0.01);
}

#[test]
fn a_steeper_screw_holds_less() {
    let flat = Screw::new(1.0, 0.5, 2.0, 3, 15f64.to_radians()).unwrap();
    let steep = Screw::new(1.0, 0.5, 2.0, 3, 30f64.to_radians()).unwrap();
    assert!(steep.volume_per_turn() < flat.volume_per_turn());
}

#[test]
fn a_bigger_screw_holds_about_the_cube_of_its_size_more() {
    let small = Screw::usual(2.0).unwrap();
    let big = Screw::usual(3.0).unwrap();
    close(
        big.volume_per_turn() / small.volume_per_turn(),
        1.5_f64.powi(3),
        0.01,
    );
}

#[test]
fn the_usual_proportions() {
    let s = Screw::usual(2.4).unwrap();
    close(s.outer, 1.2, 1e-12);
    close(s.inner, 0.6, 1e-12);
    close(s.pitch, 2.88, 1e-12);
    assert_eq!(s.blades, 3);
    close(
        s.lean(),
        2.88 * 22f64.to_radians().tan() / (2.0 * PI),
        1e-12,
    );
    // a working screw fills a good part of its swept volume each turn
    let swept = PI * (1.2_f64.powi(2) - 0.36) * 2.88;
    let share = s.volume_per_turn() / swept;
    assert!(share > 0.2 && share < 0.6, "{share}");
}

#[test]
fn the_spill_level_is_below_the_top_of_the_core_on_a_slope() {
    let s = Screw::usual(2.0).unwrap();
    assert!(s.spill_level() < s.inner);
}

#[test]
fn screws_refuse_what_cannot_hold_water() {
    assert!(Screw::new(1.0, 1.2, 2.0, 3, 0.4).is_err());
    assert!(Screw::new(1.0, 0.5, 2.0, 0, 0.4).is_err());
    assert!(Screw::new(1.0, 0.5, 2.0, 3, 50f64.to_radians()).is_err());
    let err = Screw::new(1.0, 0.2, 6.0, 3, 35f64.to_radians()).unwrap_err();
    assert!(err.to_string().contains("too coarse"), "{err}");
}
