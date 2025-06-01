use leatwright::table::{self, Table};
use leatwright::units;

#[test]
fn columns_line_up_with_the_first_to_the_left() {
    let mut t = Table::new(&["name", "flow", "depth"]);
    t.row(vec!["upper leat".into(), "0.25".into(), "0.412".into()]);
    t.row(vec!["launder".into(), "0.250".into(), "0.3".into()]);
    let want = "name         flow  depth\n\
                upper leat   0.25  0.412\n\
                launder     0.250    0.3\n";
    assert_eq!(t.render(), want);
    assert_eq!(t.len(), 2);
    assert!(!t.is_empty());
}

#[test]
fn an_empty_last_cell_leaves_no_trailing_blanks() {
    let mut t = Table::new(&["a", "b"]);
    t.row(vec!["long name".into(), "".into()]);
    for line in t.render().lines() {
        assert_eq!(line, line.trim_end());
    }
}

#[test]
#[should_panic(expected = "a row must match the header")]
fn a_short_row_is_a_mistake() {
    let mut t = Table::new(&["a", "b"]);
    t.row(vec!["x".into()]);
}

#[test]
fn pairs_line_up_after_the_longest_name() {
    let text = table::pairs(&[("flow", "1".into()), ("normal depth", "2".into())]);
    assert_eq!(text, "flow:         1\nnormal depth: 2\n");
}

#[test]
fn slopes_in_every_way_they_are_written() {
    let want = 1.0 / 1500.0;
    for text in ["1 in 1500", "1:1500", " 1 : 1500 "] {
        assert!((units::slope(text).unwrap() - want).abs() < 1e-15, "{text}");
    }
    assert!((units::slope("0.5%").unwrap() - 0.005).abs() < 1e-15);
    assert!((units::slope("0.0007").unwrap() - 0.0007).abs() < 1e-15);
}

#[test]
fn slopes_refuse_level_vertical_and_nonsense() {
    for text in ["0", "1 in 0", "1", "-1 in 100", "steep", "1 in x", "x%"] {
        assert!(units::slope(text).is_err(), "{text}");
    }
}

#[test]
fn text_columns_sit_to_the_left() {
    let mut t = Table::new(&["kind", "power", "note"]).text_columns(&[2]);
    t.row(vec!["overshot".into(), "4.2 kW".into(), "".into()]);
    t.row(vec![
        "undershot".into(),
        "1.9 kW".into(),
        "outside its range".into(),
    ]);
    let text = t.render();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "kind        power  note");
    assert_eq!(lines[1], "overshot   4.2 kW");
    assert_eq!(lines[2], "undershot  1.9 kW  outside its range");
}
