mod common;

use leatwright::svg::{self, Chart, Drawing};

#[test]
fn text_is_escaped() {
    assert_eq!(
        svg::escape("a < b & \"c\" > d"),
        "a &lt; b &amp; &quot;c&quot; &gt; d"
    );
}

#[test]
fn a_drawing_is_a_complete_document() {
    let mut d = Drawing::new(100.0, 50.0);
    d.line(0.0, 0.0, 10.0, 10.0, "#000000", 1.0);
    d.circle(5.0, 5.0, 2.5, "none", "#000000");
    d.text(1.0, 2.0, "Q < 1", 10.0, "start");
    d.polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], "#ccc", "none");
    let s = d.finish();
    assert!(s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\""));
    assert!(s.trim_end().ends_with("</svg>"));
    assert!(s.contains("Q &lt; 1"));
    assert!(s.contains(r#"<circle cx="5" cy="5" r="2.5""#));
    assert!(s.contains("fill=\"#ffffff\""));
}

#[test]
fn short_lines_and_shapes_draw_nothing() {
    let mut d = Drawing::new(10.0, 10.0);
    let before = d.finish();
    d.polyline(&[(1.0, 1.0)], "#000", 1.0);
    d.polygon(&[(1.0, 1.0), (2.0, 2.0)], "#000", "none");
    assert_eq!(d.finish(), before);
}

#[test]
fn tick_steps_are_one_two_or_five() {
    assert_eq!(svg::tick_step(10.0, 5), 2.0);
    assert_eq!(svg::tick_step(1.0, 4), 0.2);
    assert_eq!(svg::tick_step(700.0, 6), 100.0);
    assert_eq!(svg::tick_step(0.03, 6), 0.005);
    assert_eq!(svg::tick_step(0.0, 6), 1.0);
    assert_eq!(svg::tick_step(f64::NAN, 6), 1.0);
}

#[test]
fn a_chart_has_its_title_labels_and_a_line_per_series() {
    let mut c = Chart::new("Power against flow", "flow m3/s", "kW");
    c.add("overshot", vec![(0.05, 1.5), (0.1, 3.0), (0.2, 5.5)]);
    c.add("screw", vec![(0.05, 1.0), (0.2, 6.0)]);
    let s = c.render();
    assert!(s.contains("Power against flow"));
    assert!(s.contains("flow m3/s"));
    assert_eq!(s.matches("<polyline").count(), 2);
    assert!(s.contains("screw"));
    assert!(s.contains(svg::COLOURS[1]));
}

#[test]
fn an_empty_or_flat_chart_still_draws() {
    let c = Chart::new("nothing", "x", "y");
    assert!(c.render().contains("nothing"));
    let mut flat = Chart::new("flat", "x", "y");
    flat.add("level", vec![(1.0, 2.0), (1.0, 2.0)]);
    flat.y_from_zero = false;
    assert!(flat.render().contains("<polyline"));
}

#[test]
fn saving_names_a_bad_path() {
    let err = svg::save(std::path::Path::new("/no/such/dir/x.svg"), "<svg/>").unwrap_err();
    assert!(err.to_string().contains("/no/such/dir/x.svg"));
    let path = common::temp("saved.svg");
    svg::save(&path, "<svg/>").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "<svg/>");
}

#[test]
fn a_bar_chart_has_a_bar_per_value_and_names_the_rest() {
    let items = vec![
        ("overshot".to_string(), Some(4.2)),
        ("undershot".to_string(), None),
        ("screw".to_string(), Some(5.4)),
    ];
    let s = svg::bars("Power", "kW", &items);
    // the white ground plus two bars
    assert_eq!(s.matches("<rect").count(), 3);
    assert!(s.contains(">none<"));
    assert!(s.contains(">undershot<"));
    assert!(s.contains("Power"));
}

#[test]
fn an_empty_bar_chart_still_draws() {
    let s = svg::bars("Nothing", "kW", &[]);
    assert!(s.starts_with("<svg"));
}

#[test]
fn compare_draws_its_bars() {
    let path = common::temp("compare.svg");
    let p = path.display().to_string();
    let (code, out) = common::run(&[
        "compare", "--head", "15 ft", "--flow", "150 l/s", "--svg", &p,
    ]);
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("Shaft power by kind of wheel"));
    assert!(text.matches("<rect").count() >= 4);
}
