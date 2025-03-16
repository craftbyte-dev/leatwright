mod common;

use common::close;
use leatwright::breast::Breast;
use std::f64::consts::PI;

fn high() -> Breast {
    // 16 ft wheel, 8 ft wide, water in 60 degrees from the top under a 13 ft fall
    Breast::new(2.44, 0.35, 2.4, 48, 4.0, 60f64.to_radians()).unwrap()
}

#[test]
fn entry_and_sill_heads() {
    let w = high();
    close(w.entry_height(), 2.44 * 1.5, 1e-12);
    close(w.sill_head(), 4.0 - 0.05 - 3.66, 1e-12);
    assert!(w.is_high());
    let low = Breast::new(2.0, 0.3, 2.0, 40, 1.8, 115f64.to_radians()).unwrap();
    assert!(!low.is_high());
}

#[test]
fn a_tight_breast_wheel_works_well() {
    let w = high();
    let p = w.perform(0.6, 4.0).unwrap();
    assert!(
        p.efficiency > 0.6 && p.efficiency < 0.85,
        "{}",
        p.efficiency
    );
    assert!(p.overflow < 0.1, "{}", p.overflow);
    assert!(p.spill_start.is_none());
}

#[test]
fn a_worn_breast_leaks_its_power_away() {
    let tight = high();
    let worn = Breast {
        gap: 0.06,
        ..high()
    };
    let (t, w) = (
        tight.perform(0.4, 4.0).unwrap(),
        worn.perform(0.4, 4.0).unwrap(),
    );
    assert!(worn.leakage() > 3.9 * tight.leakage());
    assert!(
        w.efficiency < t.efficiency - 0.05,
        "{} against {}",
        w.efficiency,
        t.efficiency
    );
}

#[test]
fn leakage_follows_the_gap_and_the_perimeter() {
    let w = Breast {
        gap: 0.02,
        ..high()
    };
    let narrow = Breast { width: 1.2, ..w };
    let ratio = w.leakage() / narrow.leakage();
    close(ratio, (2.4 + 0.7) / (1.2 + 0.7), 1e-12);
    assert_eq!(Breast { gap: 0.0, ..high() }.leakage(), 0.0);
}

#[test]
fn overfilled_cells_spill_over_the_paddles() {
    let p = high().perform(3.0, 1.0).unwrap();
    assert!(p.fill_ratio > 1.0);
    assert!(p.overflow > 0.3);
}

#[test]
fn a_cell_shares_the_ring() {
    let w = high();
    close(
        w.cell_area() * 48.0,
        PI * (2.44_f64.powi(2) - 2.09_f64.powi(2)),
        1e-12,
    );
}

#[test]
fn breast_wheels_refuse_what_cannot_be_built() {
    let err = Breast::new(2.44, 0.35, 2.4, 48, 3.0, 30f64.to_radians()).unwrap_err();
    assert!(err.to_string().contains("over the 3.00 m head"), "{err}");
    assert!(Breast::new(2.0, 0.3, 2.0, 4, 3.0, 1.0).is_err());
    assert!(Breast::new(2.0, 0.3, 2.0, 40, 3.0, 3.0).is_err());
    assert!(Breast::new(2.0, 1.5, 2.0, 40, 3.0, 1.0).is_err());
    assert!(high().perform(0.0, 4.0).is_err());
}
