mod common;

use common::close;
use leatwright::bucket::Buckets;
use leatwright::day::{self, Day, Spell};
use leatwright::machine::Machine;
use leatwright::overshot::Overshot;
use leatwright::pond::Pond;
use leatwright::weir::Weir;

fn mill_day(inflow: f64) -> Day {
    // a 1500 m2 pond a metre and a half deep over a 4.6 m fall to the tail
    let pond = Pond::prismatic(
        103.1,
        1.5,
        1500.0,
        1.0,
        Weir::broad_crested(2.0, 0.9).unwrap(),
    )
    .unwrap();
    let b = Buckets::new(1.98, 0.3, 40, 1.22).unwrap();
    let wheel = Machine::Overshot(Overshot::new(b, 4.6, 0.1).unwrap());
    Day {
        pond,
        wheel,
        tail: 100.0,
        inflow,
        draw: 0.15,
        rpm: 6.0,
        spells: day::parse_hours("07:00-12:00,13:00-17:00").unwrap(),
    }
}

#[test]
fn hours_read_as_spells() {
    let s = day::parse_hours("06:00-12:00, 13:00-17:30").unwrap();
    assert_eq!(
        s,
        vec![
            Spell {
                start: 360,
                end: 720
            },
            Spell {
                start: 780,
                end: 1050
            }
        ]
    );
    assert!(day::parse_hours("12:00-06:00").is_err());
    assert!(day::parse_hours("06:00-12:00,11:00-13:00").is_err());
    assert!(day::parse_hours("25:00-26:00").is_err());
    assert!(day::parse_hours("six till noon").is_err());
    assert!(day::parse_hours("06-12").is_err());
    assert_eq!(day::parse_hours("00:00-24:00").unwrap()[0].end, 1440);
}

#[test]
fn a_full_stream_works_the_whole_day() {
    let d = mill_day(0.2);
    let o = d.run(d.pond.crest()).unwrap();
    close(o.worked, 9.0, 1e-9);
    assert_eq!(o.lost, 0.0);
    assert!(o.spilled > 0.0);
    assert!(o.energy > 9.0 * 2.5, "{}", o.energy);
}

#[test]
fn a_small_stream_runs_the_pond_down_and_stops_the_wheel() {
    let d = mill_day(0.02);
    let o = d.run(d.pond.crest()).unwrap();
    assert!(o.lost > 1.0, "{o:?}");
    assert!(o.worked < 9.0);
    assert!(o.lowest < d.pond.crest() - 0.5);
    // filled again overnight but not over the bywash
    assert!(o.end_level > o.lowest);
}

#[test]
fn power_falls_as_the_pond_is_drawn_down() {
    let d = mill_day(0.0);
    let full = d.power_at(d.pond.crest());
    let lower = d.power_at(d.pond.crest() - 0.3);
    assert!(full > lower && lower > 0.0);
    // below the top of the wheel an overshot cannot be fed
    assert_eq!(d.power_at(d.tail + 3.5), 0.0);
    assert_eq!(d.power_at(d.tail - 1.0), 0.0);
}

#[test]
fn samples_every_ten_minutes() {
    let d = mill_day(0.1);
    let o = d.run(d.pond.crest() - 0.2).unwrap();
    assert_eq!(o.samples.len(), 144);
    assert_eq!(o.samples[1].minute, 10);
    assert_eq!(o.samples[0].power, 0.0);
    assert!(o.samples[45].power > 0.0);
}

#[test]
fn a_day_refuses_a_wheel_drawing_nothing() {
    let mut d = mill_day(0.1);
    d.draw = 0.0;
    assert!(d.run(104.0).is_err());
}

#[test]
fn mean_power_over_the_hours_run() {
    let d = mill_day(0.2);
    let o = d.run(d.pond.crest()).unwrap();
    close(o.mean_power(), o.energy * 1000.0 / o.worked, 1e-12);
    let idle = Day {
        spells: vec![],
        ..mill_day(0.2)
    };
    assert_eq!(idle.run(104.0).unwrap().mean_power(), 0.0);
}

#[test]
fn the_day_command_counts_the_sacks() {
    let ex = common::example("cleave-end.toml");
    let (code, out) = common::run(&["--metric", "day", &ex, "--inflow", "200 l/s"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("the stones over the day"), "{out}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("spout pair") && l.contains("of wholemeal")),
        "{out}"
    );
    assert!(out.lines().any(|l| l.starts_with("all pairs")), "{out}");
    let (_, wet) = common::run(&["day", &ex, "--inflow", "200 l/s", "--sack", "16 kg"]);
    let sacks = |text: &str| -> f64 {
        let line = text.lines().find(|l| l.starts_with("spout pair")).unwrap();
        line.split_whitespace().last().unwrap().parse().unwrap()
    };
    assert!(sacks(&wet) > 5.0 * sacks(&out));
}

#[test]
fn the_day_as_csv() {
    let d = mill_day(0.1);
    let o = d.run(d.pond.crest()).unwrap();
    let csv = o.csv();
    assert!(csv.starts_with("minute,time,level_m,power_kw,spill_m3s\n"));
    assert_eq!(csv.lines().count(), 145);
    assert!(
        csv.lines().nth(43).unwrap().starts_with("420,07:00,"),
        "{}",
        csv.lines().nth(43).unwrap()
    );
    let path = common::temp("day.csv");
    let p = path.display().to_string();
    let ex = common::example("cleave-end.toml");
    let (code, out) = common::run(&["day", &ex, "--inflow", "200 l/s", "--csv", &p]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 145);
}
