mod common;

use common::{close, example, run};
use leatwright::cost;
use leatwright::mill::Mill;
use std::path::Path;

#[test]
fn the_cleave_end_estimate_has_every_part() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let items = cost::estimate(&m, None).unwrap();
    let names: Vec<&str> = items.iter().map(|i| i.what.as_str()).collect();
    assert!(
        names.iter().any(|n| n.starts_with("new timber wheel")),
        "{names:?}"
    );
    assert!(names.iter().any(|n| n.ends_with("new cogs")), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("dredging")), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("screen")), "{names:?}");
    // a two pair corn mill costs tens of thousands, not hundreds or millions
    let total = cost::total(&items);
    assert!(total > 20_000.0 && total < 500_000.0, "{total}");
}

#[test]
fn a_generator_adds_its_cost() {
    let m = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    let without = cost::total(&cost::estimate(&m, None).unwrap());
    let with = cost::total(&cost::estimate(&m, Some(5000.0)).unwrap());
    close(with - without, 5.0 * cost::GENERATOR, 1e-9);
}

#[test]
fn payback_years() {
    close(cost::payback(30_000.0, 1_500.0).unwrap(), 20.0, 1e-12);
    assert!(cost::payback(30_000.0, 0.0).is_none());
}

#[test]
fn cost_command_with_and_without_a_generator() {
    let (code, out) = run(&["cost", &example("brindle-weir.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("a first estimate at 2025 rates"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("in all")), "{out}");
    let (code, out) = run(&["cost", &example("cleave-end.toml"), "--generator", "3 kW"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("pays back in"), "{out}");
}
