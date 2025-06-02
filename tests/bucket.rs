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
    // clipped at the rim's lowest point: allow a rounding sliver, which fused multiply adds
    // on some processors leave
    assert!(b.capacity(PI + 0.05) < 1e-12);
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

#[test]
fn a_lightly_filled_bucket_holds_its_water_further_round() {
    let b = wheel();
    let light = b.retention(0.2 * b.area(), 0.1, 0.0).unwrap();
    let heavy = b.retention(0.6 * b.area(), 0.1, 0.0).unwrap();
    let (l, h) = (light.spill_start.unwrap(), heavy.spill_start.unwrap());
    assert!(l > h, "light spills at {l}, heavy at {h}");
    assert!(l > FRAC_PI_2, "{l}");
    assert!(light.empty <= PI + b.pitch() + b.trail());
    assert_eq!(light.overflow, 0.0);
}

#[test]
fn held_water_only_ever_falls() {
    let b = wheel();
    let r = b.retention(0.4 * b.area(), 0.05, 0.0).unwrap();
    assert_eq!(r.held.len(), leatwright::bucket::RETENTION_STEPS + 1);
    for w in r.held.windows(2) {
        assert!(w[1].area <= w[0].area + 1e-15);
    }
    close(r.share_at(0.05, 0.4 * b.area()), 1.0, 1e-12);
    assert!(r.held.last().unwrap().area < 1e-12);
}

#[test]
fn an_overfull_bucket_spills_at_entry() {
    let b = wheel();
    let r = b.retention(1.5 * b.area(), 0.1, 0.0).unwrap();
    assert!(r.overflow > 0.4 * b.area());
    assert!(r.spill_start.is_none());
}

#[test]
fn the_work_of_held_water_is_bounded_by_its_fall() {
    // water held to the bottom does at most its area times the fall of its centroid
    let b = wheel();
    let fill = 0.3 * b.area();
    let r = b.retention(fill, 0.1, 0.0).unwrap();
    assert!(r.work > 0.0);
    let top = r.held[0].centroid.y;
    assert!(
        r.work <= fill * (top + 2.0) + 1e-9,
        "{} against {}",
        r.work,
        fill * (top + 2.0)
    );
    // held whole past the axle's level, its centroid has fallen at least that far
    assert!(r.spill_start.unwrap() > FRAC_PI_2);
    assert!(
        r.work > 0.95 * fill * top,
        "{} against {}",
        r.work,
        fill * top
    );
}

#[test]
fn the_centroid_of_held_water_lies_on_the_descending_side() {
    let b = wheel();
    let r = b.retention(0.3 * b.area(), 0.1, 0.0).unwrap();
    for h in &r.held[20..200] {
        if h.area > 0.0 {
            assert!(h.centroid.x > 0.0, "{h:?}");
        }
    }
}

#[test]
fn retention_refuses_an_empty_bucket_or_a_low_entry() {
    let b = wheel();
    assert!(b.retention(0.0, 0.1, 0.0).is_err());
    assert!(b.retention(0.01, 2.5, 0.0).is_err());
}

#[test]
fn a_still_wheel_does_not_tip_its_water() {
    let b = wheel();
    assert_eq!(b.tilt(1.0, 0.0), 0.0);
    close(b.capacity_spinning(1.3, 0.0), b.capacity(1.3), 1e-15);
}

#[test]
fn turning_tips_the_water_outward_and_spills_it_sooner() {
    let b = wheel();
    let omega = std::f64::consts::TAU * 10.0 / 60.0;
    // on the descending side the water leans out, which is the bucket turned on
    assert!(b.tilt(FRAC_PI_2, omega) > 0.0);
    let fill = 0.3 * b.area();
    let still = b.retention(fill, 0.1, 0.0).unwrap();
    let fast = b.retention(fill, 0.1, omega).unwrap();
    assert!(fast.spill_start.unwrap() < still.spill_start.unwrap());
    assert!(fast.work < still.work);
}

#[test]
fn turning_tips_the_held_water_toward_the_rim() {
    // the water's centroid at the side of a fast wheel lies further out than on a still one
    let b = wheel();
    let fill = 0.3 * b.area();
    let omega = std::f64::consts::TAU * 12.0 / 60.0;
    let still = b.retention(fill, 0.1, 0.0).unwrap();
    let fast = b.retention(fill, 0.1, omega).unwrap();
    let at =
        |r: &leatwright::bucket::Retention| r.held.iter().find(|h| h.angle > 1.2).unwrap().centroid;
    assert!(at(&fast).radius() > at(&still).radius());
}

#[test]
fn water_leaves_lower_from_a_lightly_filled_bucket() {
    let b = wheel();
    let light = b.retention(0.15 * b.area(), 0.1, 0.0).unwrap();
    let heavy = b.retention(0.6 * b.area(), 0.1, 0.0).unwrap();
    let (l, h) = (light.exit_height(b.radius), heavy.exit_height(b.radius));
    assert!(l < h, "light leaves at {l}, heavy at {h}");
    // always somewhere between the axle's level and the bottom of the rim
    for e in [l, h] {
        assert!(e < 0.5 && e >= -b.radius - 1e-9, "{e}");
    }
}

#[test]
fn an_overfull_bucket_counts_its_overflow_as_leaving_from_the_top() {
    let b = wheel();
    let r = b.retention(0.4 * b.area(), 0.1, 0.0).unwrap();
    assert!(r.exit_height(b.radius) < 0.0);
}
