mod common;

use common::close;
use leatwright::bucket::Buckets;
use leatwright::overshot::Overshot;
use leatwright::shaft::{self, Loading, SHAFT_MATERIALS};
use std::f64::consts::PI;

#[test]
fn bending_moment_of_an_offset_load() {
    let l = Loading::new(4.0, 1.0, 1000.0, 0.0).unwrap();
    close(l.bending_moment(), 1000.0 * 9.806_65 * 0.75, 1e-12);
    let mid = Loading::new(4.0, 2.0, 1000.0, 0.0).unwrap();
    close(mid.bending_moment(), 1000.0 * 9.806_65, 1e-12);
}

#[test]
fn pure_torsion_gives_the_textbook_diameter() {
    let l = Loading::new(4.0, 2.0, 0.0, 10_000.0).unwrap();
    let m = shaft::shaft_material("steel").unwrap();
    let s = l.size(&m);
    close(s.by_shear, (16.0 * 10_000.0 / (PI * 55.0e6)).cbrt(), 1e-12);
    assert_eq!(s.diameter, s.by_shear.max(s.by_normal));
    assert_eq!(s.deflection, 0.0);
}

#[test]
fn an_oak_shaft_must_be_far_thicker_than_iron() {
    let l = Loading::new(3.5, 1.2, 6000.0, 9000.0).unwrap();
    let oak = l.size(&shaft::shaft_material("oak").unwrap());
    let iron = l.size(&shaft::shaft_material("cast-iron").unwrap());
    assert!(oak.diameter > 1.8 * iron.diameter);
    // old oak wheelshafts were near two feet through
    assert!(oak.diameter > 0.4 && oak.diameter < 0.9, "{}", oak.diameter);
}

#[test]
fn reactions_balance_the_weight() {
    let l = Loading::new(5.0, 1.5, 4000.0, 0.0).unwrap();
    let s = l.size(&SHAFT_MATERIALS[2]);
    close(s.reactions.0 + s.reactions.1, 4000.0 * 9.806_65, 1e-12);
    assert!(s.reactions.0 > s.reactions.1);
}

#[test]
fn deflection_by_the_beam_formula() {
    let l = Loading::new(4.0, 2.0, 2000.0, 0.0).unwrap();
    let m = shaft::shaft_material("cast-iron").unwrap();
    let s = l.size(&m);
    let i = PI * s.diameter.powi(4) / 64.0;
    close(
        s.deflection,
        2000.0 * 9.806_65 * 64.0 / (48.0 * m.modulus * i),
        1e-9,
    );
}

#[test]
fn loadings_and_names_refuse_nonsense() {
    assert!(Loading::new(0.0, 0.0, 1.0, 1.0).is_err());
    assert!(Loading::new(3.0, 4.0, 1.0, 1.0).is_err());
    assert!(Loading::new(3.0, 1.0, -1.0, 1.0).is_err());
    assert!(shaft::shaft_material("bamboo")
        .unwrap_err()
        .to_string()
        .contains("oak"));
}

#[test]
fn an_overshot_carries_its_water_on_the_descending_side() {
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    let w = Overshot::new(b, 4.6, 0.1).unwrap();
    let kg = w.water_carried(0.15, 6.0).unwrap();
    // 4 buckets a second each take 37.5 litres and hold most of it for a third of a turn
    assert!(kg > 300.0 && kg < 650.0, "{kg}");
    assert!(w.water_carried(0.3, 6.0).unwrap() > kg);
}

use common::run;
use leatwright::shaft::Build;

#[test]
fn an_iron_wheel_weighs_more_than_a_timber_one_of_the_same_size() {
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    let timber = shaft::wheel_mass(&b, Build::Timber);
    let iron = shaft::wheel_mass(&b, Build::Iron);
    // a thirteen foot timber wheel weighs a few tons
    assert!(timber > 1500.0 && timber < 6000.0, "{timber}");
    assert!(iron > timber);
}

#[test]
fn a_wider_wheel_weighs_more() {
    let narrow = Buckets::new(1.98, 0.3, 40, 1.0).unwrap();
    let wide = Buckets::new(1.98, 0.3, 40, 2.0).unwrap();
    assert!(shaft::wheel_mass(&wide, Build::Timber) > shaft::wheel_mass(&narrow, Build::Timber));
}

#[test]
fn builds_by_name() {
    assert_eq!(Build::parse("Oak").unwrap(), Build::Timber);
    assert_eq!(Build::parse("iron").unwrap(), Build::Iron);
    assert!(Build::parse("glass").is_err());
}

#[test]
fn gudgeon_friction_against_a_hand_figure() {
    // 50 kN on 60 mm gudgeons at 6 rpm with friction 0.08: 0.08 * 50000 * 0.06 * 0.6283
    close(shaft::gudgeon_loss(50_000.0, 0.06, 6.0, 0.08), 150.8, 1e-3);
}

#[test]
fn shaft_command_sizes_an_oak_shaft() {
    let (code, out) = run(&[
        "shaft",
        "--diameter",
        "13 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
        "--flow",
        "0.15 m3/s",
        "--span",
        "12 ft",
        "--offset",
        "4 ft",
        "--pit-mass",
        "1.5 t",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("(timber build, estimated)"), "{out}");
    assert!(out.contains("of oak"), "{out}");
    assert!(out.contains("lost in the gudgeons"), "{out}");
    assert!(out.contains("pressure on the heavier gudgeon:"), "{out}");
    assert!(out.contains("MPa"), "{out}");
}

#[test]
fn shaft_command_with_a_given_wheel_in_iron() {
    let (code, out) = run(&[
        "--imperial",
        "shaft",
        "--diameter",
        "13 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
        "--flow",
        "0.15 m3/s",
        "--span",
        "12 ft",
        "--material",
        "cast-iron",
        "--wheel-mass",
        "3 ton",
        "--rpm",
        "6 rpm",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("of cast-iron"), "{out}");
    assert!(!out.contains("estimated"), "{out}");
    assert!(out.contains(" in "), "{out}");
}

#[test]
fn gudgeon_pressure_over_the_projected_area() {
    close(shaft::gudgeon_pressure(30_000.0, 0.1, 0.15), 2.0e6, 1e-12);
}
