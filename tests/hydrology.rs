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
