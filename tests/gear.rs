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

use leatwright::gear::{self, MATERIALS};

#[test]
fn lewis_and_barth_factors() {
    close(gear::lewis_factor(20), 0.124 - 0.0342, 1e-12);
    assert!(gear::lewis_factor(100) > gear::lewis_factor(20));
    close(gear::speed_factor(0.0), 1.0, 1e-12);
    close(gear::speed_factor(3.05), 0.5, 1e-12);
}

#[test]
fn materials_by_name() {
    assert_eq!(gear::material("Hornbeam").unwrap().stress, 7.0e6);
    assert_eq!(gear::material("cast iron").unwrap().name, "cast-iron");
    assert!(gear::material("plastic")
        .unwrap_err()
        .to_string()
        .contains("hornbeam"));
    for m in MATERIALS {
        assert!(m.stress > 1e6 && m.density > 500.0, "{}", m.name);
    }
}

#[test]
fn the_load_on_a_pit_wheel_against_a_hand_figure() {
    // 6 kW through a 96 cog pit wheel at 6 rpm: pitch line 0.975 m/s, 6.15 kN
    let m = Mesh::new(
        Gear::new("pit", 96, FOUR_INCH).unwrap(),
        Gear::new("wallower", 33, FOUR_INCH).unwrap(),
    )
    .unwrap();
    let l = m.load(6000.0, 6.0, 0.15).unwrap();
    close(l.speed, 96.0 * FOUR_INCH * 6.0 / 60.0, 1e-12);
    close(l.force, 6000.0 / l.speed, 1e-12);
    close(l.force, 6151.6, 1e-4);
    // the smaller gear's teeth are weaker
    assert!(l.driven_stress > l.driver_stress);
    close(
        l.driver_stress,
        l.force / (0.15 * FOUR_INCH * gear::lewis_factor(96)),
        1e-12,
    );
}

#[test]
fn hornbeam_cogs_carry_a_small_mill_and_beech_ones_less_so() {
    let m = Mesh::new(
        Gear::new("pit", 96, FOUR_INCH).unwrap(),
        Gear::new("wallower", 33, FOUR_INCH).unwrap(),
    )
    .unwrap();
    let l = m.load(6000.0, 6.0, 0.15).unwrap();
    let iron = gear::material("cast-iron").unwrap();
    let (hornbeam, _) = l.usage(&gear::material("hornbeam").unwrap(), &iron);
    let (beech, _) = l.usage(&gear::material("beech").unwrap(), &iron);
    assert!(hornbeam < 1.0, "{hornbeam}");
    assert!(beech > hornbeam);
}

#[test]
fn a_load_needs_a_face_and_a_speed() {
    let m = Mesh::new(
        Gear::new("a", 40, FOUR_INCH).unwrap(),
        Gear::new("b", 20, FOUR_INCH).unwrap(),
    )
    .unwrap();
    assert!(m.load(1000.0, 10.0, 0.0).is_err());
    assert!(m.load(1000.0, 0.0, 0.1).is_err());
    assert!(m.load(-1.0, 10.0, 0.1).is_err());
}

use leatwright::gear::{Counts, Ranges};

#[test]
fn search_finds_hunting_trains_near_the_ratio() {
    let found = gear::search(6.0, 120.0, 0.005, &Ranges::default(), 10).unwrap();
    assert_eq!(found.len(), 10);
    for c in &found {
        assert!((c.step_up() / 20.0 - 1.0).abs() <= 0.005, "{c:?}");
        assert_eq!(leatwright::numeric::gcd(c.pit as u64, c.wallower as u64), 1);
        assert_eq!(leatwright::numeric::gcd(c.spur as u64, c.nut as u64), 1);
    }
    // nearest first
    let err = |c: &Counts| (c.step_up() / 20.0 - 1.0).abs();
    for w in found.windows(2) {
        assert!(err(&w[0]) <= err(&w[1]) + 1e-15);
    }
}

#[test]
fn search_keeps_to_the_ranges() {
    let r = Ranges {
        pit: (90, 100),
        wallower: (30, 34),
        spur: (110, 130),
        nut: (17, 21),
    };
    for c in gear::search(5.5, 115.0, 0.02, &r, 50).unwrap() {
        assert!((90..=100).contains(&c.pit) && (30..=34).contains(&c.wallower));
        assert!((110..=130).contains(&c.spur) && (17..=21).contains(&c.nut));
    }
}

#[test]
fn search_says_when_nothing_fits() {
    let r = Ranges {
        pit: (60, 61),
        wallower: (40, 41),
        spur: (80, 81),
        nut: (29, 30),
    };
    let err = gear::search(6.0, 150.0, 0.001, &r, 5).unwrap_err();
    assert!(err.to_string().contains("no hunting train"), "{err}");
    assert!(gear::search(0.0, 120.0, 0.01, &Ranges::default(), 5).is_err());
}

#[test]
fn counts_step_up() {
    let c = Counts {
        pit: 97,
        wallower: 33,
        spur: 121,
        nut: 19,
    };
    close(c.step_up(), 97.0 / 33.0 * 121.0 / 19.0, 1e-12);
}

use common::run;

#[test]
fn gears_command_lists_the_train() {
    let (code, out) = run(&[
        "gears",
        "--pit",
        "97",
        "--wallower",
        "33",
        "--spur",
        "121",
        "--nut",
        "19",
        "--pitch",
        "4 in",
        "--spur-pitch",
        "3 in",
        "--rpm",
        "6 rpm",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("stone nut"), "{out}");
    assert!(
        out.contains("stones turn 18.72 times as fast as the wheel, at 112.32 rpm"),
        "{out}"
    );
    assert!(!out.contains("repeats"), "{out}");
}

#[test]
fn gears_command_flags_a_train_that_does_not_hunt() {
    let (code, out) = run(&[
        "gears",
        "--pit",
        "96",
        "--wallower",
        "32",
        "--spur",
        "120",
        "--nut",
        "20",
        "--pitch",
        "4 in",
        "--rpm",
        "6 rpm",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("no, repeats every 1 turns"), "{out}");
}

#[test]
fn gears_command_loads_the_cogs() {
    let (code, out) = run(&[
        "--imperial",
        "gears",
        "--pit",
        "97",
        "--wallower",
        "33",
        "--spur",
        "121",
        "--nut",
        "19",
        "--pitch",
        "4 in",
        "--rpm",
        "6 rpm",
        "--power",
        "8 hp",
        "--cogs",
        "apple",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("apple cogs into cast-iron"), "{out}");
    assert!(out.contains("pit wheel to wallower"), "{out}");
    assert!(out.contains("lbf"), "{out}");
}

#[test]
fn gears_command_flags_overloaded_cogs() {
    let (code, out) = run(&[
        "gears",
        "--pit",
        "97",
        "--wallower",
        "33",
        "--spur",
        "121",
        "--nut",
        "19",
        "--pitch",
        "2 in",
        "--rpm",
        "6 rpm",
        "--power",
        "40 kW",
        "--face",
        "3 in",
        "--cogs",
        "beech",
    ]);
    assert_eq!(code, 3, "{out}");
}

#[test]
fn train_command_lists_hunting_trains() {
    let (code, out) = run(&[
        "train",
        "--wheel-rpm",
        "6 rpm",
        "--stone-rpm",
        "120 rpm",
        "--count",
        "5",
    ]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.lines().count(), 6, "{out}");
    assert!(out.starts_with("pit"), "{out}");
}
