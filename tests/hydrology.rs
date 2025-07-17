mod common;

use common::close;
use leatwright::date::Date;
use leatwright::hydrology::Series;

#[test]
fn a_record_in_litres_per_second_reads_in_cubic_metres() {
    let text = "date,flow l/s\n2024-01-01,250\n2024-01-02,240.5\n2024-01-03,NA\n";
    let s = Series::parse("test", text).unwrap();
    assert_eq!(s.start, Date::new(2024, 1, 1).unwrap());
    assert_eq!(s.flows.len(), 3);
    close(s.flows[1].unwrap(), 0.2405, 1e-12);
    assert_eq!(s.flows[2], None);
    assert_eq!(s.missing(), 1);
    close(s.completeness(), 2.0 / 3.0, 1e-12);
    assert_eq!(s.end().to_string(), "2024-01-03");
}

#[test]
fn days_left_out_count_as_gaps() {
    let text = "# gauged at the mill tail\ndate,flow m3/s\n2024-02-27,1\n\n2024-03-01,2\n";
    let s = Series::parse("test", text).unwrap();
    assert_eq!(s.flows, vec![Some(1.0), None, None, Some(2.0)]);
    assert_eq!(s.date(1).to_string(), "2024-02-28");
    assert_eq!(s.date(2).to_string(), "2024-02-29");
    assert_eq!(s.known(), vec![1.0, 2.0]);
}

#[test]
fn a_cusec_record() {
    let s = Series::parse("t", "Date,Flow cusec\n2020-06-01,10\n").unwrap();
    close(s.flows[0].unwrap(), 0.283_168_465_92, 1e-12);
}

#[test]
fn the_heading_must_carry_the_unit() {
    let err = Series::parse("t", "date,flow\n2024-01-01,1\n").unwrap_err();
    assert!(err.to_string().contains("flow m3/s"), "{err}");
    let err = Series::parse("t", "day,flow m3/s\n2024-01-01,1\n").unwrap_err();
    assert!(err.to_string().contains("date,flow"), "{err}");
    let err = Series::parse("t", "date,flow furlongs\n2024-01-01,1\n").unwrap_err();
    assert!(err.to_string().contains("furlongs"), "{err}");
}

#[test]
fn days_must_run_forward() {
    let err = Series::parse("t", "date,flow m3/s\n2024-01-02,1\n2024-01-01,1\n").unwrap_err();
    assert!(err.to_string().contains("line 3"), "{err}");
    assert!(err.to_string().contains("does not follow"), "{err}");
}

#[test]
fn bad_cells_name_their_line() {
    let err = Series::parse("t", "date,flow m3/s\n2024-01-01,lots\n").unwrap_err();
    assert!(err.to_string().contains("t line 2"), "{err}");
    let err = Series::parse("t", "date,flow m3/s\n2024-01-41,1\n").unwrap_err();
    assert!(err.to_string().contains("t line 2"), "{err}");
}

#[test]
fn negative_and_empty_records_are_refused() {
    assert!(Series::parse("t", "date,flow m3/s\n2024-01-01,-1\n").is_err());
    assert!(Series::parse("t", "date,flow m3/s\n").is_err());
    assert!(Series::parse("t", "").is_err());
    assert!(Series::new(Date::new(2024, 1, 1).unwrap(), vec![]).is_err());
}

#[test]
fn a_record_spanning_more_than_a_century_is_refused() {
    let err = Series::parse("t", "date,flow m3/s\n1800-01-01,1\n2000-01-01,1\n").unwrap_err();
    assert!(err.to_string().contains("century"), "{err}");
}

#[test]
fn reading_a_missing_file_names_it() {
    let err = Series::read(std::path::Path::new("no/such/flows.csv")).unwrap_err();
    assert!(err.to_string().starts_with("no/such/flows.csv"), "{err}");
}

use leatwright::hydrology;

fn ramp(n: usize) -> Series {
    let flows = (1..=n).map(|i| Some(i as f64)).collect();
    Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap()
}

#[test]
fn exceedance_by_weibull_positions() {
    // 1..=99 sorted down: the ith highest is exceeded i% of the time
    let q: Vec<f64> = (1..=99).map(f64::from).collect();
    close(hydrology::exceeded(&q, 1.0).unwrap(), 99.0, 1e-12);
    close(hydrology::exceeded(&q, 50.0).unwrap(), 50.0, 1e-12);
    close(hydrology::exceeded(&q, 95.0).unwrap(), 5.0, 1e-12);
    close(hydrology::exceeded(&q, 95.5).unwrap(), 4.5, 1e-12);
    // beyond the plotted range the extremes are held
    close(hydrology::exceeded(&q, 100.0).unwrap(), 1.0, 1e-12);
    close(hydrology::exceeded(&q, 0.0).unwrap(), 99.0, 1e-12);
}

#[test]
fn exceedance_refuses_nothing_and_nonsense() {
    assert!(hydrology::exceeded(&[], 50.0).is_err());
    assert!(hydrology::exceeded(&[1.0], 101.0).is_err());
}

