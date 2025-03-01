mod common;

use common::close;
use leatwright::units::{self, Dimension};
use leatwright::Error;

#[test]
fn lengths_in_metric_and_imperial() {
    close(units::length("4.2 m").unwrap(), 4.2, 1e-12);
    close(units::length("300mm").unwrap(), 0.3, 1e-12);
    close(units::length("14 ft").unwrap(), 14.0 * 0.3048, 1e-12);
    close(units::length("18 in").unwrap(), 0.4572, 1e-12);
    close(units::length("2 chains").unwrap(), 40.2336, 1e-12);
    close(units::length("1 perch").unwrap(), 5.0292, 1e-12);
}

#[test]
fn feet_and_inches_as_old_drawings_write_them() {
    let want = 14.0 * 0.3048 + 6.0 * 0.0254;
    close(units::length("14 ft 6 in").unwrap(), want, 1e-12);
    close(units::length("14'6\"").unwrap(), want, 1e-12);
    close(units::length("14 ft 6").unwrap(), want, 1e-12);
    close(units::length("14' 6\"").unwrap(), want, 1e-12);
    close(
        units::length("3 ft 4.5 in").unwrap(),
        3.0 * 0.3048 + 4.5 * 0.0254,
        1e-12,
    );
    close(units::length("-2 ft 6 in").unwrap(), -0.762, 1e-12);
}

#[test]
fn twelve_inches_or_more_is_not_feet_and_inches() {
    assert!(units::length("4 ft 13 in").is_err());
    assert!(units::length("4 ft 6 m").is_err());
}

#[test]
fn flows_in_the_units_rivers_are_gauged_in() {
    close(units::flow("150 l/s").unwrap(), 0.15, 1e-12);
    close(units::flow("1 cusec").unwrap(), 0.028_316_846_592, 1e-12);
    close(units::flow("3600 m3/h").unwrap(), 1.0, 1e-12);
    close(units::flow("86.4 Ml/d").unwrap(), 1.0, 1e-12);
    close(units::flow("60 gpm").unwrap(), 4.546_09e-3, 1e-12);
    assert!(matches!(units::flow("-1 m3/s"), Err(Error::Range(_))));
}

#[test]
fn turning_speeds_power_and_mass() {
    close(units::rotation("0.1 rev/s").unwrap(), 6.0, 1e-12);
    close(
        units::rotation("1 rad/s").unwrap(),
        60.0 / std::f64::consts::TAU,
        1e-12,
    );
    close(units::power("10 hp").unwrap(), 7_456.998_72, 1e-12);
    close(units::power("7.5 kW").unwrap(), 7500.0, 1e-12);
    close(
        units::read(Dimension::Mass, "1 cwt").unwrap(),
        50.802_345_44,
        1e-12,
    );
    close(
        units::read(Dimension::Mass, "1 ton").unwrap(),
        1_016.046_908_8,
        1e-12,
    );
    close(
        units::read(Dimension::Mass, "20 stone").unwrap(),
        127.005_863_6,
        1e-9,
    );
}

#[test]
fn stress_torque_and_force() {
    close(
        units::read(Dimension::Stress, "1 psi").unwrap(),
        6894.757,
        1e-6,
    );
    close(
        units::read(Dimension::Stress, "4 N/mm2").unwrap(),
        4e6,
        1e-12,
    );
    close(
        units::read(Dimension::Torque, "1 lbf ft").unwrap(),
        1.355_818,
        1e-6,
    );
    close(
        units::read(Dimension::Torque, "2 kN m").unwrap(),
        2000.0,
        1e-12,
    );
    close(
        units::read(Dimension::Force, "1 lbf").unwrap(),
        4.448_222,
        1e-6,
    );
}

#[test]
fn unit_names_ignore_case_and_spacing() {
    close(units::power("3 KW").unwrap(), 3000.0, 1e-12);
    close(
        units::read(Dimension::Torque, "5 kN  m").unwrap(),
        5000.0,
        1e-12,
    );
}

#[test]
fn a_bare_number_needs_a_unit() {
    let err = units::length("4.2").unwrap_err();
    assert!(err.to_string().contains("needs a unit"), "{err}");
}

#[test]
fn unknown_units_are_named() {
    let err = units::length("4 furlongs").unwrap_err();
    assert_eq!(
        err,
        Error::Unit {
            what: "a length",
            unit: "furlongs".into()
        }
    );
}

#[test]
fn a_number_with_an_exponent_reads() {
    close(units::flow("1.5e-1 m3/s").unwrap(), 0.15, 1e-12);
    close(units::length("2E3 mm").unwrap(), 2.0, 1e-12);
}

