mod common;

use common::run;
use leatwright::mill::Mill;
use leatwright::site::Site;
use leatwright::template;
use leatwright::wheel::Kind;
use std::path::Path;

fn build(text: &str) -> Mill {
    Mill::from_site(&Site::parse("new", text, Path::new(".")).unwrap()).unwrap()
}

#[test]
fn a_high_fall_gets_a_gravity_wheel_with_hunting_gears() {
    let text = template::mill_file("Test Mill", 4.5, 0.15, None).unwrap();
    let m = build(&text);
    assert!(m.wheel.kind().gravity(), "{text}");
    let g = m.gearing.as_ref().unwrap();
    assert!(g.trains.iter().all(|t| t.not_hunting().is_empty()));
    assert_eq!(g.trains.len(), m.stones.len());
    // the train brings the stones within a couple of per cent of their usual speed
    let p = m.working_point().unwrap();
    let rpm = p.rpm * g.trains[0].step_up();
    let usual = m.stones[0].pair.usual_speed();
    assert!((rpm / usual - 1.0).abs() < 0.021, "{rpm} {usual}");
}

#[test]
fn a_big_low_site_gets_more_pairs() {
    let small = build(&template::mill_file("Small", 4.5, 0.08, None).unwrap());
    let big = build(&template::mill_file("Big", 3.0, 1.2, None).unwrap());
    assert!(big.stones.len() > small.stones.len());
}

#[test]
fn the_kind_can_be_chosen() {
    let text = template::mill_file("Breast Mill", 3.5, 0.5, Some(Kind::HighBreast)).unwrap();
    assert!(text.contains("kind = \"high-breast\""), "{text}");
    build(&text);
    assert!(template::mill_file("Screw", 3.0, 1.0, Some(Kind::Screw)).is_err());
}

#[test]
fn names_and_impossible_sites_are_refused() {
    assert!(template::mill_file(" ", 4.0, 0.1, None).is_err());
    assert!(template::mill_file("A \"quoted\" mill", 4.0, 0.1, None).is_err());
    assert!(template::mill_file("Low", 0.4, 0.05, Some(Kind::Overshot)).is_err());
}

#[test]
fn new_command_writes_and_will_not_overwrite() {
    let path = common::temp("new-mill.toml");
    let _ = std::fs::remove_file(&path);
    let p = path.display().to_string();
    let words = [
        "new",
        "--name",
        "Fresh Mill",
        "--head",
        "12 ft",
        "--flow",
        "4 cusec",
        "--output",
        &p,
    ];
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    let (code, out) = run(&["check", &p]);
    assert!(code == 0 || code == 3, "{out}");
    let (code, out) = run(&words);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("already exists"), "{out}");
    let (code, out) = run(&[
        "new", "--name", "Printed", "--head", "2 m", "--flow", "0.8 m3/s",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("# Printed: a first description"), "{out}");
}

#[test]
fn a_new_mill_with_a_pond_works_a_day() {
    let text = template::mill_file_with_pond("Ponded Mill", 4.5, 0.15, None, 3.0).unwrap();
    let m = build(&text);
    let p = m.pond.as_ref().unwrap();
    // three hours of 0.15 m3/s in a basin dug 1.5 m, its banks taking a little off the floor
    let held = p.storage(p.crest());
    assert!(
        held > 0.8 * 0.15 * 3.0 * 3600.0 && held < 0.15 * 3.0 * 3600.0 * 1.01,
        "{held}"
    );
    assert_eq!(m.hours.as_ref().unwrap().len(), 2);
    assert!(template::mill_file_with_pond("Ponded Mill", 4.5, 0.15, None, 30.0).is_err());
}

#[test]
fn new_command_with_a_pond_then_a_day() {
    let path = common::temp("new-pond.toml");
    let _ = std::fs::remove_file(&path);
    let p = path.display().to_string();
    let (code, out) = run(&[
        "new",
        "--name",
        "Pond Mill",
        "--head",
        "15 ft",
        "--flow",
        "150 l/s",
        "--pond",
        "4",
        "--output",
        &p,
    ]);
    assert_eq!(code, 0, "{out}");
    let (code, out) = run(&["day", &p, "--inflow", "60 l/s"]);
    assert!(code == 0 || code == 3, "{out}");
    assert!(out.contains("hours worked"), "{out}");
}
