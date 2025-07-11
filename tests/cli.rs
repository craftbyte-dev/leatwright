mod common;

use common::run;

#[test]
fn convert_prints_the_value_and_the_kind() {
    let (code, out) = run(&["convert", "14 ft 6 in", "m"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "4.4196 m    (a length)\n");
}

#[test]
fn convert_between_flow_units() {
    let (code, out) = run(&["convert", "1 m3/s", "l/s"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("1000 l/s"), "{out}");
}

#[test]
fn convert_refuses_mixed_kinds() {
    let (code, out) = run(&["convert", "3 kW", "rpm"]);
    assert_eq!(code, 2);
    assert!(out.contains("is a power"), "{out}");
}

#[test]
fn help_and_version_exit_zero() {
    let (code, out) = run(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("Watermill design"), "{out}");
    let (code, out) = run(&["--version"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("leatwright "), "{out}");
}

#[test]
fn an_unknown_command_is_an_error() {
    let (code, out) = run(&["grind-faster"]);
    assert_eq!(code, 2);
    assert!(out.contains("the command line"), "{out}");
}

#[test]
fn show_prints_in_metric_by_default() {
    let (code, out) = run(&["show", "14 ft 6 in"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "a length: 4.420 m, marked 4420 mm\n");
}

#[test]
fn show_prints_in_imperial_when_asked() {
    let (code, out) = run(&["--imperial", "show", "4.4196 m"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "a length: 14.50 ft, marked 14 ft 6 in\n");
    let (code, out) = run(&["show", "--imperial", "150 l/s"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, "a flow: 5.30 cusec\n");
}

#[test]
fn show_refuses_a_unit_it_does_not_know() {
    let (code, out) = run(&["show", "3 furlongs"]);
    assert_eq!(code, 2);
    assert!(out.contains("furlongs"), "{out}");
}

#[test]
fn channel_finds_the_depth_for_a_flow() {
    let (code, out) = run(&[
        "channel",
        "--width",
        "1.5 m",
        "--lining",
        "dressed-stone",
        "--slope",
        "1 in 2000",
        "--flow",
        "0.3222 m3/s",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("normal depth:    0.400 m"), "{out}");
    assert!(out.contains("regime:          subcritical"), "{out}");
    assert!(out.contains("1 in 2000"), "{out}");
}

#[test]
fn channel_finds_the_flow_at_a_depth_in_imperial() {
    let (code, out) = run(&[
        "--imperial",
        "channel",
        "--bottom",
        "4 ft",
        "--banks",
        "1.5",
        "--slope",
        "0.05%",
        "--depth",
        "18 in",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("cusec"), "{out}");
    assert!(out.contains("normal depth:    1.50 ft"), "{out}");
}

#[test]
fn channel_needs_one_shape_and_one_of_flow_or_depth() {
    let (code, out) = run(&["channel", "--slope", "1:1000", "--flow", "1 m3/s"]);
    assert_eq!(code, 2);
    assert!(out.contains("give the channel's shape"), "{out}");
    let (code, out) = run(&[
        "channel", "--width", "1 m", "--bore", "1 m", "--slope", "1:1000", "--flow", "1 m3/s",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("only one shape"), "{out}");
    let (code, out) = run(&["channel", "--width", "1 m", "--slope", "1:1000"]);
    assert_eq!(code, 2);
    assert!(out.contains("either --flow or --depth"), "{out}");
}

#[test]
fn channel_refuses_a_depth_over_a_culvert_crown() {
    let (code, out) = run(&[
        "channel", "--bore", "600 mm", "--lining", "concrete", "--slope", "1:500", "--depth",
        "0.7 m",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("crown"), "{out}");
}

#[test]
fn weir_flow_over_a_v_notch() {
    let (code, out) = run(&["weir", "--vnotch", "90", "--head", "150 mm"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("90 degree V notch"), "{out}");
    assert!(out.contains("flow:            0.012 m3/s"), "{out}");
    assert!(!out.contains("note"), "{out}");
}

#[test]
fn weir_head_for_a_flow_over_a_plate() {
    let (code, out) = run(&[
        "weir", "--plate", "1 m", "--crest", "0.5 m", "--flow", "168 l/s",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("head over crest: 0.200 m"), "{out}");
}

#[test]
fn weir_drowned_by_the_tail() {
    let (code, out) = run(&[
        "weir", "--broad", "3 m", "--head", "0.3 m", "--tail", "0.25 m",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("drowning cuts it by"), "{out}");
    let (code, out) = run(&[
        "weir", "--broad", "3 m", "--head", "0.3 m", "--tail", "0.3 m",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("nothing flows"), "{out}");
}

#[test]
fn weir_notes_a_head_outside_the_calibration() {
    let (code, out) = run(&["weir", "--vnotch", "90", "--head", "30 mm"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("note: a head of 0.030 m"), "{out}");
}

#[test]
fn weir_needs_one_weir_and_a_crest_for_a_plate() {
    let (code, out) = run(&["weir", "--head", "0.1 m"]);
    assert_eq!(code, 2);
    assert!(out.contains("give the weir"), "{out}");
    let (code, out) = run(&["weir", "--plate", "1 m", "--head", "0.1 m"]);
    assert_eq!(code, 2);
    assert!(out.contains("--crest"), "{out}");
    let (code, out) = run(&[
        "weir", "--vnotch", "90", "--broad", "1 m", "--head", "0.1 m",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("only one weir"), "{out}");
    let (code, out) = run(&["weir", "--vnotch", "90"]);
    assert_eq!(code, 2);
    assert!(out.contains("either --head or --flow"), "{out}");
}

#[test]
fn sluice_flow_for_an_opening() {
    let (code, out) = run(&[
        "sluice",
        "--width",
        "1 m",
        "--upstream",
        "1 m",
        "--opening",
        "200 mm",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("jet:                    free"), "{out}");
    assert!(out.contains("raised 200 mm"), "{out}");
    assert!(out.contains("flow:                   0.510 m3/s"), "{out}");
}

#[test]
fn sluice_opening_for_a_flow_drowned_with_lifting_effort() {
    let (code, out) = run(&[
        "--imperial",
        "sluice",
        "--width",
        "3 ft",
        "--upstream",
        "4 ft",
        "--tail",
        "3 ft",
        "--flow",
        "8 cusec",
        "--weight",
        "2 cwt",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("drowned by the tail"), "{out}");
    assert!(out.contains("8.00 cusec"), "{out}");
    assert!(out.contains("force to start it lifting"), "{out}");
    assert!(out.contains(" ft "), "{out}");
}

#[test]
fn sluice_setting_chart() {
    let (code, out) = run(&[
        "sluice",
        "--width",
        "0.9 m",
        "--upstream",
        "1.2 m",
        "--chart",
        "6",
    ]);
    assert_eq!(code, 0, "{out}");
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), 7, "{out}");
    assert!(lines[0].starts_with("opening"), "{out}");
    assert!(lines[6].starts_with("1080 mm"), "{out}");
}

#[test]
fn sluice_refuses_a_bad_chart_or_no_question() {
    let (code, out) = run(&[
        "sluice",
        "--width",
        "1 m",
        "--upstream",
        "1 m",
        "--chart",
        "1",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("2 to 50"), "{out}");
    let (code, out) = run(&["sluice", "--width", "1 m", "--upstream", "1 m"]);
    assert_eq!(code, 2);
    assert!(out.contains("--opening or --flow"), "{out}");
}

fn write_record(name: &str) -> String {
    let mut text = String::from("date,flow l/s\n");
    let start = leatwright::date::Date::new(2023, 6, 1).unwrap();
    for i in 0..500 {
        let q = 200.0 + 150.0 * ((i as f64) / 58.0).sin() + if i % 40 < 2 { 600.0 } else { 0.0 };
        if i == 17 {
            text.push_str(&format!("{},NA\n", start.add_days(i)));
        } else {
            text.push_str(&format!("{},{q:.1}\n", start.add_days(i)));
        }
    }
    let path = common::temp(name);
    std::fs::write(&path, text).unwrap();
    path.display().to_string()
}

#[test]
fn flows_summarises_a_record() {
    let path = write_record("flows-summary.csv");
    let (code, out) = run(&["flows", &path]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("2023-06-01 to 2024-10-12, 500 days"), "{out}");
    assert!(
        out.contains("missing days:       1 (99.8% gauged)"),
        "{out}"
    );
    assert!(out.contains("Q95"), "{out}");
    assert!(out.contains("Dec"), "{out}");
    assert!(!out.contains("licence"), "{out}");
}

#[test]
fn flows_works_a_licence_through_the_record() {
    let path = write_record("flows-licence.csv");
    let (code, out) = run(&[
        "flows",
        &path,
        "--hands-off",
        "100 l/s",
        "--max-rate",
        "150 l/s",
        "--annual",
        "2000 Ml",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("licence: leave 0.100 m3/s, take 50% above it"),
        "{out}"
    );
    assert!(out.contains("days at the full rate"), "{out}");
    assert!(out.contains("2022-23"), "{out}");
    assert!(out.contains("2024-25"), "{out}");
}

#[test]
fn flows_suggests_terms_and_refuses_half_a_licence() {
    let path = write_record("flows-suggest.csv");
    let (code, out) = run(&["--imperial", "flows", &path, "--suggest"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("take 50% above it"), "{out}");
    assert!(out.contains("ft3"), "{out}");
    let (code, out) = run(&["flows", &path, "--hands-off", "0.1 m3/s"]);
    assert_eq!(code, 2);
    assert!(out.contains("both --hands-off and --max-rate"), "{out}");
}

const OVERSHOT: [&str; 8] = [
    "--diameter",
    "13 ft",
    "--width",
    "4 ft",
    "--head",
    "15 ft",
    "--flow",
    "0.15 m3/s",
];

#[test]
fn wheel_finds_the_best_speed() {
    let mut words = vec!["wheel"];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("overshot 3.962 m across with 40 buckets"),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.starts_with("pentrough over the top:") && l.ends_with(" 0.510 m")),
        "{out}"
    );
    assert!(out.contains("shaft power:"), "{out}");
    assert!(out.contains("degrees past the top"), "{out}");
    assert!(!out.contains("filled  power"), "{out}");
}

#[test]
fn wheel_at_a_given_speed_with_a_curve_in_imperial() {
    let mut words = vec!["--imperial", "wheel", "--rpm", "6 rpm", "--curve"];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("speed:                         6.00 rpm"),
        "{out}"
    );
    assert!(out.contains("hp"), "{out}");
    assert!(out.contains("lbf ft"), "{out}");
    assert_eq!(
        out.lines()
            .filter(|l| l.contains("cusec") && l.contains('%'))
            .count(),
        8,
        "{out}"
    );
}

#[test]
fn wheel_refuses_one_too_tall_for_its_fall() {
    let (code, out) = run(&[
        "wheel",
        "--diameter",
        "16 ft",
        "--width",
        "4 ft",
        "--head",
        "15 ft",
        "--flow",
        "0.1 m3/s",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("cannot be overshot"), "{out}");
}

#[test]
fn buckets_prints_a_spill_table() {
    let mut words = vec!["buckets", "--rpm", "6 rpm"];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("begins to spill:"), "{out}");
    assert!(out.contains("holds  of its fill  could hold"), "{out}");
    // the first rows hold the whole fill, the last nothing
    let rows: Vec<&str> = out
        .lines()
        .skip_while(|l| !l.starts_with("degrees"))
        .skip(1)
        .collect();
    assert!(rows[0].contains("100%"), "{out}");
    assert!(rows.last().unwrap().contains(" 0%"), "{out}");
}

#[test]
fn buckets_with_straight_boards_spill_sooner() {
    let spill = |extra: &[&str]| -> f64 {
        let mut words = vec!["buckets", "--rpm", "6 rpm"];
        words.extend(OVERSHOT);
        words.extend(extra);
        let (code, out) = run(&words);
        assert_eq!(code, 0, "{out}");
        let line = out
            .lines()
            .find(|l| l.starts_with("begins to spill"))
            .unwrap()
            .to_string();
        line.split_whitespace().nth(3).unwrap().parse().unwrap()
    };
    assert!(spill(&["--start", "1", "--lean", "0"]) < spill(&[]));
}

#[test]
fn buckets_refuses_rows_too_close() {
    let mut words = vec!["buckets", "--every", "0.5"];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 2);
    assert!(out.contains("1 to 90 degrees"), "{out}");
}

#[test]
fn wheel_of_every_kind() {
    for (kind, head, needle) in [
        ("high-breast", "13 ft", "water in at 60 degrees"),
        ("low-breast", "6 ft", "water in at 110 degrees"),
        ("poncelet", "4 ft", "poncelet"),
        ("undershot", "3 ft", "undershot"),
    ] {
        let (code, out) = run(&[
            "wheel",
            "--kind",
            kind,
            "--diameter",
            "16 ft",
            "--width",
            "6 ft",
            "--buckets",
            "48",
            "--head",
            head,
            "--flow",
            "0.5 m3/s",
            "--shroud",
            "0.4 m",
        ]);
        assert_eq!(code, 0, "{kind}: {out}");
        assert!(out.contains(needle), "{kind}: {out}");
        assert!(!out.contains("pentrough over the top"), "{kind}: {out}");
    }
}

#[test]
fn wheel_refuses_a_screw_and_an_unknown_kind() {
    let (code, out) = run(&[
        "wheel",
        "--kind",
        "screw",
        "--diameter",
        "2 m",
        "--width",
        "1 m",
        "--head",
        "3 m",
        "--flow",
        "1 m3/s",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("screw command"), "{out}");
    let (code, out) = run(&[
        "wheel",
        "--kind",
        "turgo",
        "--diameter",
        "2 m",
        "--width",
        "1 m",
        "--head",
        "3 m",
        "--flow",
        "1 m3/s",
    ]);
    assert_eq!(code, 2);
    assert!(out.contains("no wheel called"), "{out}");
}

#[test]
fn flows_draws_its_duration_curve() {
    let path = write_record("flows-svg.csv");
    let svg = common::temp("duration.svg");
    let s = svg.display().to_string();
    let (code, out) = run(&["flows", &path, "--suggest", "--svg", &s]);
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(&svg).unwrap();
    assert!(text.contains("Flow duration"), "{text}");
    assert_eq!(text.matches("<polyline").count(), 3);
}

#[test]
fn buckets_says_where_the_water_leaves() {
    let mut words = vec!["buckets", "--rpm", "6 rpm"];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("water leaves on average:"), "{out}");
    assert!(out.contains("below the axle"), "{out}");
}

#[test]
fn sweep_tables_the_speeds_around_the_best() {
    let mut words = vec!["sweep", "--steps", "7"];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("best at"), "{out}");
    assert_eq!(out.lines().filter(|l| l.ends_with('%')).count(), 7, "{out}");
}

#[test]
fn sweep_over_given_speeds_with_a_drawing() {
    let svg = common::temp("sweep.svg");
    let s = svg.display().to_string();
    let mut words = vec!["sweep", "--speeds", "3,9", "--steps", "4", "--svg", &s];
    words.extend(OVERSHOT);
    let (code, out) = run(&words);
    assert_eq!(code, 0, "{out}");
    assert!(out.lines().any(|l| l.starts_with("3.00 rpm")), "{out}");
    assert!(out.lines().any(|l| l.starts_with("9.00 rpm")), "{out}");
    assert_eq!(
        std::fs::read_to_string(&svg)
            .unwrap()
            .matches("<polyline")
            .count(),
        2
    );
}

#[test]
fn sweep_refuses_bad_speeds() {
    for speeds in ["9,3", "0,5", "fast,slow", "5"] {
        let mut words = vec!["sweep", "--speeds", speeds];
        words.extend(OVERSHOT);
        let (code, out) = run(&words);
        assert_eq!(code, 2, "{speeds}: {out}");
    }
    let mut words = vec!["sweep", "--steps", "1"];
    words.extend(OVERSHOT);
    assert_eq!(run(&words).0, 2);
}

#[test]
fn convert_into_every_unit_of_a_kind() {
    let (code, out) = run(&["convert", "1 chain", "all"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("ft") && l.ends_with("66")),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.starts_with("yd") && l.ends_with("22")),
        "{out}"
    );
    assert_eq!(
        out.lines().count(),
        leatwright::units::units_of(leatwright::units::Dimension::Length).len() + 1
    );
    let (code, out) = run(&["convert", "3 furlongs", "all"]);
    assert_eq!(code, 2, "{out}");
}
