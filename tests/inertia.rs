mod common;

use common::{close, run};
use leatwright::bucket::Buckets;
use leatwright::inertia;
use leatwright::overshot::Overshot;
use leatwright::shaft::Build;

fn wheel() -> Buckets {
    Buckets::new(1.98, 0.3, 40, 1.22).unwrap()
}

#[test]
fn an_iron_wheel_has_more_inertia_than_a_timber_one() {
    let t = inertia::wheel_inertia(&wheel(), Build::Timber).unwrap();
    let i = inertia::wheel_inertia(&wheel(), Build::Iron).unwrap();
    assert!(i > t && t > 1000.0, "{t} {i}");
    // no more than the whole mass at the rim, no less than it all at the sole a third
    let m = leatwright::shaft::wheel_mass(&wheel(), Build::Timber);
    assert!(t < m * 1.98 * 1.98);
}

#[test]
fn a_heavier_wheel_takes_longer_to_start() {
    let o = Overshot::new(wheel(), 4.6, 0.1).unwrap();
    let light = inertia::spin_up(&o, 0.15, 6.0, 2000.0).unwrap();
    let heavy = inertia::spin_up(&o, 0.15, 6.0, 8000.0).unwrap();
    assert!(heavy > light && light > 0.0);
    assert!(inertia::spin_up(&o, 0.15, 0.0, 2000.0).is_err());
}

#[test]
fn a_wheel_cannot_be_driven_past_its_runaway() {
    let o = Overshot::new(wheel(), 4.6, 0.1).unwrap();
    assert!(inertia::spin_up(&o, 0.15, 60.0, 2000.0).is_err());
}

#[test]
fn coasting_against_friction() {
    close(
        inertia::coast_down(6000.0, 6.0, 300.0).unwrap(),
        6000.0 * std::f64::consts::TAU * 0.1 / 300.0,
        1e-12,
    );
    assert!(inertia::coast_down(6000.0, 6.0, 0.0).is_err());
}

#[test]
fn wheel_command_says_how_long_it_takes_to_start() {
    let (code, out) = run(&[
        "wheel",
        "--diameter",
        "13 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
        "--flow",
        "150 l/s",
        "--timing",
        "timber",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("built in timber, its inertia is"), "{out}");
    assert!(out.contains("runs on for"), "{out}");
}
