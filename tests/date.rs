use leatwright::date::{self, Date};

#[test]
fn dates_read_both_ways_round() {
    assert_eq!(
        Date::parse("2024-10-31").unwrap(),
        Date {
            year: 2024,
            month: 10,
            day: 31
        }
    );
    assert_eq!(
        Date::parse("31/10/2024").unwrap(),
        Date {
            year: 2024,
            month: 10,
            day: 31
        }
    );
    assert_eq!(
        Date::parse(" 2024-02-29 ").unwrap().to_string(),
        "2024-02-29"
    );
}

#[test]
fn impossible_dates_are_refused() {
    for text in [
        "2023-02-29",
        "2024-13-01",
        "2024-04-31",
        "24-01-01",
        "2024-1",
        "Jan 3",
        "2024-00-10",
    ] {
        assert!(Date::parse(text).is_err(), "{text}");
    }
}

#[test]
fn day_numbers_from_the_epoch() {
    assert_eq!(Date::new(1970, 1, 1).unwrap().day_number(), 0);
    assert_eq!(Date::new(2000, 3, 1).unwrap().day_number(), 11_017);
    assert_eq!(Date::new(1969, 12, 31).unwrap().day_number(), -1);
}

#[test]
fn day_numbers_round_trip_over_four_centuries() {
    let mut n = Date::new(1800, 1, 1).unwrap().day_number();
    let end = Date::new(2200, 1, 1).unwrap().day_number();
    let mut last = Date::from_day_number(n - 1);
    while n < end {
        let d = Date::from_day_number(n);
        assert_eq!(d.day_number(), n);
        assert!(d > last);
        assert!(Date::new(d.year, d.month, d.day).is_ok());
        last = d;
        n += 1;
    }
}

#[test]
fn adding_days_crosses_months_and_leap_days() {
    let d = Date::new(2024, 2, 28).unwrap();
    assert_eq!(d.add_days(1).to_string(), "2024-02-29");
    assert_eq!(d.add_days(2).to_string(), "2024-03-01");
    assert_eq!(d.add_days(-59).to_string(), "2023-12-31");
}

#[test]
fn day_of_year_and_water_year() {
    assert_eq!(Date::new(2023, 12, 31).unwrap().day_of_year(), 365);
    assert_eq!(Date::new(2024, 12, 31).unwrap().day_of_year(), 366);
    assert_eq!(Date::new(2024, 9, 30).unwrap().water_year(), 2024);
    assert_eq!(Date::new(2024, 10, 1).unwrap().water_year(), 2025);
}

#[test]
fn leap_years_and_month_lengths() {
    assert!(date::is_leap(2000));
    assert!(!date::is_leap(1900));
    assert!(date::is_leap(2024));
    assert_eq!(date::days_in_month(2023, 2), 28);
    assert_eq!(date::days_in_month(2024, 2), 29);
    assert_eq!(date::days_in_month(2024, 13), 0);
    assert_eq!(date::MONTHS[9], "Oct");
}
