mod common;

use common::{example, run};
use leatwright::mill::Mill;
use leatwright::report;
use leatwright::units::System;
use std::path::Path;

#[test]
fn markdown_tables_have_a_rule_under_the_header() {
    let t = report::markdown_table(&["a", "b"], &[vec!["1".into(), "2".into()]]);
    assert_eq!(t, "| a | b |\n| --- | --- |\n| 1 | 2 |\n");
}

#[test]
fn the_cleave_end_report_has_every_section() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let r = report::report(&m, System::Imperial).unwrap();
    assert!(r.starts_with("# Cleave End Mill\n\nOvershot "), "{r}");
    for heading in [
        "## The water",
        "## The leat",
        "## The wheel",
        "## The stones",
        "## A year's work",
        "## Findings",
    ] {
        assert!(r.contains(heading), "{heading}");
    }
    assert!(r.contains("cusec"));
    assert!(r.contains("| Q95 |"));
    assert!(r.contains("Levels are given above"));
}

#[test]
fn a_bare_mill_reports_only_what_it_has() {
    let m = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    let r = report::report(&m, System::Metric).unwrap();
    assert!(r.starts_with("# Marrowby Mill\n\nPoncelet "), "{r}");
    assert!(!r.contains("## The water"));
    assert!(!r.contains("## The leat"));
    assert!(r.contains("## The stones"));
}

#[test]
fn report_command_writes_a_file_or_prints() {
    let path = common::temp("report.md");
    let p = path.display().to_string();
    let (code, out) = run(&["report", &example("brindle-weir.toml"), "--output", &p]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("written to"), "{out}");
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .starts_with("# Brindle Weir Mill"));
    let (code, out) = run(&["--imperial", "report", &example("marrowby.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("hp"), "{out}");
}

#[test]
fn drawings_are_made_and_shown() {
    let dir = common::temp("report-drawings");
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let md = report::drawings(&m, &dir, "cleave-end").unwrap();
    for name in ["wheel", "duration", "leat"] {
        let file = dir.join(format!("cleave-end-{name}.svg"));
        assert!(
            std::fs::read_to_string(&file).unwrap().starts_with("<svg"),
            "{name}"
        );
        assert!(
            md.contains(&format!("report-drawings/cleave-end-{name}.svg")),
            "{md}"
        );
    }
    assert_eq!(md.matches("![").count(), 3);
}

#[test]
fn a_poncelet_mill_has_no_bucket_drawing() {
    let dir = common::temp("report-drawings-marrowby");
    let m = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    let md = report::drawings(&m, &dir, "marrowby").unwrap();
    assert_eq!(md.matches("![").count(), 0);
}

#[test]
fn report_command_with_drawings() {
    let dir = common::temp("report-cmd-drawings");
    let d = dir.display().to_string();
    let (code, out) = run(&["report", &example("brindle-weir.toml"), "--drawings", &d]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("## Drawings"), "{out}");
    assert!(out.contains("brindle-weir-leat.svg"), "{out}");
}

#[test]
fn costs_and_generation_in_the_report() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let c = report::costs(&m, Some(3000.0), System::Metric).unwrap();
    assert!(c.contains("## A first estimate"), "{c}");
    assert!(c.contains("## Generating"), "{c}");
    assert!(c.contains("paying back the estimate in"), "{c}");
    assert!(c.contains("In all about"), "{c}");
    assert!(c.contains("| item | pounds |"), "{c}");
    let bare = Mill::read(Path::new(&example("marrowby.toml"))).unwrap();
    let c = report::costs(&bare, Some(3000.0), System::Metric).unwrap();
    assert!(
        !c.contains("## Generating"),
        "a mill with no record cannot reckon its generation"
    );
}

#[test]
fn report_command_with_a_generator() {
    let (code, out) = run(&["report", &example("wetherhope.toml"), "--generator", "3 kW"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("## A first estimate"), "{out}");
    assert!(out.contains("capacity factor of"), "{out}");
}
