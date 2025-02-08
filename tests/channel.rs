mod common;

use common::close;
use leatwright::channel::{self, Section};

#[test]
fn rectangle_geometry() {
    let s = Section::rectangle(1.2).unwrap();
    close(s.area(0.5), 0.6, 1e-12);
    close(s.wetted_perimeter(0.5), 2.2, 1e-12);
    close(s.top_width(0.5), 1.2, 1e-12);
    close(s.hydraulic_radius(0.5), 0.6 / 2.2, 1e-12);
    close(s.hydraulic_depth(0.5), 0.5, 1e-12);
    assert!(s.max_depth().is_infinite());
}

#[test]
fn trapezoid_geometry() {
    let s = Section::trapezoid(1.0, 1.5).unwrap();
    close(s.area(0.6), (1.0 + 0.9) * 0.6, 1e-12);
    close(s.wetted_perimeter(0.6), 1.0 + 1.2 * 3.25_f64.sqrt(), 1e-12);
    close(s.top_width(0.6), 2.8, 1e-12);
}

#[test]
fn a_trapezoid_with_upright_sides_is_a_rectangle() {
    let t = Section::trapezoid(1.4, 0.0).unwrap();
    let r = Section::rectangle(1.4).unwrap();
    for y in [0.1, 0.4, 1.3] {
        close(t.area(y), r.area(y), 1e-12);
        close(t.wetted_perimeter(y), r.wetted_perimeter(y), 1e-12);
    }
}

#[test]
fn a_culvert_half_and_wholly_full() {
    let s = Section::circle(0.9).unwrap();
    let full = std::f64::consts::PI * 0.45 * 0.45;
    close(s.area(0.45), full / 2.0, 1e-12);
    close(s.area(0.9), full, 1e-12);
    close(s.wetted_perimeter(0.45), std::f64::consts::PI * 0.45, 1e-12);
    close(s.top_width(0.45), 0.9, 1e-12);
    assert!(s.top_width(0.9).abs() < 1e-9);
    close(s.max_depth(), 0.9, 1e-12);
    // a depth over the crown is held at the crown
    close(s.area(1.5), full, 1e-12);
}

#[test]
fn sections_refuse_nonsense() {
    assert!(Section::rectangle(0.0).is_err());
    assert!(Section::rectangle(f64::NAN).is_err());
    assert!(Section::trapezoid(0.0, 0.0).is_err());
    assert!(Section::trapezoid(-1.0, 1.0).is_err());
    assert!(Section::circle(-0.3).is_err());
    assert!(Section::trapezoid(0.0, 1.0).is_ok());
}

#[test]
fn an_empty_channel_has_no_radius() {
    let s = Section::rectangle(1.0).unwrap();
    assert_eq!(s.hydraulic_radius(0.0), 0.0);
    let v = Section::trapezoid(0.0, 1.0).unwrap();
    assert_eq!(v.hydraulic_depth(0.0), 0.0);
}

#[test]
fn linings_by_name_and_by_number() {
    close(channel::lining("Earth").unwrap().manning_n, 0.022, 1e-12);
    close(channel::lining("weedy").unwrap().manning_n, 0.035, 1e-12);
    close(channel::lining("n=0.03").unwrap().manning_n, 0.03, 1e-12);
    let err = channel::lining("marble").unwrap_err();
    assert!(err.to_string().contains("earth"), "{err}");
    assert!(channel::lining("n=2").is_err());
    assert!(channel::lining("n=abc").is_err());
}

#[test]
fn linings_run_from_smooth_to_rough() {
    for w in channel::LININGS.windows(2) {
        assert!(
            w[0].manning_n <= w[1].manning_n,
            "{} then {}",
            w[0].name,
            w[1].name
        );
    }
}

#[test]
fn manning_against_a_hand_figure() {
    // 1.5 m wide stone leat, 0.4 m deep, falling 1 in 2000 with n = 0.017:
    // A = 0.6, P = 2.3, R = 0.26087, Q = 0.6 * 0.4083 * 0.02236 / 0.017 = 0.3222
    let s = Section::rectangle(1.5).unwrap();
    let q = channel::manning_flow(&s, 0.4, 0.017, 1.0 / 2000.0);
    close(
        q,
        0.6 * (0.6_f64 / 2.3).powf(2.0 / 3.0) * (0.0005_f64).sqrt() / 0.017,
        1e-12,
    );
    close(q, 0.3222, 1e-3);
}

#[test]
fn manning_gives_nothing_without_depth_or_fall() {
    let s = Section::rectangle(1.0).unwrap();
    assert_eq!(channel::manning_flow(&s, 0.0, 0.02, 0.001), 0.0);
    assert_eq!(channel::manning_flow(&s, 0.5, 0.02, 0.0), 0.0);
}

#[test]
fn manning_slope_inverts_the_flow() {
    let s = Section::trapezoid(1.2, 1.0).unwrap();
    let q = channel::manning_flow(&s, 0.5, 0.025, 0.0008);
    close(
        channel::manning_slope(&s, 0.5, 0.025, q).unwrap(),
        0.0008,
        1e-12,
    );
    assert!(channel::manning_slope(&s, 0.0, 0.025, q).is_err());
}

#[test]
fn describe_names_the_shape() {
    assert!(Section::rectangle(1.0)
        .unwrap()
        .describe()
        .starts_with("rectangle"));
    assert!(Section::trapezoid(1.0, 2.0)
        .unwrap()
        .describe()
        .contains("2 to 1"));
    assert!(Section::circle(0.6)
        .unwrap()
        .describe()
        .starts_with("culvert"));
}
