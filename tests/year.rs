mod common;

use common::{close, example};
use leatwright::mill::Mill;
use leatwright::year;
use std::path::Path;

fn cleave_end() -> Mill {
    Mill::read(Path::new(&example("cleave-end.toml"))).unwrap()
}

#[test]
fn every_day_of_the_record_is_accounted_for() {
    let m = cleave_end();
    let y = year::work(&m, 10.0).unwrap();
    assert_eq!(y.days.len(), 3 * 365);
    let counted: usize = y
        .months
        .iter()
        .map(|m| m.full + m.short + m.stood + m.ponded)
        .sum();
    assert_eq!(counted, 3 * 365 - 3);
    let days: usize = y.months.iter().map(|m| m.days).sum();
    assert_eq!(days, 3 * 365);
}

#[test]
fn the_wheel_never_takes_more_than_the_licence_or_its_setting() {
    let m = cleave_end();
    let l = m.licence.unwrap();
    for d in year::work(&m, 10.0).unwrap().days {
        if let Some(river) = d.river {
            // over the day the wheel uses no more than the licence lets it take
            assert!(d.flow * d.hours <= l.take(river) * 24.0 + 1e-9);
            assert!(d.flow <= m.flow + 1e-12);
        }
    }
}

#[test]
fn winter_works_harder_than_summer() {
    let y = year::work(&cleave_end(), 10.0).unwrap();
    let (jan, aug) = (y.months[0], y.months[7]);
    assert!(jan.full > aug.full, "{jan:?} {aug:?}");
    assert!(aug.stood + aug.short + aug.ponded > jan.stood + jan.short + jan.ponded);
}

#[test]
fn floods_put_the_wheel_in_tail_water() {
    let y = year::work(&cleave_end(), 10.0).unwrap();
    let tail: usize = y.months.iter().map(|m| m.tail).sum();
    assert!(tail > 0);
    // floods come in winter
    assert!(
        y.months[0].tail + y.months[1].tail + y.months[11].tail
            >= y.months[6].tail + y.months[7].tail
    );
}

#[test]
fn energy_scales_with_hours() {
    // without a pond every day's work is so many hours at one power
    let mut m = cleave_end();
    m.pond = None;
    let short = year::work(&m, 6.0).unwrap();
    let long = year::work(&m, 12.0).unwrap();
    close(long.energy(), 2.0 * short.energy(), 1e-9);
    let per_year = long.yearly_energy();
    close(per_year, long.energy() / (3.0 * 365.0 - 3.0) * 365.25, 1e-9);
}

#[test]
fn a_mill_without_a_record_or_a_real_day_is_refused() {
    let m = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    assert!(year::work(&m, 10.0)
        .unwrap_err()
        .to_string()
        .contains("no flow record"));
    assert!(year::work(&cleave_end(), 0.0).is_err());
    assert!(year::work(&cleave_end(), 25.0).is_err());
}

use common::run;

#[test]
fn year_command_tables_the_months() {
    let csv = common::temp("year.csv");
    let c = csv.display().to_string();
    let (code, out) = run(&[
        "--metric",
        "year",
        &example("cleave-end.toml"),
        "--hours",
        "9",
        "--csv",
        &c,
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("9.0 hours a day through 1095 days of record"),
        "{out}"
    );
    for m in ["Jan", "Jun", "Dec"] {
        assert!(out.lines().any(|l| l.starts_with(m)), "{m}: {out}");
    }
    assert!(out.contains("in an average year"), "{out}");
    assert!(out.contains("into wholemeal"), "{out}");
    assert!(out.contains("each pair dressed about"), "{out}");
    let text = std::fs::read_to_string(&csv).unwrap();
    assert_eq!(text.lines().count(), 1096);
    assert!(text.starts_with("date,river_m3s"));
    assert!(
        text.lines().any(|l| l.contains(",,")),
        "missing days leave the river blank"
    );
}

#[test]
fn year_command_needs_a_record() {
    let (code, out) = run(&["year", &example("brindle-weir.toml")]);
    assert_eq!(code, 2);
    assert!(out.contains("no flow record"), "{out}");
}

#[test]
fn ponded_hours_by_the_three_limits() {
    // plenty of stream: the whole day
    close(year::ponded_hours(1000.0, 0.2, 0.15, 10.0), 10.0, 1e-12);
    // a quarter of the set flow over a day lasts six hours at full flow
    close(year::ponded_hours(1e9, 0.0375, 0.15, 10.0), 6.0, 1e-12);
    // a small pond makes up the shortfall for less
    close(
        year::ponded_hours(1000.0, 0.0375, 0.15, 10.0),
        1000.0 / (0.1125 * 3600.0),
        1e-12,
    );
    assert_eq!(year::ponded_hours(1000.0, 0.0, 0.15, 10.0), 0.0);
}

#[test]
fn a_pond_makes_more_of_a_dry_summer() {
    let with = cleave_end();
    let mut without = cleave_end();
    without.pond = None;
    let (a, b) = (
        year::work(&with, 10.0).unwrap(),
        year::work(&without, 10.0).unwrap(),
    );
    assert!(a.energy() >= b.energy());
    let summer = |y: &year::Year| y.months[6].energy + y.months[7].energy;
    assert!(summer(&a) > summer(&b), "{} {}", summer(&a), summer(&b));
    assert!(a.days.iter().any(|d| d.ponded));
    assert!(b.days.iter().all(|d| !d.ponded));
    for d in &a.days {
        assert!(d.hours <= 10.0 + 1e-12);
    }
}
