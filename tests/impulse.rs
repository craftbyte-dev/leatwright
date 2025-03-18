mod common;

use common::close;
use leatwright::impulse::{Impulse, FLAT_PADDLE};

#[test]
fn the_jet_comes_from_the_head() {
    let w = Impulse::undershot(2.0, 1.5, 0.4, 1.0).unwrap();
    close(w.jet_speed(), 0.9 * (2.0_f64 * 9.806_65).sqrt(), 1e-12);
    close(w.jet_depth(0.6), 0.6 / (1.5 * w.jet_speed()), 1e-12);
    close(
        w.best_rpm() * std::f64::consts::TAU / 60.0 * 2.0,
        w.jet_speed() / 2.0,
        1e-12,
    );
}

#[test]
fn an_undershot_wheel_manages_about_a_third() {
    let w = Impulse::undershot(2.0, 1.5, 0.4, 1.0).unwrap();
    let p = w.perform(0.8, w.best_rpm()).unwrap();
    assert!(p.efficiency > 0.2 && p.efficiency < 0.4, "{}", p.efficiency);
    // with no slip it would be half the jet's energy times the paddle share
    let ideal = 0.5 * 0.81 * FLAT_PADDLE * 0.97;
    assert!(p.efficiency < ideal);
    assert_eq!(p.weight_power, 0.0);
}

#[test]
fn a_poncelet_wheel_does_far_better_on_the_same_fall() {
    let flat = Impulse::undershot(2.0, 1.5, 0.4, 1.0).unwrap();
    let curved = Impulse::poncelet(2.0, 1.5, 0.4, 1.0).unwrap();
    let pf = flat.perform(0.8, flat.best_rpm()).unwrap();
    let pc = curved.perform(0.8, curved.best_rpm()).unwrap();
    assert!(
        pc.efficiency > 0.5 && pc.efficiency < 0.7,
        "{}",
        pc.efficiency
    );
    assert!(pc.efficiency > 1.8 * pf.efficiency);
}

#[test]
fn half_the_jet_speed_is_best() {
    let w = Impulse::poncelet(1.8, 1.2, 0.5, 1.4).unwrap();
    let best = w.perform(0.7, w.best_rpm()).unwrap();
    for f in [0.6, 0.8, 1.2, 1.4] {
        assert!(w.perform(0.7, w.best_rpm() * f).unwrap().shaft_power < best.shaft_power);
    }
}

#[test]
fn slip_under_the_blades_is_wasted() {
    let w = Impulse::undershot(2.0, 1.5, 0.4, 1.0).unwrap();
    let loose = Impulse { gap: 0.06, ..w };
    let (a, b) = (
        w.perform(0.5, 6.0).unwrap(),
        loose.perform(0.5, 6.0).unwrap(),
    );
    assert!(b.overflow > a.overflow);
    assert!(b.shaft_power < a.shaft_power);
}

#[test]
fn short_blades_spill_the_run_up() {
    let deep = Impulse::poncelet(2.0, 1.5, 0.6, 2.0).unwrap();
    let shallow = Impulse { depth: 0.1, ..deep };
    let (a, b) = (
        deep.perform(0.3, 3.0).unwrap(),
        shallow.perform(0.3, 3.0).unwrap(),
    );
    assert!(b.shaft_power < a.shaft_power);
}

#[test]
fn a_rim_faster_than_the_jet_does_nothing() {
    let w = Impulse::undershot(2.0, 1.5, 0.4, 1.0).unwrap();
    let p = w.perform(0.5, w.best_rpm() * 3.0).unwrap();
    assert_eq!(p.shaft_power, 0.0);
}

#[test]
fn a_jet_deeper_than_the_blades_is_refused() {
    let w = Impulse::undershot(2.0, 0.5, 0.2, 0.5).unwrap();
    let err = w.perform(2.0, 5.0).unwrap_err();
    assert!(err.to_string().contains("deeper than"), "{err}");
    assert!(Impulse::poncelet(1.0, 1.0, 0.8, 1.0).is_err());
}
