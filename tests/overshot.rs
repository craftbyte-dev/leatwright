mod common;

use common::close;
use leatwright::bucket::Buckets;
use leatwright::overshot::Overshot;

fn wheel() -> Overshot {
    // a 13 ft wheel, 4 ft wide, 40 buckets a foot deep, under a 15 ft fall
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    Overshot::new(b, 4.6, 0.1).unwrap()
}

#[test]
fn the_jet_falls_from_the_pentrough_to_the_buckets() {
    let w = wheel();
    close(w.jet_head(), 4.6 - 0.1 - 3.96, 1e-12);
    let drop = w.jet_head() + 1.98 * (1.0 - 12f64.to_radians().cos());
    close(w.jet_speed(), 0.95 * (2.0 * 9.806_65 * drop).sqrt(), 1e-12);
}

#[test]
fn a_well_set_overshot_turns_most_of_the_fall_into_work() {
    let p = wheel().perform(0.15, 5.0).unwrap();
    assert!(p.efficiency > 0.6 && p.efficiency < 0.9, "{}", p.efficiency);
    assert!(p.weight_power > 5.0 * p.jet_power.abs(), "{p:?}");
    close(p.shaft_power, (p.weight_power + p.jet_power) * 0.97, 1e-12);
    close(
        p.torque,
        p.shaft_power / (std::f64::consts::TAU * 5.0 / 60.0),
        1e-12,
    );
    close(
        p.rim_speed,
        std::f64::consts::TAU * 5.0 / 60.0 * 1.98,
        1e-12,
    );
    assert_eq!(p.overflow, 0.0);
}

#[test]
fn no_wheel_makes_more_than_the_water_holds() {
    let w = wheel();
    for q in [0.03, 0.1, 0.2, 0.3] {
        for rpm in [2.0, 4.0, 6.0, 9.0, 12.0] {
            let p = w.perform(q, rpm).unwrap();
            assert!(
                p.efficiency < 1.0 && p.efficiency >= 0.0,
                "q {q} rpm {rpm}: {}",
                p.efficiency
            );
        }
    }
}

#[test]
fn a_rim_faster_than_the_jet_is_driven_by_the_wheel() {
    let p = wheel().perform(0.15, 25.0).unwrap();
    assert!(p.jet_power < 0.0, "{p:?}");
}

#[test]
fn turning_slowly_overfills_and_spills_early() {
    let w = wheel();
    let slow = w.perform(0.3, 1.5).unwrap();
    let fair = w.perform(0.3, 5.0).unwrap();
    assert!(slow.fill_ratio > fair.fill_ratio);
    assert!(slow.overflow > 0.0 || slow.spill_start.unwrap() < fair.spill_start.unwrap());
}

#[test]
fn a_wheel_too_tall_for_its_fall_is_not_overshot() {
    let b = Buckets::new(2.5, 0.3, 40, 1.0).unwrap();
    let err = Overshot::new(b, 4.0, 0.2).unwrap_err();
    assert!(err.to_string().contains("cannot be overshot"), "{err}");
}

#[test]
fn perform_refuses_no_flow_or_no_turning() {
    let w = wheel();
    assert!(w.perform(0.0, 5.0).is_err());
    assert!(w.perform(0.1, 0.0).is_err());
}
