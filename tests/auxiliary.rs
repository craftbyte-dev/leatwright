mod common;

use common::{close, example, run};
use leatwright::auxiliary::{self, Auxiliary};
use leatwright::mill::Mill;
use std::path::Path;

#[test]
fn a_sack_hoist_lifts_a_sack_with_well_under_a_kilowatt() {
    let p = auxiliary::hoist_power(127.0, 0.3).unwrap();
    close(p, 127.0 * 9.806_65 * 0.3 / 0.6, 1e-12);
    assert!(p < 1000.0);
    assert!(auxiliary::hoist_power(0.0, 0.3).is_err());
}

#[test]
fn presets_by_name() {
    assert_eq!(Auxiliary::preset("Flour Dresser").unwrap().power, 750.0);
    assert!(Auxiliary::preset("steam engine")
        .unwrap_err()
        .to_string()
        .contains("sack-hoist"));
}

#[test]
fn the_budget_adds_up() {
    let m = vec![
        Auxiliary {
            name: "a".into(),
            power: 500.0,
        },
        Auxiliary {
            name: "b".into(),
            power: 300.0,
        },
    ];
    let b = auxiliary::budget(5000.0, 0.1, &m);
    close(b.gearing + b.machines + b.stones, 5000.0, 1e-12);
    assert_eq!(auxiliary::budget(500.0, 0.1, &m).stones, 0.0);
}

#[test]
fn cleave_end_drives_a_hoist_and_a_dresser() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    assert_eq!(m.machines.len(), 2);
    assert!(m.machines[0].power > 500.0 && m.machines[0].power < 700.0);
    let (code, out) = run(&["--metric", "budget", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("left for the stones"), "{out}");
    assert!(out.contains("sack hoist"), "{out}");
}

#[test]
fn half_a_hoist_is_refused_and_a_hungry_mill_noted() {
    let base = std::fs::read_to_string(example("marrowby.toml")).unwrap();
    let path = common::temp("hoist.toml");
    std::fs::write(
        &path,
        format!("{base}\n[[machines]]\nname = \"sack hoist\"\nload = \"1 cwt\"\n"),
    )
    .unwrap();
    let (code, out) = run(&["budget", &path.display().to_string()]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("load and speed"), "{out}");
    std::fs::write(&path, format!("{base}\n[[machines]]\nname = \"saw-bench\"\n[[machines]]\nname = \"big saw\"\npower = \"5 kW\"\n")).unwrap();
    let (code, out) = run(&["budget", &path.display().to_string()]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("run them in turn"), "{out}");
}
