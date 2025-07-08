mod common;

use common::close;
use leatwright::numeric;
use leatwright::Error;

#[test]
fn root_finds_a_square_root() {
    let r = numeric::root("sqrt", |x| x * x - 2.0, 0.0, 2.0).unwrap();
    close(r, std::f64::consts::SQRT_2, 1e-12);
}

#[test]
fn root_finds_a_root_of_a_steep_curve() {
    let r = numeric::root("cube", |x: f64| x.powi(3) - 1000.0, 0.0, 100.0).unwrap();
    close(r, 10.0, 1e-12);
}

#[test]
fn root_returns_an_end_that_is_a_root() {
    assert_eq!(numeric::root("end", |x| x - 1.0, 1.0, 3.0).unwrap(), 1.0);
    assert_eq!(numeric::root("end", |x| x - 3.0, 1.0, 3.0).unwrap(), 3.0);
}

#[test]
fn root_refuses_an_interval_without_a_change_of_sign() {
    let err = numeric::root("depth", |x| x * x + 1.0, -1.0, 1.0).unwrap_err();
    assert!(
        matches!(err, Error::Range(ref m) if m.starts_with("depth")),
        "{err}"
    );
}

#[test]
fn root_refuses_ends_without_a_number() {
    assert!(numeric::root("nan", |_| f64::NAN, 0.0, 1.0).is_err());
}

#[test]
fn root_above_widens_until_it_brackets() {
    let r = numeric::root_above("far", |x| x - 1234.5, 0.0, 1.0).unwrap();
    close(r, 1234.5, 1e-12);
}

#[test]
fn root_above_gives_up_on_a_curve_that_never_crosses() {
    assert!(numeric::root_above("never", |x| x + 1.0, 0.0, 1.0).is_err());
}

#[test]
fn interpolate_between_and_beyond_rows() {
    let xs = [0.0, 1.0, 3.0];
    let ys = [10.0, 20.0, 0.0];
    close(numeric::interpolate(&xs, &ys, 0.5), 15.0, 1e-12);
    close(numeric::interpolate(&xs, &ys, 2.0), 10.0, 1e-12);
    close(numeric::interpolate(&xs, &ys, -5.0), 10.0, 1e-12);
    close(numeric::interpolate(&xs, &ys, 9.0), 0.0, 1e-12);
    close(numeric::interpolate(&xs, &ys, 1.0), 20.0, 1e-12);
}

#[test]
fn check_rising_names_the_table() {
    assert!(numeric::check_rising("the rating", &[1.0, 2.0, 3.0]).is_ok());
    let err = numeric::check_rising("the rating", &[1.0, 2.0, 2.0]).unwrap_err();
    assert!(err.to_string().starts_with("the rating must rise"), "{err}");
    assert!(numeric::check_rising("empty", &[]).is_err());
}

#[test]
fn simpson_is_exact_for_a_cubic() {
    let v = numeric::simpson(|x| x * x * x - 2.0 * x + 1.0, 0.0, 2.0, 2);
    close(v, 4.0 - 4.0 + 2.0, 1e-12);
}

#[test]
fn simpson_rounds_odd_panels_up() {
    let pi = std::f64::consts::PI;
    let seven = numeric::simpson(f64::sin, 0.0, pi, 7);
    assert_eq!(seven, numeric::simpson(f64::sin, 0.0, pi, 8));
    close(seven, 2.0, 1e-3);
    close(numeric::simpson(f64::sin, 0.0, pi, 64), 2.0, 1e-7);
}

#[test]
fn trapezium_of_a_triangle() {
    close(
        numeric::trapezium(&[0.0, 1.0, 2.0], &[0.0, 1.0, 0.0]),
        1.0,
        1e-12,
    );
}

#[test]
fn linspace_ends_and_counts() {
    assert_eq!(
        numeric::linspace(0.0, 1.0, 5),
        vec![0.0, 0.25, 0.5, 0.75, 1.0]
    );
    assert_eq!(numeric::linspace(2.0, 3.0, 1), vec![2.0]);
    assert!(numeric::linspace(2.0, 3.0, 0).is_empty());
}

#[test]
fn gcd_of_tooth_counts() {
    assert_eq!(numeric::gcd(96, 33), 3);
    assert_eq!(numeric::gcd(97, 33), 1);
    assert_eq!(numeric::gcd(120, 0), 120);
}

#[test]
fn root_above_widens_upwards_from_a_negative_start() {
    let r = numeric::root_above("below datum", |x| x + 0.5, -4.0, -3.0).unwrap();
    close(r, -0.5, 1e-12);
}
