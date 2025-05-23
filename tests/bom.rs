mod common;

use common::{close, run};
use leatwright::bom;
use leatwright::bucket::Buckets;
use leatwright::shaft::{self, Build};

fn wheel() -> Buckets {
    Buckets::new(1.98, 0.3, 40, 1.22).unwrap()
}

#[test]
fn the_bill_weighs_what_the_wheel_is_estimated_to_weigh() {
    for build in [Build::Timber, Build::Iron] {
        let lines = bom::bill(&wheel(), build).unwrap();
        let without_bolts: f64 = lines
            .iter()
            .filter(|l| l.part != "bolts")
            .map(|l| l.mass)
            .sum();
        close(without_bolts, shaft::wheel_mass(&wheel(), build), 1e-9);
    }
}

#[test]
fn a_bucket_board_for_every_bucket_and_two_rings_of_felloes() {
    let lines = bom::bill(&wheel(), Build::Timber).unwrap();
    let get = |p: &str| lines.iter().find(|l| l.part == p).unwrap();
    assert_eq!(get("bucket boards").count, 40);
    assert_eq!(get("felloes").count % 2, 0);
    assert!(get("felloes").count >= 2 * 11);
    assert!(get("felloes").size.starts_with("oak"));
    assert_eq!(get("arms").count, 16);
    assert!(bom::total(&lines) > shaft::wheel_mass(&wheel(), Build::Timber));
}

#[test]
fn an_iron_wheel_is_cast_and_plated() {
    let lines = bom::bill(&wheel(), Build::Iron).unwrap();
    assert!(lines[0].size.starts_with("cast iron"));
    assert!(lines[1].size.starts_with("steel plate"));
}

#[test]
fn materials_command_lists_the_bill() {
    let (code, out) = run(&[
        "materials",
        "--diameter",
        "13 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("timber wheel, 40 buckets"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("felloes")), "{out}");
    assert!(out.contains("in all"), "{out}");
    let (code, out) = run(&[
        "--imperial",
        "materials",
        "--diameter",
        "13 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
        "--build",
        "iron",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lb"), "{out}");
}
