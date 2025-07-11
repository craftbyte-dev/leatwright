mod common;

use common::run;
use leatwright::cli::CATALOGUES;

#[test]
fn list_names_the_catalogues() {
    let (code, out) = run(&["list"]);
    assert_eq!(code, 0);
    assert_eq!(out, format!("catalogues: {}\n", CATALOGUES.join(", ")));
}

#[test]
fn every_catalogue_prints_a_table() {
    for c in CATALOGUES {
        let (code, out) = run(&["list", c]);
        assert_eq!(code, 0, "{c}: {out}");
        assert!(out.lines().count() > 3, "{c}: {out}");
        for line in out.lines() {
            assert_eq!(line, line.trim_end(), "{c}");
        }
    }
}

#[test]
fn catalogues_hold_what_the_commands_accept() {
    let (_, out) = run(&["list", "linings"]);
    assert!(out.lines().any(|l| l.starts_with("weedy")));
    let (_, out) = run(&["list", "kinds"]);
    assert!(out.lines().any(|l| l.starts_with("poncelet")));
    let (_, out) = run(&["--imperial", "list", "products"]);
    assert!(out.contains("62 lb"), "{out}");
    let (_, out) = run(&["list", "machines"]);
    assert!(out.contains("sack-hoist"));
}

#[test]
fn an_unknown_catalogue_is_refused() {
    let (code, out) = run(&["list", "recipes"]);
    assert_eq!(code, 2);
    assert!(out.contains("linings"), "{out}");
}

#[test]
fn the_units_catalogue_lists_every_unit() {
    let (code, out) = run(&["list", "units"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("length") && l.contains("rod")),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.starts_with("flow") && l.contains("cfs")),
        "{out}"
    );
    for d in leatwright::units::Dimension::ALL {
        assert!(!leatwright::units::units_of(d).is_empty());
    }
}
