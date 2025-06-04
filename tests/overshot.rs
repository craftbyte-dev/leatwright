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

use leatwright::overshot;

#[test]
fn rim_speed_and_rpm() {
    close(
        overshot::rpm_for_rim_speed(2.0, std::f64::consts::TAU * 2.0 / 60.0 * 6.0),
        6.0,
        1e-12,
    );
}

#[test]
fn the_best_speed_beats_its_neighbours() {
    let w = wheel();
    let best = w.best_speed(0.15, None).unwrap();
    for factor in [0.8, 0.9, 1.1, 1.25] {
        let p = w.perform(0.15, best.rpm * factor).unwrap();
        assert!(
            p.shaft_power <= best.shaft_power + 1e-6,
            "{factor}: {} against {}",
            p.shaft_power,
            best.shaft_power
        );
    }
    // a working overshot runs its rim at about a metre and a half a second
    assert!(
        best.rim_speed > 0.8 && best.rim_speed < 2.5,
        "{}",
        best.rim_speed
    );
}

#[test]
fn the_best_speed_keeps_to_given_bounds() {
    let w = wheel();
    let p = w.best_speed(0.15, Some((3.0, 4.0))).unwrap();
    assert!(p.rpm >= 3.0 && p.rpm <= 4.0);
    assert!(w.best_speed(0.15, Some((4.0, 3.0))).is_err());
    assert!(w.best_speed(0.15, Some((0.0, 3.0))).is_err());
}

#[test]
fn more_water_needs_a_faster_wheel_to_carry_it() {
    let w = wheel();
    let little = w.best_speed(0.05, None).unwrap();
    let lots = w.best_speed(0.25, None).unwrap();
    assert!(lots.rpm >= little.rpm);
    assert!(lots.shaft_power > 3.0 * little.shaft_power);
}

#[test]
fn a_power_curve_at_fixed_speed_rises_with_flow() {
    let w = wheel();
    let c = w.curve(6.0, &[0.05, 0.1, 0.15, 0.2]).unwrap();
    assert_eq!(c.len(), 4);
    for pair in c.windows(2) {
        assert!(pair[1].shaft_power > pair[0].shaft_power);
    }
    // but the buckets fill and the efficiency falls
    assert!(c[3].efficiency < c[0].efficiency);
}

use leatwright::machine::{Machine, WheelBuild};
use leatwright::wheel::Kind;

#[test]
fn a_pitchback_takes_its_water_near_the_top_with_little_push() {
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    let back = Overshot::pitchback(b, 4.6, 0.1).unwrap();
    assert!(back.pitchback);
    let over = Overshot::new(b, 4.6, 0.1).unwrap();
    let (pb, po) = (
        back.perform(0.15, 6.0).unwrap(),
        over.perform(0.15, 6.0).unwrap(),
    );
    assert!(pb.jet_power < po.jet_power);
    assert!(pb.efficiency > 0.5, "{}", pb.efficiency);
}

#[test]
fn a_pitchback_builds_and_names_itself() {
    let w = WheelBuild::new(Kind::Pitchback, 1.98, 1.22, 4.6)
        .build()
        .unwrap();
    assert_eq!(w.kind(), Kind::Pitchback);
    assert!(w.describe().starts_with("pitchback"));
    let o = WheelBuild::new(Kind::Overshot, 1.98, 1.22, 4.6)
        .build()
        .unwrap();
    assert!(matches!(o, Machine::Overshot(x) if !x.pitchback));
}

#[test]
fn a_pitchback_suffers_less_in_tail_water() {
    let over = WheelBuild::new(Kind::Overshot, 1.98, 1.22, 4.6)
        .build()
        .unwrap();
    let back = WheelBuild::new(Kind::Pitchback, 1.98, 1.22, 4.6)
        .build()
        .unwrap();
    let loss = |w: &Machine| {
        let dry = leatwright::tail::working_in_tail(w, 0.15, 6.0, 104.6, 100.1, 1.22, 100.1)
            .unwrap()
            .shaft_power;
        let wet = leatwright::tail::working_in_tail(w, 0.15, 6.0, 104.6, 100.1, 1.22, 100.5)
            .unwrap()
            .shaft_power;
        dry - wet
    };
    assert!(loss(&back) < loss(&over));
}
