mod common;

use common::run;
use leatwright::bucket::Buckets;
use leatwright::drawings;
use leatwright::licence::Licence;
use leatwright::overshot::Overshot;

#[test]
fn the_wheel_drawing_has_every_board_and_some_water() {
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    let w = Overshot::new(b, 4.6, 0.1).unwrap();
    let svg = drawings::overshot(&w, 0.15, 6.0).unwrap();
    assert!(svg.starts_with("<svg"));
    // forty boards plus the jet
    assert_eq!(svg.matches("<polyline").count(), 41);
    let water = svg.matches("<polygon").count();
    assert!(water > 10 && water < 30, "{water}");
    assert!(svg.contains("spills from"));
}

#[test]
fn the_duration_drawing_shows_the_licence_when_given() {
    let flows: Vec<f64> = (1..=300).map(|i| i as f64 / 100.0).collect();
    let plain = drawings::duration(&flows, None).unwrap();
    assert_eq!(plain.matches("<polyline").count(), 1);
    let l = Licence::new(0.3, 0.5, 1.0, None).unwrap();
    let with = drawings::duration(&flows, Some(&l)).unwrap();
    assert_eq!(with.matches("<polyline").count(), 3);
    assert!(with.contains("left in the river"));
    assert!(drawings::duration(&[], None).is_err());
}

#[test]
fn buckets_command_draws_the_wheel() {
    let path = common::temp("wheel.svg");
    let p = path.display().to_string();
    let (code, out) = run(&[
        "buckets",
        "--diameter",
        "13 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
        "--flow",
        "0.15 m3/s",
        "--rpm",
        "6 rpm",
        "--svg",
        &p,
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("drawn in"), "{out}");
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("Overshot wheel at 6.0 rpm"));
}
