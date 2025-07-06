mod common;

use common::close;
use leatwright::screw::Screw;
use std::f64::consts::PI;

#[test]
fn a_level_screw_holds_the_ring_below_the_top_of_its_core() {
    // laid level, every bucket fills to the top of the core: per turn that is the ring
    // between core and trough over one pitch, less the cap of the trough above the core
    let (ro, ri, pitch) = (1.0, 0.5, 1.2);
    let s = Screw::new(ro, ri, pitch, 3, 1e-9).unwrap();
    let theta = 2.0 * (ri / ro).acos();
    let cap = ro * ro / 2.0 * (theta - theta.sin());
    let want = pitch * (PI * (ro * ro - ri * ri) - cap);
    close(s.volume_per_turn(), want, 0.01);
}

#[test]
fn a_steeper_screw_holds_less() {
    let flat = Screw::new(1.0, 0.5, 2.0, 3, 15f64.to_radians()).unwrap();
    let steep = Screw::new(1.0, 0.5, 2.0, 3, 30f64.to_radians()).unwrap();
    assert!(steep.volume_per_turn() < flat.volume_per_turn());
}

#[test]
fn a_bigger_screw_holds_about_the_cube_of_its_size_more() {
    let small = Screw::usual(2.0).unwrap();
    let big = Screw::usual(3.0).unwrap();
    close(
        big.volume_per_turn() / small.volume_per_turn(),
        1.5_f64.powi(3),
        0.01,
    );
}

#[test]
fn the_usual_proportions() {
    let s = Screw::usual(2.4).unwrap();
    close(s.outer, 1.2, 1e-12);
    close(s.inner, 0.6, 1e-12);
    close(s.pitch, 2.88, 1e-12);
    assert_eq!(s.blades, 3);
    close(
        s.lean(),
        2.88 * 22f64.to_radians().tan() / (2.0 * PI),
        1e-12,
    );
    // a working screw fills a good part of its swept volume each turn
    let swept = PI * (1.2_f64.powi(2) - 0.36) * 2.88;
    let share = s.volume_per_turn() / swept;
    assert!(share > 0.2 && share < 0.6, "{share}");
}

#[test]
fn the_spill_level_is_below_the_top_of_the_core_on_a_slope() {
    let s = Screw::usual(2.0).unwrap();
    assert!(s.spill_level() < s.inner);
}

#[test]
fn screws_refuse_what_cannot_hold_water() {
    assert!(Screw::new(1.0, 1.2, 2.0, 3, 0.4).is_err());
    assert!(Screw::new(1.0, 0.5, 2.0, 0, 0.4).is_err());
    assert!(Screw::new(1.0, 0.5, 2.0, 3, 50f64.to_radians()).is_err());
    let err = Screw::new(1.0, 0.2, 6.0, 3, 35f64.to_radians()).unwrap_err();
    assert!(err.to_string().contains("too coarse"), "{err}");
}

use common::run;
use leatwright::screw::{self, ScrewSite};

#[test]
fn muyskens_top_speed() {
    close(screw::top_speed(1.0), 50.0, 1e-12);
    close(screw::top_speed(8.0), 12.5, 1e-12);
}

#[test]
fn length_turns_and_capacity() {
    let site = ScrewSite::new(Screw::usual(2.0).unwrap(), 3.0, 0.005).unwrap();
    close(site.length(), 3.0 / 22f64.to_radians().sin(), 1e-12);
    close(site.turns(), site.length() / 2.4, 1e-12);
    close(
        site.capacity(30.0),
        site.screw.volume_per_turn() / 2.0,
        1e-12,
    );
    close(site.leakage(), 2.5 * 0.005 * 2.0_f64.powf(1.5), 1e-12);
}

#[test]
fn a_screw_matched_to_its_flow_works_at_about_eighty_per_cent() {
    let site = ScrewSite::new(Screw::usual(2.0).unwrap(), 3.0, 0.005).unwrap();
    let q = site.capacity(screw::top_speed(2.0)) * 0.9;
    let p = site.perform(q, site.matched_speed(q)).unwrap();
    assert!(
        p.efficiency > 0.7 && p.efficiency < 0.88,
        "{}",
        p.efficiency
    );
    close(p.fill_ratio, 1.0, 1e-9);
    assert_eq!(p.overflow, 0.0);
}

#[test]
fn a_fixed_speed_screw_loses_efficiency_at_low_flow() {
    let site = ScrewSite::new(Screw::usual(2.0).unwrap(), 3.0, 0.005).unwrap();
    let top = screw::top_speed(2.0);
    let full = site.capacity(top);
    let fixed_low = site.perform(0.3 * full, top).unwrap();
    let matched_low = site
        .perform(0.3 * full, site.matched_speed(0.3 * full))
        .unwrap();
    assert!(matched_low.efficiency > fixed_low.efficiency + 0.05);
}

#[test]
fn too_much_water_spills_over_the_core() {
    let site = ScrewSite::new(Screw::usual(1.5).unwrap(), 2.0, 0.004).unwrap();
    let top = screw::top_speed(1.5);
    let p = site.perform(site.capacity(top) * 2.0, top).unwrap();
    assert!(p.overflow > 0.4, "{}", p.overflow);
}

#[test]
fn a_wide_gap_is_refused() {
    assert!(ScrewSite::new(Screw::usual(1.0).unwrap(), 2.0, 0.03).is_err());
    assert!(ScrewSite::new(Screw::usual(1.0).unwrap(), 0.0, 0.003).is_err());
}

#[test]
fn screw_command_matches_its_speed() {
    let (code, out) = run(&[
        "screw",
        "--diameter",
        "2.4 m",
        "--head",
        "2.5 m",
        "--flow",
        "1.5 m3/s",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("matched to the flow"), "{out}");
    assert!(out.contains("3 blades 2.400 m across"), "{out}");
    assert!(!out.contains("spilling"), "{out}");
}

#[test]
fn screw_command_at_a_fixed_speed_that_spills() {
    let (code, out) = run(&[
        "--imperial",
        "screw",
        "--diameter",
        "1.5 m",
        "--head",
        "6 ft",
        "--flow",
        "4 m3/s",
        "--rpm",
        "20 rpm",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("spilling over the core"), "{out}");
    assert!(out.contains("hp"), "{out}");
}

#[test]
fn screw_command_curve_shows_matched_speed_paying_at_low_flow() {
    let (code, out) = run(&[
        "screw",
        "--diameter",
        "2.4 m",
        "--head",
        "2.5 m",
        "--flow",
        "1.5 m3/s",
        "--curve",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("with the speed matched to the flow"), "{out}");
    let rows: Vec<&str> = out
        .lines()
        .filter(|l| l.matches('%').count() == 2)
        .collect();
    assert_eq!(rows.len(), 5, "{out}");
    // at a fifth of the flow the matched screw beats the fixed one
    let first: Vec<&str> = rows[0].split_whitespace().collect();
    let pct = |s: &str| s.trim_end_matches('%').parse::<f64>().unwrap();
    assert!(pct(first[7]) > pct(first[4]), "{}", rows[0]);
}

#[test]
fn screw_command_draws_its_curves() {
    let path = common::temp("screw.svg");
    let p = path.display().to_string();
    let (code, out) = run(&[
        "screw",
        "--diameter",
        "2.4 m",
        "--head",
        "2.5 m",
        "--flow",
        "1.5 m3/s",
        "--svg",
        &p,
    ]);
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("Screw efficiency against flow"));
    assert_eq!(text.matches("<polyline").count(), 2);
}
