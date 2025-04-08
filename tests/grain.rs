mod common;

use common::close;
use leatwright::grain::{self, PRODUCTS, SACK};

#[test]
fn products_by_name_or_grain() {
    assert_eq!(grain::product("white flour").unwrap().extraction, 0.72);
    assert_eq!(grain::product("wheat").unwrap().name, "wholemeal");
    assert_eq!(grain::product("oats").unwrap().name, "oatmeal");
    assert!(grain::product("quinoa")
        .unwrap_err()
        .to_string()
        .contains("wholemeal"));
}

#[test]
fn finer_flour_takes_more_energy_and_keeps_less() {
    let whole = grain::product("wholemeal").unwrap();
    let white = grain::product("white-flour").unwrap();
    assert!(white.energy > whole.energy);
    assert!(white.extraction < whole.extraction);
    for p in PRODUCTS {
        assert!(p.extraction > 0.0 && p.extraction <= 1.0, "{}", p.name);
        assert!(p.energy > 5.0 && p.energy < 40.0, "{}", p.name);
    }
}

#[test]
fn a_bushel_of_wheat_weighs_62_pounds() {
    close(
        grain::product("wheat").unwrap().bushel(),
        62.0 * 0.453_592_37,
        1e-12,
    );
    close(SACK, 127.006, 1e-5);
}

#[test]
fn a_day_of_white_flour() {
    let p = grain::product("white-flour").unwrap();
    let o = p.output(100.0, 8.0, SACK).unwrap();
    close(o.grain, 800.0, 1e-12);
    close(o.product, 576.0, 1e-12);
    close(o.offal, 224.0, 1e-12);
    close(o.sacks, 576.0 / SACK, 1e-12);
    close(o.bushels, 800.0 / p.bushel(), 1e-12);
}

#[test]
fn output_refuses_negatives() {
    let p = grain::product("wholemeal").unwrap();
    assert!(p.output(-1.0, 8.0, SACK).is_err());
    assert!(p.output(100.0, -1.0, SACK).is_err());
    assert!(p.output(100.0, 8.0, 0.0).is_err());
    assert_eq!(p.output(0.0, 8.0, 16.0).unwrap().sacks, 0.0);
}
