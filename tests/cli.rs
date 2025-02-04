mod common;

use common::run;

#[test]
fn convert_prints_the_value_and_the_kind() {
    let (code, out) = run(&["convert", "14 ft 6 in", "m"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "4.4196 m    (a length)\n");
}

#[test]
fn convert_between_flow_units() {
    let (code, out) = run(&["convert", "1 m3/s", "l/s"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("1000 l/s"), "{out}");
}

#[test]
fn convert_refuses_mixed_kinds() {
    let (code, out) = run(&["convert", "3 kW", "rpm"]);
    assert_eq!(code, 2);
    assert!(out.contains("is a power"), "{out}");
}

#[test]
fn help_and_version_exit_zero() {
    let (code, out) = run(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("Watermill design"), "{out}");
    let (code, out) = run(&["--version"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("leatwright "), "{out}");
}

#[test]
fn an_unknown_command_is_an_error() {
    let (code, out) = run(&["grind-faster"]);
    assert_eq!(code, 2);
    assert!(out.contains("the command line"), "{out}");
}

#[test]
fn show_prints_in_metric_by_default() {
    let (code, out) = run(&["show", "14 ft 6 in"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "a length: 4.420 m, marked 4420 mm\n");
}

#[test]
fn show_prints_in_imperial_when_asked() {
    let (code, out) = run(&["--imperial", "show", "4.4196 m"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "a length: 14.50 ft, marked 14 ft 6 in\n");
    let (code, out) = run(&["show", "--imperial", "150 l/s"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "a flow: 5.30 cusec\n");
}

#[test]
fn show_refuses_a_unit_it_does_not_know() {
    let (code, out) = run(&["show", "3 furlongs"]);
    assert_eq!(code, 2);
    assert!(out.contains("furlongs"), "{out}");
}
