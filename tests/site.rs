mod common;

use leatwright::site::Site;
use std::path::Path;

const SMALL: &str = r#"
name = "Test Mill"

[wheel]
diameter = "13 ft"
width = "4 ft"
head = "15 ft"
flow = "150 l/s"
"#;

#[test]
fn a_small_mill_reads_with_defaults() {
    let s = Site::parse("t.toml", SMALL, Path::new("/mills")).unwrap();
    assert_eq!(s.name, "Test Mill");
    assert_eq!(s.wheel.kind, "overshot");
    assert!(s.leat.is_none() && s.river.is_none() && s.stones.is_empty());
    assert_eq!(s.resolve("flows.csv"), Path::new("/mills/flows.csv"));
    assert_eq!(s.resolve("/abs/flows.csv"), Path::new("/abs/flows.csv"));
}

#[test]
fn a_full_mill_reads_every_part() {
    let text = r#"
name = "Full Mill"
units = "imperial"
datum = "Ordnance Datum Newlyn"

[river]
flows = "flows.csv"
hands_off = "60 l/s"
share = 0.5
max_rate = "250 l/s"

[leat]
intake_bed = "51.95 m"

[[leat.reach]]
name = "upper"
length = "380 m"
fall = "0.19 m"
bottom = "1.2 m"
banks = 1.5
lining = "weedy"
bank = "0.9 m"

[[leat.reach]]
name = "launder"
length = "12 m"
fall = "0.02 m"
width = "0.9 m"
lining = "timber"

[wheel]
diameter = "13 ft"
width = "4 ft"
head = "15 ft"
flow = "150 l/s"
buckets = 40

[gearing]
pit = 97
wallower = 33
spur = 121
nuts = [19, 19]
pitch = "4 in"

[shaft]
span = "12 ft"

[[stones]]
name = "east"
diameter = "4 ft"

[[stones]]
name = "west"
diameter = "4 ft 6 in"
kind = "peak"
product = "barley-meal"

[tail]
level = "47.8 m"
"#;
    let s = Site::parse("full.toml", text, Path::new(".")).unwrap();
    let leat = s.leat.unwrap();
    assert_eq!(leat.reaches.len(), 2);
    assert_eq!(leat.reaches[1].lining, "timber");
    assert_eq!(leat.reaches[0].banks, Some(1.5));
    assert_eq!(s.gearing.unwrap().nuts, vec![19, 19]);
    assert_eq!(s.stones.len(), 2);
    assert_eq!(s.stones[1].product.as_deref(), Some("barley-meal"));
    assert_eq!(s.tail.unwrap().level, "47.8 m");
}

#[test]
fn a_misspelt_key_is_refused() {
    let text = SMALL.replace("head =", "haed =");
    let err = Site::parse("t.toml", &text, Path::new(".")).unwrap_err();
    assert!(err.to_string().starts_with("t.toml:"), "{err}");
    assert!(err.to_string().contains("haed"), "{err}");
}

#[test]
fn a_mill_needs_a_name_and_a_wheel() {
    let err = Site::parse("t.toml", &SMALL.replace("Test Mill", " "), Path::new(".")).unwrap_err();
    assert!(err.to_string().contains("needs a name"), "{err}");
    let err = Site::parse("t.toml", "name = \"x\"\n", Path::new(".")).unwrap_err();
    assert!(err.to_string().contains("wheel"), "{err}");
}

#[test]
fn reading_a_file_takes_paths_from_its_directory() {
    let path = common::temp("site-read.toml");
    std::fs::write(&path, SMALL).unwrap();
    let s = Site::read(&path).unwrap();
    assert_eq!(s.resolve("x.csv"), path.parent().unwrap().join("x.csv"));
    let err = Site::read(Path::new("no/such/mill.toml")).unwrap_err();
    assert!(err.to_string().starts_with("no/such/mill.toml"), "{err}");
}
