mod common;

use common::{example, run};
use leatwright::mill::Mill;
use leatwright::summary;
use std::path::Path;

#[test]
fn a_summary_carries_the_working_point_and_stones() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let s = summary::summarise(&m).unwrap();
    assert_eq!(s.name, "Cleave End Mill");
    assert_eq!(s.kind, "overshot");
    assert_eq!(s.stones.len(), 2);
    assert!(s.shaft_power_w > 1000.0 && s.efficiency < 1.0);
    assert!((s.flow_m3s - 0.15).abs() < 1e-12);
}

#[test]
fn json_reads_back() {
    let m = Mill::read(Path::new(&example("brindle-weir.toml"))).unwrap();
    let text = summary::to_json(&summary::summarise(&m).unwrap()).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["kind"], "high-breast");
    assert!(v["stones"][0]["grain_kg_per_h"].as_f64().unwrap() > 0.0);
    assert!(v["findings"].is_array());
    assert!(text.ends_with("}\n"));
}

#[test]
fn info_and_check_print_json() {
    let (code, out) = run(&["info", &example("marrowby.toml"), "--json"]);
    assert_eq!(code, 0, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["name"], "Marrowby Mill");
    let (code, out) = run(&["check", &example("cleave-end.toml"), "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let n = v.as_array().unwrap().len();
    assert_eq!(code, if n == 0 { 0 } else { 3 }, "{out}");
}

#[test]
fn the_summary_carries_the_pond_gate_and_machines() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let s = summary::summarise(&m).unwrap();
    assert!(s.pond_hours.unwrap() > 1.0);
    assert!(s.gate_opening_m.unwrap() > 0.0);
    assert!(s.machines_w > 1000.0);
    let bare =
        summary::summarise(&Mill::read(Path::new(&example("marrowby.toml"))).unwrap()).unwrap();
    assert!(bare.pond_hours.is_none() && bare.gate_opening_m.is_none());
    assert_eq!(bare.machines_w, 0.0);
    let text = summary::to_json(&bare).unwrap();
    assert!(text.contains("\"pond_hours\": null"), "{text}");
}
