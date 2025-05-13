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
