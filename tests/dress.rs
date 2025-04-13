mod common;

use common::close;
use leatwright::dress::Dress;

#[test]
fn the_usual_dress_for_a_four_foot_stone() {
    let d = Dress::usual(1.22).unwrap();
    assert_eq!(d.harps, 10);
    assert_eq!(d.furrows, 4);
    close(d.draft, 1.22 / 12.0, 1e-12);
    close(d.spacing(), 0.095, 1e-12);
}

#[test]
fn every_master_runs_from_the_eye_to_the_skirt() {
    let d = Dress::usual(1.22).unwrap();
    let masters: Vec<_> = d.furrows().into_iter().filter(|f| f.rank == 0).collect();
    assert_eq!(masters.len(), 10);
    for m in masters {
        close(m.offset, d.draft, 1e-12);
        close(m.end, (d.radius.powi(2) - d.draft.powi(2)).sqrt(), 1e-12);
        close(m.start, (d.eye.powi(2) - d.draft.powi(2)).sqrt(), 1e-12);
    }
}

#[test]
fn journeymen_get_shorter_outward() {
    let d = Dress::usual(1.22).unwrap();
    let harp0: Vec<_> = d.furrows().into_iter().filter(|f| f.harp == 0).collect();
    assert!(harp0.len() >= 3, "{harp0:?}");
    for w in harp0.windows(2) {
        assert!(w[1].length() < w[0].length(), "{w:?}");
        close(w[1].offset - w[0].offset, d.spacing(), 1e-12);
    }
}

#[test]
fn a_furrow_share_near_a_third() {
    let share = Dress::usual(1.22).unwrap().furrow_share();
    assert!(share > 0.2 && share < 0.5, "{share}");
    let close_cut = Dress {
        land_width: 0.02,
        furrows: 6,
        ..Dress::usual(1.22).unwrap()
    };
    assert!(close_cut.furrow_share() > share);
}

#[test]
fn the_scissor_angle_closes_toward_the_skirt() {
    let d = Dress::usual(1.22).unwrap();
    let skirt = d.scissor(d.radius).unwrap();
    close(skirt, 2.0 * (d.draft / d.radius).asin(), 1e-12);
    assert!(d.scissor(0.3).unwrap() > skirt);
    // about nineteen degrees at the skirt for an inch to the foot
    close(skirt.to_degrees(), 19.19, 1e-3);
    assert!(d.scissor(0.05).is_err());
    assert!(d.scissor(1.0).is_err());
    assert_eq!(Dress { draft: 0.0, ..d }.scissor(0.5).unwrap(), 0.0);
}

#[test]
fn crossings_are_the_square_of_the_furrows() {
    let d = Dress::usual(1.22).unwrap();
    let n = d.furrows().len();
    assert_eq!(d.crossings_per_turn(), n * n);
}

#[test]
fn patterns_that_cannot_be_cut_are_refused() {
    let d = Dress::usual(1.22).unwrap();
    assert!(Dress { harps: 2, ..d }.checked().is_err());
    assert!(Dress { furrows: 0, ..d }.checked().is_err());
    assert!(Dress { eye: 0.4, ..d }.checked().is_err());
    assert!(Dress { draft: 0.4, ..d }.checked().is_err());
    assert!(Dress {
        furrow_width: 0.0,
        ..d
    }
    .checked()
    .is_err());
}

use common::run;

#[test]
fn the_drawing_shades_every_furrow() {
    let d = Dress::usual(1.22).unwrap();
    let svg = leatwright::drawings::dress(&d);
    assert_eq!(svg.matches("<polygon").count(), d.furrows().len());
    assert!(svg.contains("10 harps of 4 furrows"));
}

#[test]
fn dress_command_for_a_four_foot_stone() {
    let path = common::temp("dress.svg");
    let p = path.display().to_string();
    let (code, out) = run(&["dress", "--diameter", "4 ft", "--svg", &p]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("10 harps of up to 4 furrows"), "{out}");
    assert!(out.contains("master"), "{out}");
    assert!(out.contains("journeyman 1"), "{out}");
    assert!(out.contains("scissor at the skirt:"), "{out}");
    assert!(std::fs::read_to_string(&path).unwrap().contains("<polygon"));
}

#[test]
fn dress_command_in_imperial_with_a_custom_pattern() {
    let (code, out) = run(&[
        "--imperial",
        "dress",
        "--diameter",
        "4 ft 6 in",
        "--harps",
        "12",
        "--furrows",
        "3",
        "--draft",
        "3 in",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("12 harps of up to 3 furrows"), "{out}");
    assert!(out.contains("draft circle:"), "{out}");
    assert!(out.contains("3 in"), "{out}");
    let (code, out) = run(&["dress", "--diameter", "4 ft", "--harps", "40"]);
    assert_eq!(code, 2);
    assert!(out.contains("3 to 24 harps"), "{out}");
}
