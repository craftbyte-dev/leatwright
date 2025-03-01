mod common;

use common::{close, run};
use leatwright::screen::{self, Bar, Screen};

#[test]
fn kirschmer_against_a_hand_figure() {
    // flat bars 10 mm, gap 20 mm, upright, 0.5 m/s: 2.42 * 0.5^(4/3) * 0.0127465
    let s = Screen::new(2.0, 1.0, Bar::Flat, 0.01, 0.02, 90.0).unwrap();
    let h = s.head_loss(1.0, 0.0).unwrap();
    close(
        h,
        2.42 * 0.5_f64.powf(4.0 / 3.0) * 0.25 / (2.0 * 9.806_65),
        1e-12,
    );
    close(h, 0.01224, 1e-3);
}

#[test]
fn leaning_the_bars_and_shaping_them_cut_the_loss() {
    let upright = Screen::new(2.0, 1.0, Bar::Flat, 0.01, 0.02, 90.0).unwrap();
    let leaning = Screen::new(2.0, 1.0, Bar::Flat, 0.01, 0.02, 30.0).unwrap();
    let foil = Screen::new(2.0, 1.0, Bar::Streamlined, 0.01, 0.02, 90.0).unwrap();
    let h = upright.head_loss(1.0, 0.0).unwrap();
    close(leaning.head_loss(1.0, 0.0).unwrap(), h * 0.5, 1e-9);
    assert!(foil.head_loss(1.0, 0.0).unwrap() < h / 3.0);
}

#[test]
fn a_blinded_screen_loses_more() {
    let s = Screen::new(2.0, 1.0, Bar::Round, 0.012, 0.0125, 60.0).unwrap();
    let clean = s.head_loss(0.6, 0.0).unwrap();
    close(s.head_loss(0.6, 0.5).unwrap(), 4.0 * clean, 1e-9);
    assert!(s.head_loss(0.6, 0.99).is_err());
    assert!(s.head_loss(0.6, -0.1).is_err());
}

#[test]
fn geometry_of_the_screen() {
    let s = Screen::new(1.5, 0.8, Bar::Flat, 0.01, 0.015, 30.0).unwrap();
    close(s.approach_velocity(0.6), 0.5, 1e-12);
    close(s.open_fraction(), 0.6, 1e-12);
    close(s.face_area(), 2.4, 1e-12);
    assert_eq!(s.bars(), 60);
}

#[test]
fn sizing_for_a_protection_class_meets_it() {
    for p in screen::PROTECTION {
        let s = Screen::sized_for(0.4, 0.7, &p, Bar::Flat, 0.008, 60.0).unwrap();
        assert!(s.shortfalls(0.4, &p).is_empty(), "{}", p.name);
        close(s.approach_velocity(0.4), p.max_approach, 1e-12);
    }
}

#[test]
fn shortfalls_name_the_gap_and_the_velocity() {
    let p = screen::protection("eels-and-smolts").unwrap();
    let s = Screen::new(0.5, 0.5, Bar::Flat, 0.01, 0.03, 60.0).unwrap();
    let short = s.shortfalls(0.5, &p);
    assert_eq!(short.len(), 2, "{short:?}");
    assert!(short[0].contains("30.0 mm gap"));
    assert!(short[1].contains("2.00 m/s"));
}

#[test]
fn names_and_refusals() {
    assert_eq!(Bar::parse("Round").unwrap(), Bar::Round);
    assert!(Bar::parse("square").is_err());
    assert!(screen::protection("whales")
        .unwrap_err()
        .to_string()
        .contains("fry"));
    assert!(Screen::new(1.0, 1.0, Bar::Flat, 0.01, 0.01, 95.0).is_err());
    assert!(Screen::new(1.0, 0.0, Bar::Flat, 0.01, 0.01, 60.0).is_err());
    for w in screen::PROTECTION.windows(2) {
        assert!(w[1].max_gap < w[0].max_gap);
    }
}

#[test]
fn screen_command_sizes_a_screen() {
    let (code, out) = run(&["screen", "--flow", "0.4 m3/s", "--depth", "0.8 m"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("eels-and-smolts"), "{out}");
    assert!(out.contains("1.000 m wide"), "{out}");
    assert!(out.contains("approach velocity:     0.50 m/s"), "{out}");
    assert!(out.contains("10.0 mm thick, 12.5 mm gap"), "{out}");
}

#[test]
fn screen_command_flags_an_old_rack_with_exit_three() {
    let (code, out) = run(&[
        "--imperial",
        "screen",
        "--flow",
        "10 cusec",
        "--depth",
        "2 ft",
        "--width",
        "4 ft",
        "--gap",
        "2 in",
        "--protect",
        "adult-fish",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(
        out.contains("short of adult-fish: the 50.8 mm gap"),
        "{out}"
    );
    assert!(out.contains("ft/min"), "{out}");
}
