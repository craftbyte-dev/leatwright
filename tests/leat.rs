mod common;

use common::close;
use leatwright::channel::{self, Section};
use leatwright::leat::{Leat, Reach};

fn mill_leat() -> Leat {
    let earth = channel::lining("earth").unwrap();
    let stone = channel::lining("dressed-stone").unwrap();
    let mut upper = Reach::new(
        "upper",
        380.0,
        0.19,
        Section::trapezoid(1.2, 1.5).unwrap(),
        earth,
    )
    .unwrap();
    upper.bank = Some(0.9);
    let lower = Reach::new(
        "by the mill",
        60.0,
        0.03,
        Section::rectangle(1.1).unwrap(),
        stone,
    )
    .unwrap();
    Leat::new(12.0, vec![upper, lower]).unwrap()
}

#[test]
fn lengths_falls_and_bed_levels() {
    let l = mill_leat();
    close(l.length(), 440.0, 1e-12);
    close(l.fall(), 0.22, 1e-12);
    let z = l.bed_levels();
    assert_eq!(z.len(), 3);
    close(z[1], 11.81, 1e-12);
    close(z[2], 11.78, 1e-12);
    close(l.reaches[0].slope(), 0.0005, 1e-12);
}

#[test]
fn uniform_flow_reach_by_reach() {
    let l = mill_leat();
    let rows = l.uniform(0.25).unwrap();
    assert_eq!(rows.len(), 2);
    for (row, r) in rows.iter().zip(&l.reaches) {
        close(
            channel::manning_flow(&r.section, row.depth, r.lining.manning_n, r.slope()),
            0.25,
            1e-9,
        );
    }
    let fb = rows[0].freeboard.unwrap();
    close(fb, 0.9 - rows[0].depth, 1e-12);
    assert!(rows[1].freeboard.is_none());
    close(
        l.delivered_level(0.25).unwrap(),
        11.78 + rows[1].depth,
        1e-12,
    );
}

#[test]
fn a_slow_earth_leat_is_noted_for_silting() {
    let rows = mill_leat().uniform(0.05).unwrap();
    assert!(
        rows[0].notes.iter().any(|n| n.contains("silt")),
        "{:?}",
        rows[0].notes
    );
}

#[test]
fn a_steep_earth_reach_is_noted_for_scour() {
    let earth = channel::lining("earth").unwrap();
    let r = Reach::new("steep", 50.0, 0.5, Section::rectangle(0.8).unwrap(), earth).unwrap();
    let rows = Leat::new(5.0, vec![r]).unwrap().uniform(0.4).unwrap();
    assert!(
        rows[0].notes.iter().any(|n| n.contains("scour")),
        "{:?}",
        rows[0].notes
    );
}

#[test]
fn a_full_leat_is_noted_for_freeboard() {
    let rows = mill_leat().uniform(1.5).unwrap();
    assert!(
        rows[0].notes.iter().any(|n| n.contains("freeboard")),
        "{:?}",
        rows[0].notes
    );
}

#[test]
fn errors_name_the_reach() {
    let conc = channel::lining("concrete").unwrap();
    let pipe = Reach::new(
        "road culvert",
        12.0,
        0.01,
        Section::circle(0.3).unwrap(),
        conc,
    )
    .unwrap();
    let err = Leat::new(3.0, vec![pipe])
        .unwrap()
        .uniform(1.0)
        .unwrap_err();
    assert!(err.to_string().starts_with("reach road culvert"), "{err}");
}

#[test]
fn reaches_and_leats_refuse_nonsense() {
    let earth = channel::lining("earth").unwrap();
    let s = Section::rectangle(1.0).unwrap();
    assert!(Reach::new("x", 0.0, 0.1, s, earth).is_err());
    assert!(Reach::new("x", 10.0, 0.0, s, earth).is_err());
    assert!(Reach::new("x", 10.0, 11.0, s, earth).is_err());
    assert!(Leat::new(1.0, vec![]).is_err());
    let r = Reach::new("x", 10.0, 0.1, s, earth).unwrap();
    assert!(Leat::new(f64::NAN, vec![r]).is_err());
}

#[test]
fn every_lining_scours_faster_than_silt_settles() {
    for l in channel::LININGS {
        assert!(l.scour_velocity > channel::SILTING_VELOCITY, "{}", l.name);
    }
}
