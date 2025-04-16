mod common;

use common::close;
use leatwright::machine::Machine;
use leatwright::mill::Mill;
use leatwright::site::Site;
use leatwright::units::System;
use std::path::Path;

const MILL: &str = r#"
name = "Test Mill"
units = "imperial"

[river]
hands_off = "60 l/s"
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

[wheel]
diameter = "13 ft"
width = "4 ft"
head_level = "52.3 m"
flow = "150 l/s"
rpm = "6 rpm"

[gearing]
pit = 97
wallower = 33
spur = 121
nuts = [19, 21]
pitch = "4 in"
spur_pitch = "3 in"

[shaft]
span = "12 ft"
offset = "4 ft"

[[stones]]
name = "east"
diameter = "4 ft"

[[stones]]
name = "west"
diameter = "4 ft 6 in"
kind = "peak"
product = "barley"

[tail]
level = "47.73 m"
"#;

fn mill(text: &str) -> leatwright::Result<Mill> {
    Mill::from_site(&Site::parse("t.toml", text, Path::new("."))?)
}

#[test]
fn a_mill_builds_every_part() {
    let m = mill(MILL).unwrap();
    assert_eq!(m.system, System::Imperial);
    close(m.wheel.head(), 52.3 - 47.73, 1e-12);
    assert!(matches!(m.wheel, Machine::Overshot(_)));
    close(m.flow, 0.15, 1e-12);
    close(m.rpm.unwrap(), 6.0, 1e-12);
    assert!(m.wheel_mass > 1000.0);
    let g = m.gearing.unwrap();
    assert_eq!(g.trains.len(), 2);
    assert_eq!(g.cogs.name, "hornbeam");
    assert_eq!(m.stones[1].product.name, "barley-meal");
    assert_eq!(m.stones[1].pair.kind.name, "peak");
    close(m.shaft.unwrap().offset, 4.0 * 0.3048, 1e-12);
    assert_eq!(m.leat.unwrap().reaches.len(), 1);
    close(m.licence.unwrap().hands_off, 0.06, 1e-12);
}

#[test]
fn errors_name_their_key() {
    let err = mill(&MILL.replace("diameter = \"13 ft\"", "diameter = \"13\"")).unwrap_err();
    assert!(err.to_string().starts_with("wheel.diameter:"), "{err}");
    let err = mill(&MILL.replace("lining = \"weedy\"", "lining = \"glass\"")).unwrap_err();
    assert!(
        err.to_string().starts_with("leat.reach 1 (upper):"),
        "{err}"
    );
    let err = mill(&MILL.replace("kind = \"peak\"", "kind = \"granite\"")).unwrap_err();
    assert!(err.to_string().starts_with("stones 2 (west):"), "{err}");
}

#[test]
fn a_head_needs_a_level_or_a_figure() {
    let err = mill(&MILL.replace("[tail]\nlevel = \"47.73 m\"", "")).unwrap_err();
    assert!(err.to_string().contains("give head"), "{err}");
    let err = mill(&MILL.replace("47.73 m", "53 m")).unwrap_err();
    assert!(err.to_string().contains("below the tail"), "{err}");
    let m = mill(&MILL.replace("head_level = \"52.3 m\"", "head = \"15 ft\"")).unwrap();
    close(m.wheel.head(), 15.0 * 0.3048, 1e-12);
}

#[test]
fn nuts_and_stones_must_pair_up() {
    let err = mill(&MILL.replace("nuts = [19, 21]", "nuts = [19]")).unwrap_err();
    assert!(
        err.to_string().contains("1 stone nuts for 2 pairs"),
        "{err}"
    );
    let err = mill(&MILL.replace("nuts = [19, 21]", "nuts = []")).unwrap_err();
    assert!(err.to_string().contains("stone nut for each pair"), "{err}");
}

#[test]
fn half_a_licence_is_refused() {
    let err = mill(&MILL.replace("max_rate = \"250 l/s\"", "")).unwrap_err();
    assert!(
        err.to_string().contains("both hands_off and max_rate"),
        "{err}"
    );
}

#[test]
fn a_breast_wheel_from_a_file_weighs_nothing_unless_told() {
    let text = MILL
        .replace(
            "[wheel]\n",
            "[wheel]\nkind = \"high-breast\"\nbuckets = 48\n",
        )
        .replace("diameter = \"13 ft\"", "diameter = \"16 ft\"")
        .replace("head_level = \"52.3 m\"", "head = \"13 ft\"");
    let m = mill(&text).unwrap();
    assert!(matches!(m.wheel, Machine::Breast(_)));
    assert_eq!(m.wheel_mass, 0.0);
}
