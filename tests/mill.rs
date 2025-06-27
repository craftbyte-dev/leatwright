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

use common::run;

fn write_mill(name: &str, text: &str) -> String {
    let path = common::temp(name);
    std::fs::write(&path, text).unwrap();
    path.display().to_string()
}

#[test]
fn info_reports_the_whole_mill_in_its_own_units() {
    let path = write_mill("info.toml", MILL);
    let (code, out) = run(&["info", &path]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("mill:"), "{out}");
    assert!(out.contains("Test Mill"), "{out}");
    assert!(out.contains("cusec"), "{out}");
    assert!(
        out.contains("the stones, after 8% lost in the gearing"),
        "{out}"
    );
    assert!(out.lines().any(|l| l.starts_with("east")), "{out}");
    assert!(out.contains("every pair hunting"), "{out}");
    assert!(out.contains("shaft: oak needs"), "{out}");
    assert!(out.contains("the heavier gudgeon bears"), "{out}");
    assert!(out.contains("leat: "), "{out}");
}

#[test]
fn info_in_metric_when_asked() {
    let path = write_mill("info-metric.toml", MILL);
    let (code, out) = run(&["--metric", "info", &path]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("m3/s"), "{out}");
    assert!(!out.contains("cusec"), "{out}");
    let (code, out) = run(&["--metric", "--imperial", "info", &path]);
    assert_eq!(code, 2, "{out}");
}

#[test]
fn stone_work_shares_the_power() {
    let m = mill(MILL).unwrap();
    let work = m.stone_work(8000.0, 6.0, 0.1);
    assert_eq!(work.len(), 2);
    close(work[0].power, 3600.0, 1e-12);
    // the second nut has more teeth, so its stones turn slower
    assert!(work[1].rpm < work[0].rpm);
    assert!(work.iter().all(|w| w.rate > 0.0));
}

#[test]
fn a_pond_by_table_or_by_basin() {
    let table = format!("{MILL}\n[pond]\nlevels = [\"50 m\", \"51 m\", \"52.3 m\"]\nareas = [\"200 m2\", \"900 m2\", \"1400 m2\"]\nbywash = \"2 m\"\n");
    let m = mill(&table).unwrap();
    close(m.pond.unwrap().crest(), 52.3, 1e-12);
    let basin = format!("{MILL}\n[pond]\nfloor = \"50.8 m\"\ndepth = \"1.5 m\"\narea = \"0.3 acre\"\nbywash = \"2 m\"\nhours = \"07:00-17:00\"\n");
    let m = mill(&basin).unwrap();
    assert_eq!(m.hours.unwrap().len(), 1);
    let half = format!("{MILL}\n[pond]\nfloor = \"50.8 m\"\nbywash = \"2 m\"\n");
    let err = mill(&half).unwrap_err();
    assert!(err.to_string().contains("depth is missing"), "{err}");
}

#[test]
fn gear_loss_grows_with_the_meshes() {
    let m = mill(MILL).unwrap();
    close(m.gear_loss(), 1.0 - 0.96_f64.powi(2), 1e-12);
    let bare = mill(&MILL.replace("[gearing]\npit = 97\nwallower = 33\nspur = 121\nnuts = [19, 21]\npitch = \"4 in\"\nspur_pitch = \"3 in\"\n", "")).unwrap();
    assert_eq!(bare.gear_loss(), 0.0);
}

#[test]
fn the_tail_table_falls_as_the_river_rises() {
    let m = Mill::read(Path::new(&common::example("cleave-end.toml"))).unwrap();
    let rpm = m.working_point().unwrap().rpm;
    let t = m.tail_table(rpm, 8.0).unwrap().unwrap();
    assert_eq!(t.levels.len(), 40);
    for w in t.powers.windows(2) {
        assert!(w[1] <= w[0] + 1e-9);
    }
    close(t.share(t.levels[0]), 1.0, 1e-12);
    assert!(t.share(*t.levels.last().unwrap()) < 0.9);
    close(
        t.power(t.levels[3]),
        m.power_in_tail(rpm, t.levels[3]).unwrap(),
        1e-9,
    );
    // a mill with no rating has no table
    let plain = mill(MILL).unwrap();
    assert!(plain.tail_table(rpm, 8.0).unwrap().is_none());
}

#[test]
fn a_mill_file_can_set_hands_off_flows_by_month() {
    let months = (0..12)
        .map(|i| {
            if (3..6).contains(&i) {
                "\"200 l/s\""
            } else {
                "\"60 l/s\""
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let text = MILL.replace(
        "max_rate = \"250 l/s\"",
        &format!("max_rate = \"250 l/s\"\nhands_off_months = [{months}]"),
    );
    let m = mill(&text).unwrap();
    close(m.licence.unwrap().hands_off_in(5), 0.2, 1e-12);
    let short = MILL.replace(
        "max_rate = \"250 l/s\"",
        "max_rate = \"250 l/s\"\nhands_off_months = [\"60 l/s\"]",
    );
    assert!(mill(&short)
        .unwrap_err()
        .to_string()
        .contains("twelve flows"));
}
