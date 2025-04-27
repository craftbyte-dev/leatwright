mod common;

use common::close;
use leatwright::bucket::Buckets;
use leatwright::machine::Machine;
use leatwright::overshot::Overshot;
use leatwright::tail::{self, Rating};

#[test]
fn a_rating_and_its_inverse() {
    let r = Rating::new(8.0, 1.8, 95.2).unwrap();
    close(r.flow(96.2), 8.0, 1e-12);
    close(r.level(8.0), 96.2, 1e-12);
    for q in [0.1, 1.0, 12.0] {
        close(r.flow(r.level(q)), q, 1e-12);
    }
    assert_eq!(r.flow(95.0), 0.0);
    close(r.level(0.0), 95.2, 1e-12);
}

#[test]
fn ratings_refuse_odd_terms() {
    assert!(Rating::new(0.0, 1.8, 1.0).is_err());
    assert!(Rating::new(5.0, 0.5, 1.0).is_err());
    assert!(Rating::new(5.0, 1.8, f64::NAN).is_err());
}

fn wheel() -> Machine {
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    Machine::Overshot(Overshot::new(b, 4.6, 0.1).unwrap())
}

#[test]
fn a_low_tail_leaves_the_wheel_as_it_was() {
    let w = wheel();
    // head water at 104.6, wheel bottom at 100.1, tail at 100.0
    let p = tail::working_in_tail(&w, 0.15, 6.0, 104.6, 100.1, 1.22, 100.0).unwrap();
    let plain = w.perform(0.15, 6.0).unwrap();
    close(p.shaft_power, plain.shaft_power, 1e-9);
}

#[test]
fn a_rising_tail_costs_fall_then_drags_then_stops_the_wheel() {
    let w = wheel();
    let at = |t: f64| {
        tail::working_in_tail(&w, 0.15, 6.0, 104.6, 100.1, 1.22, t)
            .unwrap()
            .shaft_power
    };
    let (dry, wet, deep) = (at(100.0), at(100.4), at(100.8));
    assert!(dry > wet && wet > deep, "{dry} {wet} {deep}");
    // with the tail a metre and a half up the wheel there is nothing left
    assert_eq!(at(101.6), 0.0);
}

#[test]
fn drag_grows_with_the_cube_of_rim_speed() {
    let w = wheel();
    let loss = |rpm: f64| {
        let dry = tail::working_in_tail(&w, 0.15, rpm, 104.6, 100.1, 1.22, 100.1)
            .unwrap()
            .shaft_power;
        let wet = tail::working_in_tail(&w, 0.15, rpm, 104.6, 100.1, 1.22, 100.4)
            .unwrap()
            .shaft_power;
        dry - wet
    };
    assert!(loss(9.0) > loss(4.5));
}
