mod common;

use common::close;
use leatwright::wheel::{self, Kind, KINDS};

#[test]
fn kinds_read_by_name_and_alias() {
    assert_eq!(Kind::parse("Overshot").unwrap(), Kind::Overshot);
    assert_eq!(Kind::parse("backshot").unwrap(), Kind::Pitchback);
    assert_eq!(Kind::parse("breastshot").unwrap(), Kind::HighBreast);
    assert_eq!(Kind::parse("low breast").unwrap(), Kind::LowBreast);
    assert_eq!(Kind::parse("archimedes_screw").unwrap(), Kind::Screw);
    let err = Kind::parse("pelton").unwrap_err();
    assert!(err.to_string().contains("poncelet"), "{err}");
}

#[test]
fn every_kind_reads_back_by_its_own_name() {
    for k in KINDS {
        assert_eq!(Kind::parse(k.name()).unwrap(), k);
        assert_eq!(k.range().kind, k);
    }
}

#[test]
fn ranges_are_sensible() {
    for k in KINDS {
        let r = k.range();
        assert!(r.head.0 < r.head.1 && r.flow.0 < r.flow.1, "{}", k.name());
        assert!(
            r.efficiency.0 < r.efficiency.1 && r.efficiency.1 < 0.9,
            "{}",
            k.name()
        );
    }
    // the gravity wheels beat the impulse wheels
    assert!(Kind::Overshot.range().efficiency.0 > Kind::Undershot.range().efficiency.1);
    assert!(Kind::Overshot.gravity() && !Kind::Undershot.gravity() && !Kind::Poncelet.gravity());
}

#[test]
fn water_power_is_rho_g_q_h() {
    close(wheel::water_power(0.2, 4.0), 999.7 * 9.806_65 * 0.8, 1e-12);
}

#[test]
fn a_high_fall_with_little_water_suits_an_overshot() {
    let fits = wheel::fits(4.5, 0.15).unwrap();
    assert!(fits[0].suits());
    assert!(matches!(
        fits[0].kind,
        Kind::Overshot | Kind::Pitchback | Kind::Screw
    ));
    let under = fits.iter().find(|f| f.kind == Kind::Undershot).unwrap();
    assert!(!under.suits() && !under.head_ok);
    let n = fits.iter().filter(|f| f.suits()).count();
    assert!(fits[..n].iter().all(|f| f.suits()));
}

#[test]
fn a_low_fall_with_plenty_suits_the_impulse_wheels() {
    let fits = wheel::fits(0.9, 1.2).unwrap();
    let suiting: Vec<Kind> = fits.iter().filter(|f| f.suits()).map(|f| f.kind).collect();
    assert!(suiting.contains(&Kind::Poncelet));
    assert!(suiting.contains(&Kind::Undershot));
    assert!(!suiting.contains(&Kind::Overshot));
    // the Poncelet makes more of it than flat paddles
    let p = |k| fits.iter().find(|f| f.kind == k).unwrap().power;
    assert!(p(Kind::Poncelet) > 1.5 * p(Kind::Undershot));
}

#[test]
fn fits_refuses_no_head_or_no_flow() {
    assert!(wheel::fits(0.0, 1.0).is_err());
    assert!(wheel::fits(2.0, -1.0).is_err());
}
