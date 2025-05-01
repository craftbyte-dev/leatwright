mod common;

use common::close;
use leatwright::geometry::{Point, Polygon};
use std::f64::consts::{FRAC_PI_2, PI};

fn square() -> Polygon {
    Polygon::new(vec![
        Point::new(0.0, 0.0),
        Point::new(2.0, 0.0),
        Point::new(2.0, 2.0),
        Point::new(0.0, 2.0),
    ])
    .unwrap()
}

#[test]
fn area_and_centroid_of_a_square() {
    let s = square();
    close(s.signed_area(), 4.0, 1e-12);
    let c = s.centroid();
    close(c.x, 1.0, 1e-12);
    close(c.y, 1.0, 1e-12);
}

#[test]
fn clockwise_corners_give_negative_signed_area() {
    let mut s = square();
    s.points.reverse();
    close(s.signed_area(), -4.0, 1e-12);
    close(s.area(), 4.0, 1e-12);
    close(s.centroid().x, 1.0, 1e-12);
}

#[test]
fn polar_points_run_clockwise_from_the_top() {
    let p = Point::polar(2.0, FRAC_PI_2);
    close(p.x, 2.0, 1e-12);
    assert!(p.y.abs() < 1e-12);
    let bottom = Point::polar(1.0, PI);
    close(bottom.y, -1.0, 1e-12);
    close(Point::new(3.0, 4.0).radius(), 5.0, 1e-12);
}

#[test]
fn turning_moves_a_point_clockwise() {
    let top = Point::new(0.0, 1.0);
    let right = top.turned(FRAC_PI_2);
    close(right.x, 1.0, 1e-12);
    assert!(right.y.abs() < 1e-12);
    let a = 0.7;
    let p = Point::polar(1.3, 0.4).turned(a);
    let q = Point::polar(1.3, 0.4 + a);
    close(p.x, q.x, 1e-12);
    close(p.y, q.y, 1e-12);
}

#[test]
fn turning_keeps_area() {
    let t = square().turned(1.234);
    close(t.area(), 4.0, 1e-12);
}

#[test]
fn clipping_below_a_level() {
    let s = square();
    close(s.area_below(0.5), 1.0, 1e-12);
    close(s.area_below(-1.0), 0.0, 1e-12);
    close(s.area_below(5.0), 4.0, 1e-12);
    let half = Polygon::new(s.below(1.0)).unwrap();
    close(half.centroid().y, 0.5, 1e-12);
}

#[test]
fn clipping_a_concave_polygon_is_exact_in_area() {
    // a U: two posts on a base, 3 wide and 2 high with a 1 by 1 notch
    let u = Polygon::new(vec![
        Point::new(0.0, 0.0),
        Point::new(3.0, 0.0),
        Point::new(3.0, 2.0),
        Point::new(2.0, 2.0),
        Point::new(2.0, 1.0),
        Point::new(1.0, 1.0),
        Point::new(1.0, 2.0),
        Point::new(0.0, 2.0),
    ])
    .unwrap();
    close(u.area(), 5.0, 1e-12);
    close(u.area_below(1.5), 3.0 + 1.0, 1e-12);
}

#[test]
fn level_for_area_inverts_area_below() {
    let tri = Polygon::new(vec![
        Point::new(0.0, 0.0),
        Point::new(2.0, 2.0),
        Point::new(-2.0, 2.0),
    ])
    .unwrap();
    // a V holds h^2 below level h; the level is found to a millionth of the height
    let level = tri.level_for_area(1.0).unwrap();
    assert!((level - 1.0).abs() <= 2e-6, "{level}");
    assert!((tri.level_for_area(tri.area()).unwrap() - 2.0).abs() <= 2e-6);
    assert!(tri.level_for_area(10.0).is_err());
}

#[test]
fn polygons_need_three_real_corners() {
    assert!(Polygon::new(vec![Point::new(0.0, 0.0), Point::new(1.0, 1.0)]).is_err());
    assert!(Polygon::new(vec![
        Point::new(0.0, 0.0),
        Point::new(1.0, 1.0),
        Point::new(f64::NAN, 0.0)
    ])
    .is_err());
}

#[test]
fn a_flat_polygon_has_its_corner_mean_as_centroid() {
    let flat = Polygon::new(vec![
        Point::new(0.0, 0.0),
        Point::new(1.0, 0.0),
        Point::new(2.0, 0.0),
    ])
    .unwrap();
    close(flat.centroid().x, 1.0, 1e-12);
}