#[test]
fn a_duration_curve_falls() {
    let s = ramp(400).summary().unwrap();
    assert_eq!(s.duration.len(), hydrology::DURATION_POINTS.len());
    for w in s.duration.windows(2) {
        assert!(w[1].1 <= w[0].1);
    }
    close(s.mean, 200.5, 1e-12);
    close(s.min, 1.0, 1e-12);
    close(s.max, 400.0, 1e-12);
    assert_eq!(s.days, 400);
    assert_eq!(s.missing, 0);
}

#[test]
fn monthly_means_by_calendar_month() {
    let s = ramp(59);
    let m = s.monthly_means();
    close(m[0].unwrap(), 16.0, 1e-12);
    close(m[1].unwrap(), 45.5, 1e-12);
    assert!(m[2].is_none());
}

#[test]
fn a_steady_stream_is_all_base_flow() {
    let flows = vec![Some(0.4); 200];
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    close(s.base_flow_index().unwrap(), 1.0, 1e-12);
}

#[test]
fn storms_lower_the_base_flow_index() {
    let flows: Vec<Option<f64>> = (0..365)
        .map(|i| Some(if i % 30 < 3 { 4.0 } else { 0.5 }))
        .collect();
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    let bfi = s.base_flow_index().unwrap();
    assert!(bfi > 0.5 && bfi < 0.9, "{bfi}");
}

#[test]
fn a_short_record_has_no_base_flow_index() {
    assert!(ramp(10).base_flow_index().is_none());
}

#[test]
fn a_record_of_gaps_has_no_summary() {
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), vec![None, None]).unwrap();
    assert!(s.summary().is_err());
}

#[test]
fn a_missing_day_does_not_spoil_the_base_flow_index() {
    let mut flows: Vec<Option<f64>> = (0..365)
        .map(|i| Some(if i % 30 < 3 { 4.0 } else { 0.5 }))
        .collect();
    let whole = Series::new(Date::new(2023, 1, 1).unwrap(), flows.clone())
        .unwrap()
        .base_flow_index()
        .unwrap();
    flows[100] = None;
    let gapped = Series::new(Date::new(2023, 1, 1).unwrap(), flows)
        .unwrap()
        .base_flow_index()
        .unwrap();
    close(gapped, whole, 0.02);
}

#[test]
fn monthly_exceedance_keeps_the_months_apart() {
    // January flows 10, February 1
    let flows: Vec<Option<f64>> = (0..59)
        .map(|i| Some(if i < 31 { 10.0 } else { 1.0 }))
        .collect();
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    let q = s.monthly_exceeded(50.0).unwrap();
    close(q[0].unwrap(), 10.0, 1e-12);
    close(q[1].unwrap(), 1.0, 1e-12);
    assert!(q[2].is_none());
}

#[test]
fn the_driest_week_of_each_year() {
    let mut flows: Vec<Option<f64>> = vec![Some(1.0); 730];
    for f in &mut flows[200..207] {
        *f = Some(0.2);
    }
    flows[500] = None;
    for f in &mut flows[600..610] {
        *f = Some(0.5);
    }
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    let m = s.seven_day_minima();
    assert_eq!(m.len(), 2);
    assert_eq!(m[0].0, 2023);
    close(m[0].1, 0.2, 1e-12);
    close(m[1].1, 0.5, 1e-12);
}

#[test]
fn a_week_broken_by_a_gap_is_not_counted() {
    let flows = vec![
        Some(1.0),
        Some(1.0),
        None,
        Some(1.0),
        Some(1.0),
        Some(1.0),
        Some(1.0),
        Some(1.0),
    ];
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    assert!(s.seven_day_minima().is_empty());
}

#[test]
fn short_gaps_fill_by_straight_lines() {
    let flows = vec![Some(1.0), None, None, Some(4.0), None, Some(2.0), None];
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    let (f, n) = s.filled(2);
    assert_eq!(n, 3);
    close(f.flows[1].unwrap(), 2.0, 1e-12);
    close(f.flows[2].unwrap(), 3.0, 1e-12);
    close(f.flows[4].unwrap(), 3.0, 1e-12);
    // a gap at the end has nothing beyond it to draw to
    assert!(f.flows[6].is_none());
    let (g, m) = s.filled(1);
    assert_eq!(m, 1);
    assert!(g.flows[1].is_none());
}

#[test]
fn water_years_run_october_to_september() {
    let flows: Vec<Option<f64>> = (0..400)
        .map(|i| {
            if i == 10 {
                None
            } else {
                Some(1.0 + (i / 200) as f64)
            }
        })
        .collect();
    let s = Series::new(Date::new(2022, 9, 1).unwrap(), flows).unwrap();
    let y = s.water_years();
    assert_eq!(y.len(), 3);
    assert_eq!(y[0].0, 2022);
    assert_eq!(y[1].0, 2023);
    close(y[0].2, 29.0 / 30.0, 1e-12);
    close(y[0].1.unwrap(), 1.0, 1e-12);
}

#[test]
fn a_flow_too_large_to_be_a_number_is_refused_as_written() {
    let err = Series::parse("t", "date,flow m3/s\n2024-01-01,1e400\n").unwrap_err();
    assert!(err.to_string().contains("\"1e400\""), "{err}");
}
