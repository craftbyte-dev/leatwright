mod common;

use common::close;
use leatwright::weir::Weir;

#[test]
fn a_full_width_plate_against_the_iso_formula() {
    // b = 1.0, P = 0.5, h = 0.2: Ce = 0.602 + 0.075 * 0.4 = 0.632, be = 0.9991, he = 0.201
    let w = Weir::rectangular(1.0, 1.0, 0.5).unwrap();
    let want = 0.632 * (2.0 / 3.0) * (2.0_f64 * 9.806_65).sqrt() * 0.9991 * 0.201_f64.powf(1.5);
    close(w.flow(0.2), want, 1e-12);
    close(w.flow(0.2), 0.1680, 1e-3);
}

#[test]
fn a_contracted_notch_passes_less_than_a_full_width_one() {
    let full = Weir::rectangular(0.6, 0.6, 0.4).unwrap();
    let notch = Weir::rectangular(0.6, 1.5, 0.4).unwrap();
    for h in [0.05, 0.1, 0.2, 0.3] {
        assert!(notch.flow(h) < full.flow(h), "h {h}");
    }
}

#[test]
fn a_ninety_degree_v_notch() {
    // Q = 0.578 * 8/15 * sqrt(2g) * 1 * (0.15085)^2.5
    let w = Weir::v_notch(90.0).unwrap();
    let want = 0.578 * 8.0 / 15.0 * (2.0_f64 * 9.806_65).sqrt() * 0.150_85_f64.powf(2.5);
    close(w.flow(0.15), want, 1e-12);
    close(w.flow(0.15), 0.01209, 3e-3);
}

#[test]
fn a_wider_v_passes_more() {
    let narrow = Weir::v_notch(45.0).unwrap();
    let wide = Weir::v_notch(90.0).unwrap();
    assert!(wide.flow(0.2) > 2.0 * narrow.flow(0.2));
}

#[test]
fn a_broad_crest_is_cd_times_1_705_b_h_to_the_three_halves() {
    let w = Weir::broad_crested(3.0, 0.9).unwrap();
    close(w.flow(0.25), 0.9 * 1.704_7 * 3.0 * 0.125, 1e-4);
}

#[test]
fn head_inverts_flow_for_every_kind() {
    let weirs = [
        Weir::rectangular(1.2, 1.2, 0.6).unwrap(),
        Weir::rectangular(0.5, 1.2, 0.6).unwrap(),
        Weir::v_notch(60.0).unwrap(),
        Weir::broad_crested(4.0, 0.85).unwrap(),
    ];
    for w in weirs {
        for q in [0.005, 0.05, 0.4] {
            let h = w.head(q).unwrap();
            close(w.flow(h), q, 1e-9);
        }
        assert_eq!(w.head(0.0).unwrap(), 0.0);
        assert!(w.head(-1.0).is_err());
    }
}

#[test]
fn no_head_no_flow() {
    let w = Weir::v_notch(90.0).unwrap();
    assert_eq!(w.flow(0.0), 0.0);
    assert_eq!(w.flow(-0.1), 0.0);
}

#[test]
fn weirs_refuse_impossible_measurements() {
    assert!(Weir::rectangular(1.5, 1.0, 0.5).is_err());
    assert!(Weir::rectangular(1.0, 1.0, 0.0).is_err());
    assert!(Weir::v_notch(120.0).is_err());
    assert!(Weir::v_notch(10.0).is_err());
    assert!(Weir::broad_crested(1.0, 1.3).is_err());
    assert!(Weir::broad_crested(0.0, 0.9).is_err());
}

#[test]
fn limits_flag_heads_outside_the_calibration() {
    let plate = Weir::rectangular(1.0, 1.0, 0.1).unwrap();
    assert!(plate.limits(0.02).unwrap().contains("spring clear"));
    assert!(plate.limits(0.3).unwrap().contains("2.5"));
    assert!(plate.limits(0.2).is_none());
    let v = Weir::v_notch(90.0).unwrap();
    assert!(v.limits(0.7).is_some());
    assert!(v.limits(0.3).is_none());
    let broad = Weir::broad_crested(2.0, 0.9).unwrap();
    assert!(broad.limits(0.03).is_some());
    assert!(broad.limits(0.3).is_none());
}

