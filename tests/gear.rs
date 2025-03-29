mod common;

use common::close;
use leatwright::gear::{Gear, Mesh, Train};
use std::f64::consts::PI;

const FOUR_INCH: f64 = 4.0 * 0.0254;

#[test]
fn pitch_diameter_from_teeth_and_pitch() {
    let g = Gear::new("pit wheel", 96, FOUR_INCH).unwrap();
    close(g.pitch_diameter(), 96.0 * FOUR_INCH / PI, 1e-12);
    // ninety six four inch cogs make a pit wheel about ten feet across
    close(g.pitch_diameter() / 0.3048, 10.19, 1e-3);
}

#[test]
fn a_mesh_steps_up_by_the_ratio_of_teeth() {
    let m = Mesh::new(
        Gear::new("a", 96, FOUR_INCH).unwrap(),
        Gear::new("b", 32, FOUR_INCH).unwrap(),
    )
    .unwrap();
    close(m.step_up(), 3.0, 1e-12);
    close(m.centres(), (96.0 + 32.0) * FOUR_INCH / PI / 2.0, 1e-12);
    close(
        m.pitch_line_speed(6.0),
        PI * 96.0 * FOUR_INCH / PI * 6.0 / 60.0,
        1e-12,
    );
}

#[test]
fn hunting_teeth_share_no_factor() {
    let g = |t| Gear::new("g", t, FOUR_INCH).unwrap();
    let even = Mesh::new(g(96), g(32)).unwrap();
    assert!(!even.hunts());
    assert_eq!(even.turns_to_repeat(), 1);
    let hunting = Mesh::new(g(97), g(32)).unwrap();
    assert!(hunting.hunts());
    assert_eq!(hunting.turns_to_repeat(), 32);
}

#[test]
fn gears_of_different_pitch_do_not_mesh() {
    let err = Mesh::new(
        Gear::new("pit wheel", 96, FOUR_INCH).unwrap(),
        Gear::new("wallower", 33, 0.09).unwrap(),
    )
    .unwrap_err();
    assert!(err.to_string().contains("different pitches"), "{err}");
}

#[test]
fn a_corn_mill_train_brings_six_rpm_up_to_stone_speed() {
    let t = Train::corn_mill(97, 33, 121, 19, FOUR_INCH, 3.0 * 0.0254).unwrap();
    close(t.step_up(), 97.0 / 33.0 * 121.0 / 19.0, 1e-12);
    let s = t.speeds(6.0);
    assert_eq!(s.len(), 3);
    assert_eq!(s[0].gear, "pit wheel");
    assert_eq!(s[2].gear, "stone nut");
    assert!(s[2].rpm > 100.0 && s[2].rpm < 130.0, "{}", s[2].rpm);
    assert!(t.not_hunting().is_empty());
}

#[test]
fn a_train_names_the_meshes_that_do_not_hunt() {
    let t = Train::corn_mill(96, 33, 120, 20, FOUR_INCH, FOUR_INCH).unwrap();
    let bad: Vec<_> = t
        .not_hunting()
        .iter()
        .map(|m| m.driven.name.clone())
        .collect();
    assert_eq!(bad, vec!["wallower", "stone nut"]);
}

#[test]
fn nonsense_gears_are_refused() {
    assert!(Gear::new("x", 3, FOUR_INCH).is_err());
    assert!(Gear::new("x", 40, 0.0).is_err());
    assert!(Train::new(vec![]).is_err());
}
