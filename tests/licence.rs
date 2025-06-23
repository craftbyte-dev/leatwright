mod common;

use common::close;
use leatwright::date::Date;
use leatwright::hydrology::Series;
use leatwright::licence::Licence;

#[test]
fn take_leaves_the_hands_off_flow_and_shares_the_rest() {
    let l = Licence::new(0.1, 0.5, 0.3, None).unwrap();
    assert_eq!(l.take(0.05), 0.0);
    assert_eq!(l.take(0.1), 0.0);
    close(l.take(0.3), 0.1, 1e-12);
    close(l.take(5.0), 0.3, 1e-12);
    close(l.residual(0.3), 0.2, 1e-12);
}

#[test]
fn the_residual_never_falls_below_the_hands_off_flow() {
    let l = Licence::new(0.2, 1.0, 10.0, None).unwrap();
    for i in 0..100 {
        let q = i as f64 * 0.05;
        assert!(l.residual(q) >= q.min(0.2) - 1e-12, "{q}");
    }
}

#[test]
fn licences_refuse_odd_terms() {
    assert!(Licence::new(-0.1, 0.5, 0.3, None).is_err());
    assert!(Licence::new(0.1, 1.5, 0.3, None).is_err());
    assert!(Licence::new(0.1, 0.0, 0.3, None).is_err());
    assert!(Licence::new(0.1, 0.5, 0.0, None).is_err());
    assert!(Licence::new(0.1, 0.5, 0.3, Some(0.0)).is_err());
}

#[test]
fn applying_counts_full_and_shut_days() {
    let flows = vec![Some(0.05), Some(0.2), Some(1.0), None, Some(2.0)];
    let s = Series::new(Date::new(2024, 9, 28).unwrap(), flows).unwrap();
    let l = Licence::new(0.1, 0.5, 0.3, None).unwrap();
    let a = l.apply(&s);
    assert_eq!(a.taken.len(), 5);
    assert_eq!(a.taken[0], Some(0.0));
    close(a.taken[1].unwrap(), 0.05, 1e-12);
    assert_eq!(a.taken[3], None);
    assert_eq!(a.shut_days, 1);
    assert_eq!(a.full_days, 2);
    // the record crosses into water year 2025 on the first of October
    assert_eq!(a.yearly.len(), 2);
    assert_eq!(a.yearly[0].0, 2024);
    close(a.yearly[0].1, (0.05 + 0.3) * 86_400.0, 1e-9);
    close(a.yearly[1].1, 0.3 * 86_400.0, 1e-9);
}

#[test]
fn an_annual_cap_shuts_the_leat_until_october() {
    let flows = vec![Some(1.0); 10];
    let s = Series::new(Date::new(2024, 9, 25).unwrap(), flows).unwrap();
    let cap = 0.3 * 86_400.0 * 2.5;
    let l = Licence::new(0.1, 0.5, 0.3, Some(cap)).unwrap();
    let a = l.apply(&s);
    // two full days, half a day's worth, then shut until the first of October
    close(a.taken[2].unwrap(), 0.15, 1e-12);
    assert_eq!(a.taken[3], Some(0.0));
    close(a.taken[6].unwrap(), 0.3, 1e-12);
    // the new year spends its own cap by the fourth of October
    assert_eq!(a.taken[9], Some(0.0));
    assert_eq!(a.capped_days, 4);
    close(a.yearly[0].1, cap, 1e-9);
}

#[test]
fn a_suggested_licence_starts_at_q95() {
    let flows: Vec<Option<f64>> = (1..=999).map(|i| Some(i as f64 / 1000.0)).collect();
    let s = Series::new(Date::new(2020, 1, 1).unwrap(), flows).unwrap();
    let sum = s.summary().unwrap();
    let l = Licence::suggested(&sum).unwrap();
    close(l.hands_off, 0.05, 1e-9);
    assert_eq!(l.share, 0.5);
    close(l.max_rate, 0.5, 1e-9);
}

#[test]
fn a_seasonal_licence_leaves_more_in_spring() {
    let mut months = [0.1; 12];
    for m in &mut months[3..6] {
        *m = 0.4;
    }
    let l = Licence::new(0.1, 0.5, 0.3, None)
        .unwrap()
        .seasonal(months)
        .unwrap();
    close(l.hands_off_in(1), 0.1, 1e-12);
    close(l.hands_off_in(5), 0.4, 1e-12);
    close(l.take_in(1, 0.5), 0.2, 1e-12);
    close(l.take_in(5, 0.5), 0.05, 1e-12);
    assert_eq!(l.take_in(5, 0.3), 0.0);
    let mut bad = months;
    bad[2] = -1.0;
    assert!(Licence::new(0.1, 0.5, 0.3, None)
        .unwrap()
        .seasonal(bad)
        .unwrap_err()
        .to_string()
        .contains("Mar"));
}

#[test]
fn a_seasonal_licence_shuts_the_leat_in_spring_through_a_record() {
    let flows = vec![Some(0.3); 365];
    let s = Series::new(Date::new(2023, 1, 1).unwrap(), flows).unwrap();
    let mut months = [0.1; 12];
    months[4] = 0.5;
    let plain = Licence::new(0.1, 0.5, 0.3, None).unwrap();
    let seasonal = plain.seasonal(months).unwrap();
    assert_eq!(plain.apply(&s).shut_days, 0);
    assert_eq!(seasonal.apply(&s).shut_days, 31);
}