#[test]
fn descriptions_name_the_kind() {
    assert!(Weir::rectangular(1.0, 1.0, 0.3)
        .unwrap()
        .describe()
        .starts_with("full width"));
    assert!(Weir::rectangular(0.4, 1.0, 0.3)
        .unwrap()
        .describe()
        .starts_with("rectangular notch"));
    assert_eq!(Weir::v_notch(90.0).unwrap().describe(), "90 degree V notch");
    assert!(Weir::broad_crested(2.0, 0.9)
        .unwrap()
        .describe()
        .contains("Cd 0.9"));
}

#[test]
fn villemonte_cuts_a_drowned_plate() {
    let w = Weir::rectangular(1.0, 1.0, 0.5).unwrap();
    let free = w.flow(0.2);
    close(
        w.drowned_flow(0.2, 0.1),
        free * (1.0 - 0.5_f64.powf(1.5)).powf(0.385),
        1e-12,
    );
    assert_eq!(w.drowned_flow(0.2, 0.0), free);
    assert_eq!(w.drowned_flow(0.2, 0.2), 0.0);
}

#[test]
fn a_v_notch_drowns_with_its_own_exponent() {
    let w = Weir::v_notch(90.0).unwrap();
    assert_eq!(w.exponent(), 2.5);
    let free = w.flow(0.3);
    close(
        w.drowned_flow(0.3, 0.15),
        free * (1.0 - 0.5_f64.powf(2.5)).powf(0.385),
        1e-12,
    );
}

#[test]
fn a_broad_crest_runs_free_to_its_modular_limit() {
    let w = Weir::broad_crested(2.0, 0.9).unwrap();
    let free = w.flow(0.3);
    assert_eq!(w.drowned_flow(0.3, 0.19), free);
    assert!(w.drowned_flow(0.3, 0.25) < free);
    assert!(w.drowned_flow(0.3, 0.299) < 0.3 * free);
}

#[test]
fn drowned_flow_falls_as_the_tail_rises() {
    let w = Weir::rectangular(0.8, 1.6, 0.4).unwrap();
    let mut last = f64::INFINITY;
    for i in 0..20 {
        let q = w.drowned_flow(0.25, 0.25 * i as f64 / 20.0);
        assert!(q <= last);
        last = q;
    }
}

#[test]
fn drowned_head_inverts_drowned_flow() {
    let w = Weir::rectangular(1.0, 1.0, 0.5).unwrap();
    let h = w.drowned_head(0.1, 0.08).unwrap();
    assert!(h > w.head(0.1).unwrap());
    close(w.drowned_flow(h, 0.08), 0.1, 1e-9);
    close(
        w.drowned_head(0.1, 0.0).unwrap(),
        w.head(0.1).unwrap(),
        1e-12,
    );
}

#[test]
fn a_crump_weir_against_the_standard() {
    // Q = 0.633 sqrt(g) b h^1.5 for heads well over the small head correction
    let w = Weir::crump(5.0).unwrap();
    let q = w.flow(0.5);
    close(
        q,
        1.163
            * (1.0 - 0.0006_f64).powf(1.5)
            * 0.544_331
            * 9.806_65_f64.sqrt()
            * 5.0
            * 0.5_f64.powf(1.5),
        1e-5,
    );
    close(w.head(q).unwrap(), 0.5, 1e-9);
    assert_eq!(w.describe(), "Crump weir 5.000 m");
}

#[test]
fn a_crump_weir_runs_free_to_three_quarters_drowned() {
    let w = Weir::crump(3.0).unwrap();
    let free = w.flow(0.4);
    assert_eq!(w.drowned_flow(0.4, 0.29), free);
    let d = w.drowned_flow(0.4, 0.36);
    assert!(d < free && d > 0.5 * free, "{d} {free}");
    assert!(w.limits(0.02).is_some());
    assert!(Weir::crump(0.0).is_err());
}

#[test]
fn weir_command_on_a_crump() {
    let (code, out) = common::run(&["weir", "--crump", "4 m", "--head", "0.3 m"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Crump weir 4.000 m"), "{out}");
    let (code, out) = common::run(&[
        "weir", "--crump", "4 m", "--vnotch", "90", "--head", "0.3 m",
    ]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("--crump"), "{out}");
}
