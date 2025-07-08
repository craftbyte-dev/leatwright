mod common;

use common::run;
use leatwright::topics::{self, TOPICS};

#[test]
fn every_topic_has_a_full_note() {
    for (t, n) in TOPICS {
        assert!(n.len() > 150, "{t}");
        assert!(n.ends_with('.'), "{t}");
        assert_eq!(topics::note(t), Some(n));
        assert!(!n.contains("--"), "{t}");
    }
}

#[test]
fn topics_read_loosely() {
    assert!(topics::note("Rise and Fall").is_some());
    assert!(topics::note("tail_water").is_some());
    assert!(topics::note("turbine").is_none());
}

#[test]
fn the_nearest_topic_for_a_slip() {
    assert_eq!(topics::nearest("overshoot"), "overshot");
    assert_eq!(topics::nearest("poncelette"), "poncelet");
    assert_eq!(topics::nearest("dresing"), "dressing");
}

#[test]
fn wrapping_keeps_lines_short_and_words_whole() {
    let text = topics::wrap(TOPICS[0].1, 60);
    for line in text.lines() {
        assert!(line.len() <= 60, "{line}");
    }
    assert_eq!(
        text.split_whitespace().count(),
        TOPICS[0].1.split_whitespace().count()
    );
    assert_eq!(topics::wrap("", 10), "");
}

#[test]
fn explain_lists_and_explains() {
    let (code, out) = run(&["explain"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("topics: overshot, pitchback"), "{out}");
    let (code, out) = run(&["explain", "hunting"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("A pair of gears hunts"), "{out}");
    let (code, out) = run(&["explain", "hunt teeth"]);
    assert_eq!(code, 2);
    assert!(out.contains("did you mean hunting?"), "{out}");
}

#[test]
fn the_newer_parts_are_explained() {
    for t in ["crump", "intake", "wear", "costs", "inertia"] {
        assert!(topics::note(t).is_some(), "{t}");
        let (code, out) = run(&["explain", t]);
        assert_eq!(code, 0, "{t}");
        assert!(out.len() > 150, "{t}");
    }
}
