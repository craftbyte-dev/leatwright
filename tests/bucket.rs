mod common;

use common::close;
use leatwright::bucket::Buckets;
use std::f64::consts::{FRAC_PI_2, PI};

fn wheel() -> Buckets {
    Buckets::new(2.0, 0.3, 40, 1.2).unwrap()
}

#[test]
fn buckets_tile_the_shroud_ring() {
    // whatever the board shape, the cells share the ring between rim and sole
    for (start, lean) in [(0.0, 0.0), (0.4, 0.8), (0.7, 0.5), (1.0, 0.9)] {
        let b = wheel().shaped(start, lean).unwrap();
        let ring = PI * (2.0_f64.powi(2) - 1.7_f64.powi(2)) / 40.0;
        close(b.area(), ring, 2e-3);
    }
}

#[test]
fn the_section_is_anticlockwise_and_inside_the_ring() {
    let b = wheel();
    let s = b.section();
    assert!(s.signed_area() > 0.0);
    for p in &s.points {
        let r = p.radius();
        assert!(r > 1.7 - 1e-9 && r < 2.0 + 1e-9, "{r}");
    }
}

#[test]
fn geometry_of_the_layout() {
    let b = wheel();
    close(b.pitch(), PI / 20.0, 1e-12);
    close(b.sole(), 1.7, 1e-12);
    close(b.trail(), 0.8 * PI / 20.0, 1e-12);
}

#[test]
fn a_bucket_at_the_top_holds_most_and_one_at_the_bottom_nothing() {
    let b = wheel();
    let top = b.capacity(0.15);
    assert!(top > 0.6 * b.area(), "{top} of {}", b.area());
    assert_eq!(b.capacity(PI + 0.05), 0.0);
}

#[test]
fn capacity_falls_as_the_bucket_goes_down() {
    let b = wheel();
    let mut last = f64::INFINITY;
    for i in 0..60 {
        let theta = FRAC_PI_2 * 0.5 + i as f64 * (PI * 0.75) / 60.0;
        let c = b.capacity(theta);
        assert!(c <= last + 1e-9, "at {theta}: {c} after {last}");
        last = c;
    }
}

#[test]
fn leaning_the_boards_holds_water_longer() {
    let straight = wheel().shaped(1.0, 0.0).unwrap();
    let leaning = wheel().shaped(0.4, 0.8).unwrap();
    let theta = 2.0;
    assert!(leaning.capacity(theta) > straight.capacity(theta));
}

#[test]
fn the_spill_level_reaches_the_rim_bottom_when_the_mouth_spans_it() {
    let b = wheel();
    close(b.spill_level(PI + 0.2), -2.0, 1e-12);
    close(b.spill_level(PI + 0.2 + 2.0 * PI), -2.0, 1e-12);
    assert!(b.spill_level(PI + 0.1) > -2.0);
    assert!(b.spill_level(1.0) > -2.0);
}

#[test]
fn fill_from_flow_and_speed() {
    let b = wheel();
    // 0.15 m3/s at 6 rpm: 40 buckets pass every 10 s, 4 a second, 0.0375 m3 each, over 1.2 m
    close(b.fill_area(0.15, 6.0).unwrap(), 0.15 / (1.2 * 4.0), 1e-12);
    close(b.fill_ratio(0.15, 6.0).unwrap(), 0.03125 / b.area(), 1e-12);
    assert!(b.fill_area(0.15, 0.0).is_err());
}

#[test]
fn layouts_that_cannot_be_built_are_refused() {
    assert!(Buckets::new(2.0, 1.5, 40, 1.0).is_err());
    assert!(Buckets::new(2.0, 0.3, 4, 1.0).is_err());
    assert!(Buckets::new(2.0, 0.3, 40, 0.0).is_err());
    assert!(wheel().shaped(0.4, 1.0).is_err());
    assert!(wheel().shaped(1.2, 0.5).is_err());
}
