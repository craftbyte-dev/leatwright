//! Absurd input must give an answer or a clean refusal: never a panic, never NaN or infinity.
mod common;

use common::{example, run};

fn sane(words: &[&str]) {
    let result = std::panic::catch_unwind(|| run(words));
    let (code, out) = result.unwrap_or_else(|_| panic!("panicked on {words:?}"));
    assert!(matches!(code, 0 | 2 | 3), "{words:?} exited {code}");
    for bad in ["NaN", "inf ", "-inf", "inf\n"] {
        assert!(!out.contains(bad), "{words:?} printed {bad}: {out}");
    }
}

#[test]
fn huge_and_tiny_quantities() {
    sane(&["convert", "1e300 m", "ft"]);
    sane(&["convert", "1e400 m", "ft"]);
    sane(&["show", "-0 m"]);
    sane(&[
        "channel",
        "--width",
        "1 m",
        "--slope",
        "1 in 1000",
        "--flow",
        "1e9 m3/s",
    ]);
    sane(&[
        "channel",
        "--width",
        "1e-9 m",
        "--slope",
        "1 in 1000",
        "--flow",
        "1 m3/s",
    ]);
    sane(&["weir", "--vnotch", "90", "--flow", "1e10 m3/s"]);
    sane(&[
        "weir", "--plate", "1 m", "--crest", "0.5 m", "--head", "1e-12 m",
    ]);
    sane(&[
        "sluice",
        "--width",
        "1 m",
        "--upstream",
        "1e6 m",
        "--opening",
        "0.1 m",
    ]);
}

#[test]
fn wheels_pushed_past_their_limits() {
    let shape = ["--diameter", "13 ft", "--width", "4 ft", "--head", "15 ft"];
    for flow in ["1e-6 m3/s", "50 m3/s"] {
        for rpm in ["0.01 rpm", "200 rpm"] {
            let mut w = vec!["wheel", "--flow", flow, "--rpm", rpm];
            w.extend(shape);
            sane(&w);
        }
    }
    sane(&[
        "wheel",
        "--diameter",
        "1 mm",
        "--width",
        "1 m",
        "--head",
        "1 m",
        "--flow",
        "1 l/s",
    ]);
    sane(&[
        "screw",
        "--diameter",
        "50 m",
        "--head",
        "1 m",
        "--flow",
        "1 m3/s",
    ]);
    sane(&[
        "screw",
        "--diameter",
        "0.1 m",
        "--head",
        "100 m",
        "--flow",
        "100 m3/s",
    ]);
    sane(&["compare", "--head", "1000 m", "--flow", "1e-4 m3/s"]);
    sane(&["compare", "--head", "0.01 m", "--flow", "500 m3/s"]);
}

#[test]
fn gearing_and_stones_at_the_edges() {
    sane(&[
        "gears",
        "--pit",
        "400",
        "--wallower",
        "6",
        "--spur",
        "400",
        "--nut",
        "6",
        "--pitch",
        "1 mm",
        "--rpm",
        "100 rpm",
        "--power",
        "1 MW",
    ]);
    sane(&[
        "train",
        "--wheel-rpm",
        "0.001 rpm",
        "--stone-rpm",
        "1000 rpm",
    ]);
    sane(&["stones", "--diameter", "2.2 m", "--rpm", "1e6 rpm"]);
    sane(&["grind", "--diameter", "4 ft", "--power", "1 W"]);
    sane(&[
        "dress",
        "--diameter",
        "4 ft",
        "--harps",
        "24",
        "--furrows",
        "8",
        "--land",
        "0 mm",
    ]);
}

#[test]
fn mill_commands_with_strange_flows() {
    for flow in ["0.0001 m3/s", "100 m3/s"] {
        sane(&["leat", &example("cleave-end.toml"), "--flow", flow]);
        sane(&["day", &example("cleave-end.toml"), "--inflow", flow]);
    }
    sane(&["day", &example("cleave-end.toml"), "--start", "0 m"]);
    sane(&["day", &example("cleave-end.toml"), "--start", "1000 m"]);
}

#[test]
fn units_refuse_quantities_too_large_to_be_real() {
    let err = leatwright::units::length("1e13 m").unwrap_err();
    assert!(err.to_string().contains("too large"), "{err}");
    assert!(leatwright::units::flow("2e12 m3/s").is_err());
    assert!(leatwright::units::length("1e13 ft 6 in").is_err());
    assert!(leatwright::units::length("1e11 m").is_ok());
}
