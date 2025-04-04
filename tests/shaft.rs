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
