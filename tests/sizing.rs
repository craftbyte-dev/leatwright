mod common;

use common::run;
use leatwright::sizing;
use leatwright::wheel::Kind;

#[test]
fn a_high_fall_favours_the_overshot_over_the_undershot() {
    let c = sizing::candidates(4.5, 0.15).unwrap();
    let get = |k| c.iter().find(|x| x.kind == k).unwrap();
    let over = get(Kind::Overshot).result.as_ref().unwrap();
    // the impulse wheels would be a few centimetres wide on so little water
    assert!(get(Kind::Undershot)
        .result
        .as_ref()
        .unwrap_err()
        .contains("mm wide"));
    assert!(over.efficiency > 0.55);
    assert!(get(Kind::Overshot).usual);
    assert!(!get(Kind::Undershot).usual);
    assert!((get(Kind::Overshot).diameter - 4.0).abs() < 1e-9);
}

#[test]
fn a_low_fall_cannot_take_an_overshot() {
    let c = sizing::candidates(0.4, 1.0).unwrap();
    let over = c.iter().find(|x| x.kind == Kind::Overshot).unwrap();
    assert!(over.result.is_err());
    let pon = c.iter().find(|x| x.kind == Kind::Poncelet).unwrap();
    assert!(pon.result.is_ok());
}

#[test]
fn every_built_candidate_works_sensibly() {
    for (h, q) in [(4.5, 0.15), (2.5, 0.6), (1.2, 1.5)] {
        for c in sizing::candidates(h, q).unwrap() {
            if let Ok(p) = &c.result {
                assert!(
                    p.efficiency > 0.0 && p.efficiency < 0.9,
                    "{:?} at {h} {q}: {}",
                    c.kind,
                    p.efficiency
                );
                assert!(c.diameter > 0.0 && c.width > 0.0);
            }
        }
    }
}

#[test]
fn the_screw_carries_its_flow_below_top_speed() {
    let s = sizing::screw_for(2.5, 1.2).unwrap();
    let top = leatwright::screw::top_speed(2.0 * s.screw.outer);
    assert!((s.capacity(top) * 0.9 - 1.2).abs() < 1e-6);
}

#[test]
fn compare_command_lists_every_kind() {
    let (code, out) = run(&["compare", "--head", "15 ft", "--flow", "150 l/s"]);
    assert_eq!(code, 0, "{out}");
    for k in [
        "overshot",
        "high-breast",
        "low-breast",
        "poncelet",
        "undershot",
        "screw",
    ] {
        assert!(out.lines().any(|l| l.starts_with(k)), "{k}: {out}");
    }
    assert!(out.contains("in the water"), "{out}");
    assert!(out.contains("outside its usual range"), "{out}");
}

#[test]
fn compare_command_says_why_a_kind_cannot_be_built() {
    let (code, out) = run(&["compare", "--head", "0.4 m", "--flow", "1 m3/s"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("cannot be built"), "{out}");
}

#[test]
fn a_wheel_too_small_or_too_wide_is_refused() {
    let c = sizing::candidates(1.2, 1.5).unwrap();
    let over = c.iter().find(|x| x.kind == Kind::Overshot).unwrap();
    assert!(over
        .result
        .as_ref()
        .unwrap_err()
        .contains("only 0.70 m across"));
    let c = sizing::candidates(2.6, 9.0).unwrap();
    let over = c.iter().find(|x| x.kind == Kind::Overshot).unwrap();
    assert!(
        over.result.as_ref().unwrap_err().contains("m wide"),
        "{:?}",
        over.result
    );
}
