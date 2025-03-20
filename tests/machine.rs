mod common;

use common::close;
use leatwright::breast::Breast;
use leatwright::bucket::Buckets;
use leatwright::impulse::Impulse;
use leatwright::machine::{self, Machine};
use leatwright::numeric;
use leatwright::overshot::Overshot;
use leatwright::wheel::Kind;

fn machines() -> Vec<Machine> {
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    vec![
        Machine::Overshot(Overshot::new(b, 4.6, 0.1).unwrap()),
        Machine::Breast(Breast::new(2.44, 0.35, 2.4, 48, 4.0, 1.0).unwrap()),
        Machine::Breast(Breast::new(2.0, 0.3, 2.0, 40, 1.8, 2.0).unwrap()),
        Machine::Impulse(Impulse::poncelet(2.0, 1.5, 0.4, 1.0).unwrap()),
        Machine::Impulse(Impulse::undershot(2.0, 1.5, 0.4, 1.0).unwrap()),
    ]
}

#[test]
fn every_machine_names_its_kind() {
    let kinds: Vec<Kind> = machines().iter().map(Machine::kind).collect();
    assert_eq!(
        kinds,
        vec![
            Kind::Overshot,
            Kind::HighBreast,
            Kind::LowBreast,
            Kind::Poncelet,
            Kind::Undershot
        ]
    );
    for m in machines() {
        assert!(
            m.describe().starts_with(m.kind().name()),
            "{}",
            m.describe()
        );
    }
}

#[test]
fn every_best_speed_beats_its_neighbours() {
    for m in machines() {
        let best = m.best_speed(0.3).unwrap();
        for f in [0.7, 1.3] {
            let p = m.perform(0.3, best.rpm * f).unwrap();
            assert!(p.shaft_power <= best.shaft_power + 1e-6, "{}", m.describe());
        }
        // a shallow jet slips a lot under an undershot's paddles, so its floor is low
        assert!(
            best.efficiency > 0.15 && best.efficiency < 0.9,
            "{}: {}",
            m.describe(),
            best.efficiency
        );
    }
}

#[test]
fn a_lower_head_keeps_the_wheel_or_refuses_it() {
    for m in machines() {
        let h = m.head();
        let lower = m.with_head(h * 0.98).unwrap();
        close(lower.head(), h * 0.98, 1e-12);
        close(lower.radius(), m.radius(), 1e-12);
    }
    // an overshot wheel under a fall shorter than itself is not one
    assert!(machines()[0].with_head(3.0).is_err());
    assert!(machines()[0].with_head(0.0).is_err());
}

#[test]
fn a_screw_is_not_built_as_a_wheel() {
    assert!(machine::buildable(Kind::Screw).is_err());
    assert!(machine::buildable(Kind::Overshot).is_ok());
}

#[test]
fn maximise_finds_the_top_of_a_hump() {
    let x = numeric::maximise(|x| -(x - 2.7) * (x - 2.7), 0.0, 10.0, 10);
    close(x, 2.7, 1e-6);
    // a peak at an end is found there
    let x = numeric::maximise(|x| x, 0.0, 1.0, 5);
    close(x, 1.0, 1e-6);
}
