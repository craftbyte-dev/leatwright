mod common;

use common::close;
use leatwright::survey;

const BOOK: &str = "\
station,bs m,is m,fs m,remark
BM1,1.425,,,benchmark on the head weir
A,,1.810,,leat bed at intake
CP1,0.962,,2.317,change point
B,,1.205,,leat bed at the bend
CP2,1.104,,2.588,change point
C,,,3.010,tail water at the wheel
";

#[test]
fn a_booking_reduces_by_rise_and_fall() {
    let r = survey::read_book("b.csv", BOOK).unwrap();
    assert_eq!(r.len(), 6);
    let b = survey::reduce(&r, 100.0).unwrap();
    close(b.lines[1].level, 100.0 - 0.385, 1e-9);
    close(b.lines[1].fall, 0.385, 1e-9);
    close(b.lines[2].level, 100.0 + 1.425 - 2.317, 1e-9);
    // B is read from the CP1 set up's backsight
    assert_eq!(b.lines[3].rise, 0.0);
    close(b.lines[3].fall, 1.205 - 0.962, 1e-9);
    close(b.lines[3].level, b.lines[2].level + 0.962 - 1.205, 1e-9);
    close(
        b.lines[5].level,
        100.0 + (1.425 + 0.962 + 1.104) - (2.317 + 2.588 + 3.010),
        1e-9,
    );
    assert!(b.checks());
    assert_eq!(b.setups, 3);
    close(b.level_of("c").unwrap(), b.lines[5].level, 1e-12);
    assert!(b.level_of("Z").is_none());
}

#[test]
fn the_three_checks_agree() {
    let b = survey::reduce(&survey::read_book("b.csv", BOOK).unwrap(), 50.0).unwrap();
    close(
        b.sum_backsights - b.sum_foresights,
        b.sum_rises - b.sum_falls,
        1e-9,
    );
    close(b.sum_rises - b.sum_falls, b.lines[5].level - 50.0, 1e-9);
}

#[test]
fn a_book_in_feet() {
    let text = "station,bs ft,is ft,fs ft\nBM,4.50,,\nX,,,6.00\n";
    let b = survey::reduce(&survey::read_book("f.csv", text).unwrap(), 30.0).unwrap();
    close(b.lines[1].level, 30.0 - 1.5 * 0.3048, 1e-9);
}

#[test]
fn bookings_that_cannot_be_reduced() {
    let r = survey::read_book("b.csv", "station,bs m,is m,fs m\nA,,1.2,\nB,,,1.0\n").unwrap();
    assert!(survey::reduce(&r, 0.0)
        .unwrap_err()
        .to_string()
        .contains("starts with a backsight"));
    let r = survey::read_book("b.csv", "station,bs m,is m,fs m\nA,1.2,,\nB,1.0,,\n").unwrap();
    assert!(survey::reduce(&r, 0.0).is_err());
    let r = survey::read_book("b.csv", "station,bs m,is m,fs m\nA,1.2,,\nB,1.0,,1.1\n").unwrap();
    assert!(survey::reduce(&r, 0.0)
        .unwrap_err()
        .to_string()
        .contains("ends on a backsight"));
    assert!(survey::reduce(&[], 0.0).is_err());
}

#[test]
fn bad_books_name_their_line() {
    assert!(survey::read_book("b.csv", "").is_err());
    assert!(survey::read_book("b.csv", "point,bs,is,fs\n").is_err());
    let err = survey::read_book("b.csv", "station,bs m,is m,fs m\nA,x,,\n").unwrap_err();
    assert!(err.to_string().contains("b.csv line 2"), "{err}");
    let err = survey::read_book("b.csv", "station,bs m,is m,fs m\nA,1.2,1.3,\n").unwrap_err();
    assert!(err.to_string().contains("stands alone"), "{err}");
    let err = survey::read_book("b.csv", "station,bs m,is m,fs m\nA,,,\n").unwrap_err();
    assert!(err.to_string().contains("no sight"), "{err}");
    assert!(survey::read_book("b.csv", "station,bs furlong,is,fs\nA,1,,\n").is_err());
}

use common::{example, run};

#[test]
fn closing_on_the_benchmark_spreads_the_misclosure() {
    let text = std::fs::read_to_string(example("cleave-end-levels.csv")).unwrap();
    let r = survey::read_book("levels", &text).unwrap();
    let b = survey::reduce(&r, 100.0).unwrap();
    assert!(b.checks());
    let c = b.close_on(&r, "BM1", 100.0).unwrap();
    assert!(c.misclosure.abs() < 0.01, "{}", c.misclosure);
    assert!(c.acceptable(), "{c:?}");
    close(*c.adjusted.last().unwrap(), 100.0, 1e-9);
    close(c.adjusted[0], 100.0, 1e-12);
    // the tail lies near the level the mill file gives it
    let tail = b.lines.iter().position(|l| l.station == "TAIL").unwrap();
    assert!(
        (c.adjusted[tail] - 95.52).abs() < 0.02,
        "{}",
        c.adjusted[tail]
    );
}

#[test]
fn allowance_grows_with_the_root_of_the_set_ups() {
    close(survey::allowance(4), 0.01, 1e-12);
    let r = survey::read_book("b", "station,bs m,is m,fs m\nA,1.000,,\nB,,,1.500\n").unwrap();
    let b = survey::reduce(&r, 10.0).unwrap();
    assert!(!b.close_on(&r, "B", 9.4).unwrap().acceptable());
    assert!(b.close_on(&r, "Q", 9.4).is_err());
}

#[test]
fn survey_command_closes_and_gives_the_fall() {
    let (code, out) = run(&[
        "survey",
        &example("cleave-end-levels.csv"),
        "--start",
        "100 m",
        "--close",
        "BM1=100 m",
        "--fall",
        "PENT,TAIL",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("the arithmetic checks"), "{out}");
    assert!(out.contains("acceptable"), "{out}");
    assert!(out.contains("fall from PENT to TAIL:"), "{out}");
}

#[test]
fn survey_command_flags_a_bad_closure() {
    let (code, out) = run(&[
        "survey",
        &example("cleave-end-levels.csv"),
        "--start",
        "100 m",
        "--close",
        "BM1=100.2 m",
    ]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("level it again"), "{out}");
    let (code, out) = run(&[
        "survey",
        &example("cleave-end-levels.csv"),
        "--start",
        "100 m",
        "--close",
        "BM1",
    ]);
    assert_eq!(code, 2, "{out}");
}

#[test]
fn collimation_agrees_with_rise_and_fall() {
    let text = std::fs::read_to_string(example("cleave-end-levels.csv")).unwrap();
    let r = survey::read_book("levels", &text).unwrap();
    let rf = survey::reduce(&r, 100.0).unwrap();
    let hc = survey::collimate(&r, 100.0).unwrap();
    assert_eq!(hc.len(), rf.lines.len());
    for (c, l) in hc.iter().zip(&rf.lines) {
        close(c.level, l.level, 1e-9);
    }
    close(hc[0].collimation, 101.412, 1e-9);
    assert!(survey::collimate(&[], 0.0).is_err());
}

#[test]
fn survey_command_by_collimation() {
    let (code, out) = run(&[
        "survey",
        &example("cleave-end-levels.csv"),
        "--start",
        "100 m",
        "--collimation",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("station"), "{out}");
    assert!(out.contains("collimation"), "{out}");
    assert!(out.contains("agrees with rise and fall to 0.0 mm"), "{out}");
}
