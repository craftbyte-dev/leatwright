mod common;

use common::close;
use leatwright::stones::{self, Pair, KINDS};
use std::f64::consts::PI;

fn four_foot() -> Pair {
    Pair::new(stones::kind("french-burr").unwrap(), 1.22, 0.3).unwrap()
}

#[test]
fn kinds_by_name() {
    assert_eq!(stones::kind("French Burr").unwrap().name, "french-burr");
    assert_eq!(stones::kind("burr").unwrap().name, "french-burr");
    assert_eq!(stones::kind("peak").unwrap().density, 2550.0);
    assert!(stones::kind("granite")
        .unwrap_err()
        .to_string()
        .contains("cullin"));
    assert_eq!(KINDS.len(), 4);
}

#[test]
fn a_four_foot_stone_runs_near_125_rpm() {
    let p = four_foot();
    let n = p.usual_speed();
    assert!(n > 120.0 && n < 130.0, "{n}");
    close(p.rim_speed(n), 8.0, 1e-12);
    let five = Pair::new(stones::kind("peak").unwrap(), 1.52, 0.35).unwrap();
    assert!(five.usual_speed() < n);
}

#[test]
fn face_and_runner_weight() {
    let p = four_foot();
    close(
        p.face(),
        PI / 4.0 * (1.22_f64.powi(2) - 0.305_f64.powi(2)),
        1e-12,
    );
    // a four foot burr runner a foot thick weighs near a ton
    let m = p.runner_mass();
    assert!(m > 700.0 && m < 1100.0, "{m}");
}

#[test]
fn capacity_grows_with_speed() {
    let p = four_foot();
    let n = p.usual_speed();
    close(p.capacity(n), 95.0 * p.face(), 1e-12);
    close(p.capacity(2.0 * n), 2.0 * p.capacity(n), 1e-12);
}

#[test]
fn power_and_rate_invert_each_other() {
    let p = four_foot();
    let n = p.usual_speed();
    let power = p.power_at(n, 80.0, 20.0);
    close(power, p.idle_power(n) + 1600.0, 1e-12);
    close(p.rate_at(n, power, 20.0).unwrap(), 80.0, 1e-12);
}

#[test]
fn a_pair_cannot_grind_more_than_its_face_takes() {
    let p = four_foot();
    let n = p.usual_speed();
    close(p.rate_at(n, 50_000.0, 20.0).unwrap(), p.capacity(n), 1e-12);
    assert_eq!(p.rate_at(n, 100.0, 20.0).unwrap(), 0.0);
    assert!(p.rate_at(n, 1000.0, 0.0).is_err());
}

#[test]
fn pairs_refuse_odd_sizes() {
    let k = stones::kind("peak").unwrap();
    assert!(Pair::new(k, 0.3, 0.1).is_err());
    assert!(Pair::new(k, 1.2, 0.8).is_err());
    assert!(Pair::new(k, 1.2, 0.0).is_err());
}

use common::run;

#[test]
fn stones_command_describes_a_pair() {
    let (code, out) = run(&["stones", "--diameter", "4 ft", "--thickness", "11 in"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("french-burr 1219 mm across"), "{out}");
    assert!(out.contains("usual speed:"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("white-flour")), "{out}");
    assert!(!out.contains("note"), "{out}");
}

#[test]
fn stones_command_flags_a_racing_runner() {
    let (code, out) = run(&[
        "--imperial",
        "stones",
        "--diameter",
        "5 ft",
        "--kind",
        "peak",
        "--rpm",
        "160 rpm",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("note: a skirt at"), "{out}");
    assert!(out.contains("lb"), "{out}");
}

#[test]
fn grind_command_makes_a_day_of_flour() {
    let (code, out) = run(&[
        "grind",
        "--diameter",
        "4 ft",
        "--product",
        "white flour",
        "--power",
        "5 kW",
        "--pairs",
        "2",
        "--hours",
        "10",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("making:"), "{out}");
    assert!(out.contains("held by the power"), "{out}");
    assert!(out.contains("of bran and sharps"), "{out}");
}

#[test]
fn grind_command_with_power_to_spare_is_held_by_the_face() {
    let (code, out) = run(&[
        "grind",
        "--diameter",
        "3 ft",
        "--product",
        "barley",
        "--power",
        "20 kW",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("held by the stones' face"), "{out}");
    let (code, out) = run(&[
        "grind",
        "--diameter",
        "4 ft",
        "--power",
        "5 kW",
        "--pairs",
        "20",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("1 to 12 pairs"), "{out}");
}

#[test]
fn dressing_and_the_runners_life() {
    let p = four_foot();
    close(p.dressings(240.0), 2.0, 1e-12);
    // 0.3 m worn to 0.15 m at two dressings of 2 mm a year
    close(p.runner_life(240.0).unwrap(), 0.15 / 0.004, 1e-9);
    assert!(p.runner_life(0.0).is_none());
    let peak = Pair::new(stones::kind("peak").unwrap(), 1.22, 0.3).unwrap();
    assert!(peak.dressings(240.0) > p.dressings(240.0));
}

#[test]
fn stones_command_with_a_years_grinding() {
    let (code, out) = run(&["stones", "--diameter", "4 ft", "--tonnes", "200 t"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("dressed 1.7 times a year"), "{out}");
    assert!(out.contains("years"), "{out}");
}