#[test]
fn split_keeps_the_unit_text() {
    assert_eq!(units::split_quantity("12.5 ft/min"), Some((12.5, "ft/min")));
    assert_eq!(units::split_quantity("3m"), Some((3.0, "m")));
    assert_eq!(units::split_quantity("2 e"), Some((2.0, "e")));
    assert_eq!(units::split_quantity("abc"), None);
}

#[test]
fn convert_finds_the_dimension() {
    let (v, d) = units::convert("14 ft 6 in", "m").unwrap();
    close(v, 4.4196, 1e-12);
    assert_eq!(d, Dimension::Length);
    let (v, d) = units::convert("150 l/s", "cusec").unwrap();
    close(v, 5.297_200, 1e-6);
    assert_eq!(d, Dimension::Flow);
}

#[test]
fn convert_refuses_across_dimensions() {
    let err = units::convert("14 ft", "kg").unwrap_err();
    assert!(err.to_string().contains("is a length"), "{err}");
}

#[test]
fn read_positive_refuses_zero() {
    assert!(units::read_positive(Dimension::Length, "0 m").is_err());
    assert!(units::read_positive(Dimension::Length, "1 mm").is_ok());
}

#[test]
fn fixed_never_prints_negative_zero() {
    assert_eq!(units::fixed(-0.0001, 2), "0.00");
    assert_eq!(units::fixed(-1.256, 2), "-1.26");
    assert_eq!(units::fixed(3.0, 0), "3");
}

#[test]
fn every_dimension_has_a_base_unit_it_can_read() {
    for d in Dimension::ALL {
        let text = format!("1 {}", d.base());
        close(units::read(d, &text).unwrap(), 1.0, 1e-12);
    }
}

#[test]
fn systems_read_by_name() {
    use units::System;
    assert_eq!(System::parse("Imperial").unwrap(), System::Imperial);
    assert_eq!(System::parse("si").unwrap(), System::Metric);
    assert!(System::parse("roman").is_err());
    assert_eq!(System::default(), System::Metric);
}

#[test]
fn reports_print_in_the_system_units() {
    use units::System;
    assert_eq!(System::Metric.show(Dimension::Flow, 0.15), "0.150 m3/s");
    assert_eq!(System::Imperial.show(Dimension::Flow, 0.15), "5.30 cusec");
    assert_eq!(System::Metric.show(Dimension::Power, 5500.0), "5.50 kW");
    assert_eq!(System::Imperial.show(Dimension::Power, 5500.0), "7.38 hp");
    assert_eq!(System::Imperial.show(Dimension::Speed, 1.0), "197 ft/min");
    assert_eq!(System::Metric.show(Dimension::Rotation, 6.5), "6.50 rpm");
    assert_eq!(System::Imperial.show(Dimension::Energy, 12.34), "12.3 kWh");
}

#[test]
fn values_round_trip_through_every_report_unit() {
    use units::System;
    for sys in [System::Metric, System::Imperial] {
        for d in Dimension::ALL {
            let (unit, _) = sys.unit(d);
            let shown = sys.value(d, 2.5);
            let back = units::read(d, &format!("{shown} {unit}")).unwrap();
            close(back, 2.5, 1e-9);
        }
    }
}

#[test]
fn marks_in_feet_inches_and_eighths() {
    use units::System;
    assert_eq!(System::Imperial.mark(4.4196), "14 ft 6 in");
    assert_eq!(System::Imperial.mark(0.0254 * 3.5), "3 1/2 in");
    assert_eq!(
        System::Imperial.mark(0.3048 + 0.0254 * 0.25),
        "1 ft 0 1/4 in"
    );
    assert_eq!(System::Imperial.mark(0.0254 * 0.375), "0 3/8 in");
    assert_eq!(System::Imperial.mark(-0.3048), "-1 ft 0 in");
    assert_eq!(System::Metric.mark(4.4196), "4420 mm");
    assert_eq!(System::Metric.mark(0.0125), "12.5 mm");
}

#[test]
fn a_mark_reads_back_within_a_sixteenth() {
    use units::System;
    for i in 1..200 {
        let m = i as f64 * 0.0371;
        let text = System::Imperial
            .mark(m)
            .replace(" 1/2", ".5")
            .replace(" 1/4", ".25");
        if text.contains('/') {
            continue;
        }
        let back = units::length(&text).unwrap();
        assert!((back - m).abs() <= 0.0254 / 16.0, "{m} marked {text}");
    }
}
