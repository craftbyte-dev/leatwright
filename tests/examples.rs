mod common;

use common::{example, run};
use leatwright::machine::Machine;
use leatwright::mill::Mill;
use leatwright::wheel::Kind;
use std::path::Path;

const MILLS: [&str; 4] = [
    "cleave-end.toml",
    "brindle-weir.toml",
    "marrowby.toml",
    "wetherhope.toml",
];

#[test]
fn every_example_mill_builds() {
    for name in MILLS {
        let m = Mill::read(Path::new(&example(name))).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!m.stones.is_empty(), "{name}");
        let p = m.working_point().unwrap();
        assert!(
            p.efficiency > 0.3 && p.efficiency < 0.9,
            "{name}: {}",
            p.efficiency
        );
    }
}

#[test]
fn cleave_end_is_an_overshot_with_its_record() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    assert_eq!(m.wheel.kind(), Kind::Overshot);
    let s = m.series.as_ref().unwrap();
    assert_eq!(s.flows.len(), 3 * 365);
    assert_eq!(s.missing(), 3);
    assert_eq!(m.leat.as_ref().unwrap().reaches.len(), 3);
    assert_eq!(m.stones.len(), 2);
    assert!(m.licence.is_some());
}

#[test]
fn brindle_weir_is_a_breast_wheel_with_a_culvert() {
    let m = Mill::read(Path::new(&example("brindle-weir.toml"))).unwrap();
    assert!(matches!(m.wheel, Machine::Breast(_)));
    let leat = m.leat.unwrap();
    assert!(leat.reaches[1].section.max_depth().is_finite());
    assert!(leat.uniform(m.flow).is_ok());
}

#[test]
fn marrowby_is_a_poncelet_without_a_leat() {
    let m = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    assert_eq!(m.wheel.kind(), Kind::Poncelet);
    assert!(m.leat.is_none() && m.gearing.is_none());
}

#[test]
fn info_runs_on_every_example() {
    for name in MILLS {
        let (code, out) = run(&["info", &example(name)]);
        assert_eq!(code, 0, "{name}: {out}");
        assert!(out.contains("the wheel"), "{name}: {out}");
    }
}

#[test]
fn the_example_record_reads_through_the_flows_command() {
    let (code, out) = run(&["flows", &example("cleave-end-flows.csv"), "--suggest"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("2021-10-01 to 2024-09-29"), "{out}");
    assert!(out.contains("missing days:"), "{out}");
}

#[test]
fn the_example_record_looks_like_a_west_country_stream() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let s = m.series.unwrap().summary().unwrap();
    // a quarter to half a cumec on average, wet winters and dry summers
    assert!(s.mean > 0.2 && s.mean < 0.6, "{}", s.mean);
    let q = |p: f64| s.duration.iter().find(|d| d.0 == p).unwrap().1;
    assert!(q(95.0) < 0.5 * q(50.0), "{} against {}", q(95.0), q(50.0));
    let (jan, aug) = (s.monthly[0].unwrap(), s.monthly[7].unwrap());
    assert!(jan > 2.0 * aug, "January {jan}, August {aug}");
    let bfi = s.base_flow_index.unwrap();
    assert!(bfi > 0.4 && bfi < 0.9, "{bfi}");
}

#[test]
fn the_cleave_end_leat_carries_its_wheel_flow() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let leat = m.leat.unwrap();
    let rows = leat.uniform(m.flow).unwrap();
    for r in &rows {
        assert!(r.freeboard.unwrap() > 0.0, "{}: {:?}", r.name, r.freeboard);
    }
    // the river at the intake is high enough to send the set flow down the leat with the
    // pentrough held at the wheel's head level
    let need = leat
        .intake_level_for(m.flow, m.head_level.unwrap())
        .unwrap();
    assert!(need < m.intake_level.unwrap() + 0.05, "{need}");
}

#[test]
fn leat_command_on_cleave_end() {
    let svg = common::temp("leat.svg");
    let s = svg.display().to_string();
    let (code, out) = run(&[
        "--metric",
        "leat",
        &example("cleave-end.toml"),
        "--profile",
        "40",
        "--svg",
        &s,
    ]);
    assert!(code == 0 || code == 3, "{out}");
    assert!(out.contains("upper leat"), "{out}");
    assert!(out.contains("held up by the pentrough"), "{out}");
    assert!(out.contains("the leat carries"), "{out}");
    let text = std::fs::read_to_string(&svg).unwrap();
    assert!(text.contains("Leat long section"));
    assert_eq!(text.matches("<polyline").count(), 3);
}

