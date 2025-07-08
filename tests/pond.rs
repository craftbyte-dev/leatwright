mod common;

use common::close;
use leatwright::pond::Pond;
use leatwright::weir::Weir;

fn bywash() -> Weir {
    Weir::broad_crested(3.0, 0.9).unwrap()
}

#[test]
fn a_box_pond_stores_area_times_depth() {
    let p = Pond::new(vec![10.0, 12.0], vec![500.0, 500.0], bywash()).unwrap();
    close(p.storage(11.0), 500.0, 1e-12);
    close(p.storage(12.0), 1000.0, 1e-12);
    close(p.storage(9.0), 0.0, 1e-12);
    // above the crest the top area carries on
    close(p.storage(12.1), 1050.0, 1e-9);
    close(p.usable(11.5), 250.0, 1e-12);
}

#[test]
fn a_sloping_pond_by_the_trapezium_rule() {
    let p = Pond::new(vec![0.0, 1.0, 2.0], vec![100.0, 300.0, 500.0], bywash()).unwrap();
    close(p.storage(1.0), 200.0, 1e-12);
    close(p.storage(2.0), 600.0, 1e-12);
    close(p.area(1.5), 400.0, 1e-12);
    close(p.storage(1.5), 200.0 + 0.5 * (300.0 + 400.0) * 0.5, 1e-12);
}

#[test]
fn level_for_inverts_storage() {
    let p = Pond::new(vec![0.0, 1.0, 2.0], vec![100.0, 300.0, 500.0], bywash()).unwrap();
    for v in [10.0, 200.0, 450.0, 600.0, 700.0] {
        close(p.storage(p.level_for(v).unwrap()), v, 1e-9);
    }
    close(p.level_for(0.0).unwrap(), 0.0, 1e-12);
    assert!(p.level_for(-1.0).is_err());
}

#[test]
fn a_prismatic_pond_matches_its_frustum() {
    let p = Pond::prismatic(20.0, 1.5, 2500.0, 2.0, bywash()).unwrap();
    // a square frustum, 50 m across at the top and 44 m at the floor
    let (a1, a0) = (2500.0_f64, 44.0_f64 * 44.0);
    let frustum = 1.5 / 3.0 * (a0 + a1 + (a0 * a1).sqrt());
    close(p.storage(21.5), frustum, 1e-3);
    close(p.floor(), 20.0, 1e-12);
    close(p.crest(), 21.5, 1e-12);
}

#[test]
fn the_bywash_spills_above_the_crest_only() {
    let p = Pond::new(vec![0.0, 2.0], vec![400.0, 400.0], bywash()).unwrap();
    assert_eq!(p.spill(1.9), 0.0);
    close(p.spill(2.2), bywash().flow(0.2), 1e-12);
}

#[test]
fn ponds_refuse_odd_tables() {
    assert!(Pond::new(vec![0.0], vec![1.0], bywash()).is_err());
    assert!(Pond::new(vec![0.0, 1.0], vec![1.0], bywash()).is_err());
    assert!(Pond::new(vec![1.0, 0.0], vec![1.0, 2.0], bywash()).is_err());
    assert!(Pond::new(vec![0.0, 1.0], vec![300.0, 200.0], bywash()).is_err());
    assert!(Pond::new(vec![0.0, 1.0], vec![0.0, 0.0], bywash()).is_err());
    assert!(Pond::prismatic(0.0, 3.0, 100.0, 3.0, bywash()).is_err());
}

#[test]
fn a_pond_below_datum_still_finds_its_level() {
    let p = Pond::new(vec![-3.0, -2.0, -1.4], vec![300.0, 600.0, 900.0], bywash()).unwrap();
    for v in [10.0, 300.0, 700.0, 2000.0] {
        close(p.storage(p.level_for(v).unwrap()), v, 1e-9);
    }
    assert!(p.level_for(2000.0).unwrap() > -1.4);
}