#[test]
fn leat_command_notes_a_sluggish_flow_and_refuses_a_flood() {
    let (code, out) = run(&["leat", &example("brindle-weir.toml"), "--flow", "0.1 m3/s"]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("note: head race:"), "{out}");
    assert!(out.contains("silt"), "{out}");
    assert!(
        out.contains("falling freely at the end") || !out.contains("water surface"),
        "{out}"
    );
    let (code, out) = run(&["leat", &example("brindle-weir.toml"), "--flow", "3 m3/s"]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("lane culvert") && out.contains("runs full"),
        "{out}"
    );
}

#[test]
fn leat_command_needs_a_leat() {
    let (code, out) = run(&["leat", &example("marrowby.toml")]);
    assert_eq!(code, 2);
    assert!(out.contains("has no leat"), "{out}");
}

#[test]
fn cleave_end_has_its_pond_and_hours() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let p = m.pond.unwrap();
    assert!((p.crest() - 100.10).abs() < 1e-9);
    assert_eq!(m.hours.unwrap().len(), 2);
}

#[test]
fn pond_command_tables_the_storage() {
    let (code, out) = run(&["--metric", "pond", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("the pond holds"), "{out}");
    assert_eq!(
        out.lines().filter(|l| l.ends_with(" m3")).count(),
        7,
        "{out}"
    );
    let (code, out) = run(&["pond", &example("marrowby.toml")]);
    assert_eq!(code, 2);
    assert!(out.contains("has no pond"), "{out}");
}

#[test]
fn day_command_on_a_dry_summer_day() {
    let svg = common::temp("day.svg");
    let s = svg.display().to_string();
    let (code, out) = run(&[
        "--metric",
        "day",
        &example("cleave-end.toml"),
        "--inflow",
        "40 l/s",
        "--svg",
        &s,
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("hours lost to low water"), "{out}");
    assert!(out.contains("12:00"), "{out}");
    assert!(std::fs::read_to_string(&svg)
        .unwrap()
        .contains("A day at the mill"));
}

#[test]
fn day_command_on_a_wet_day_works_every_hour() {
    let (code, out) = run(&[
        "day",
        &example("cleave-end.toml"),
        "--inflow",
        "200 l/s",
        "--hours",
        "08:00-16:00",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("hours worked:            8.0"), "{out}");
}

#[test]
fn cleave_end_fits_its_tail_rating() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let r = m.rating.unwrap();
    assert!((r.zero - 95.3).abs() < 0.1, "{r:?}");
    assert!((r.level(0.3) - 95.52).abs() < 0.05, "{}", r.level(0.3));
    assert!((m.wheel_bottom().unwrap() - (95.52 + 4.0 * 0.0254)).abs() < 1e-9);
}

#[test]
fn rating_command_on_the_gaugings() {
    let (code, out) = run(&["rating", &example("cleave-end-gaugings.csv")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("Q = "), "{out}");
    assert!(out.contains("r squared"), "{out}");
    assert_eq!(
        out.lines()
            .filter(|l| l.ends_with('%') && l.starts_with(|c: char| c.is_ascii_digit()))
            .count(),
        10,
        "{out}"
    );
}

#[test]
fn tail_command_counts_the_flooded_days() {
    let (code, out) = run(&["--metric", "tail", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tail rises over it above"), "{out}");
    assert!(out.contains("Q1"), "{out}");
    assert!(
        out.contains("in an average year the tail stops the wheel on"),
        "{out}"
    );
    let (code, out) = run(&["tail", &example("brindle-weir.toml")]);
    assert_eq!(code, 2);
    assert!(out.contains("no tail rating"), "{out}");
}

#[test]
fn flows_month_by_month_on_the_example() {
    let (code, out) = run(&["flows", &example("cleave-end-flows.csv"), "--months"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("month by month"), "{out}");
    assert!(out.contains("driest week in an average year"), "{out}");
    let aug = out
        .lines()
        .find(|l| l.starts_with("Aug") && l.matches("m3/s").count() == 3)
        .unwrap();
    let jan = out
        .lines()
        .find(|l| l.starts_with("Jan") && l.matches("m3/s").count() == 3)
        .unwrap();
    assert_ne!(aug, jan);
}

#[test]
fn leat_command_in_summer_runs_deeper() {
    let depth = |words: &[&str]| -> String {
        let (code, out) = run(words);
        assert!(code == 0 || code == 3, "{out}");
        out.lines()
            .find(|l| l.starts_with("head race"))
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap()
            .to_string()
    };
    let spring = depth(&["leat", &example("brindle-weir.toml")]);
    let summer = depth(&["leat", &example("brindle-weir.toml"), "--summer"]);
    assert!(
        summer.parse::<f64>().unwrap() > spring.parse::<f64>().unwrap(),
        "{spring} {summer}"
    );
}

#[test]
fn the_head_gate_opens_less_as_the_river_rises() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let low = m.gate_setting(100.42).unwrap().opening.unwrap();
    let high = m.gate_setting(100.8).unwrap().opening.unwrap();
    assert!(high < low, "{low} {high}");
    assert!(m.gate_setting(100.1).unwrap().opening.is_err());
    let bare = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    assert!(bare.gate_setting(1.0).is_err());
}

#[test]
fn intake_command_tables_the_openings() {
    let (code, out) = run(&["--metric", "intake", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("the head gate passing 0.150 m3/s"), "{out}");
    assert_eq!(
        out.lines()
            .filter(|l| l.starts_with("100.") || l.starts_with("99."))
            .count(),
        7,
        "{out}"
    );
    let (code, out) = run(&[
        "intake",
        &example("cleave-end.toml"),
        "--levels",
        "101 m,100 m",
    ]);
    assert_eq!(code, 2, "{out}");
}

#[test]
fn flows_fills_its_gaps_and_tables_its_years() {
    let (code, out) = run(&[
        "flows",
        &example("cleave-end-flows.csv"),
        "--fill",
        "3",
        "--years",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("3 missing days filled by straight lines"),
        "{out}"
    );
    assert!(out.contains("missing days:       0"), "{out}");
    assert!(out.contains("2021-22"), "{out}");
    assert!(out.contains("2023-24"), "{out}");
}

#[test]
fn wetherhope_is_a_pitchback_with_its_tail_rated() {
    let m = Mill::read(Path::new(&example("wetherhope.toml"))).unwrap();
    assert_eq!(m.wheel.kind(), Kind::Pitchback);
    assert!(m.rating.is_some());
    assert!(m.pond.is_some());
    let (code, out) = run(&["generate", &example("wetherhope.toml"), "--rated", "3 kW"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("capacity factor"), "{out}");
}

#[test]
fn a_pitchback_suffers_less_in_flood_than_an_overshot_in_its_place() {
    let back = Mill::read(Path::new(&example("wetherhope.toml"))).unwrap();
    let text = std::fs::read_to_string(example("wetherhope.toml"))
        .unwrap()
        .replace("kind = \"pitchback\"", "kind = \"overshot\"")
        .replace(
            "flows = \"cleave-end-flows.csv\"",
            &format!(
                "flows = \"{}\"",
                toml_path(&example("cleave-end-flows.csv"))
            ),
        )
        .replace(
            "gaugings = \"cleave-end-gaugings-low.csv\"",
            &format!(
                "gaugings = \"{}\"",
                toml_path(&example("cleave-end-gaugings-low.csv"))
            ),
        );
    let over =
        Mill::from_site(&leatwright::site::Site::parse("over", &text, Path::new(".")).unwrap())
            .unwrap();
    let rpm = 6.5;
    let flood = back.rating.unwrap().level(2.0);
    let share =
        |m: &Mill| m.power_in_tail(rpm, flood).unwrap() / m.power_in_tail(rpm, -10.0).unwrap();
    assert!(
        share(&back) > share(&over),
        "{} {}",
        share(&back),
        share(&over)
    );
}

#[test]
fn wetherhope_stores_its_summer_water_and_checks_clean() {
    let m = Mill::read(Path::new(&example("wetherhope.toml"))).unwrap();
    let y = leatwright::year::work(&m, 10.0).unwrap();
    let ponded: usize = y.months.iter().map(|m| m.ponded).sum();
    assert!(ponded > 0);
    let f = leatwright::check::check(&m).unwrap();
    assert!(
        f.iter()
            .all(|x| x.severity == leatwright::check::Severity::Warning),
        "{f:?}"
    );
    let (code, out) = run(&["year", &example("wetherhope.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("ponded"), "{out}");
}

#[test]
fn pond_command_after_silting() {
    let (code, out) = run(&[
        "--metric",
        "pond",
        &example("cleave-end.toml"),
        "--silt",
        "15 mm",
        "--years",
        "30",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("after 30 years of 15.0 mm of silt a year"),
        "{out}"
    );
    assert!(out.contains("half is gone after"), "{out}");
    let (code, out) = run(&[
        "pond",
        &example("cleave-end.toml"),
        "--silt",
        "1 m",
        "--years",
        "5",
    ]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("filled in"), "{out}");
}

#[test]
fn info_reports_the_pond_gate_and_machines() {
    let (code, out) = run(&["--metric", "info", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("pond: "), "{out}");
    assert!(out.contains("hours of the wheel's flow"), "{out}");
    assert!(out.contains("head gate: 1.000 m wide"), "{out}");
    assert!(
        out.contains("with the river at its ordinary level"),
        "{out}"
    );
    assert!(out.contains("also driven: sack hoist"), "{out}");
    let (_, bare) = run(&["info", &example("marrowby.toml")]);
    assert!(
        !bare.contains("pond:") && !bare.contains("head gate:") && !bare.contains("also driven"),
        "{bare}"
    );
}

/// A path written into a TOML string: Windows backslashes would read as escapes there, and
/// forward slashes serve every system.
fn toml_path(path: &str) -> String {
    path.replace('\\', "/")
}
