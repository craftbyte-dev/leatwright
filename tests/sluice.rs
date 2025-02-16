mod common;

use common::close;
use leatwright::sluice::{Gate, CONTRACTION};

#[test]
fn a_free_jet_from_energy() {
    // a = 0.2, h1 = 1.0: ca = 0.122, q = 0.122 sqrt(2 g 0.878 / (1 - 0.122^2))
    let g = Gate::new(1.0, 0.2).unwrap();
    let d = g.discharge(1.0, 0.0).unwrap();
    let ca: f64 = 0.122;
    let want = ca * (2.0 * 9.806_65 * (1.0 - ca) / (1.0 - ca * ca)).sqrt();
    close(d.flow, want, 1e-12);
    assert!(!d.drowned);
    close(d.jet_depth, ca, 1e-12);
    // the coefficient sits where the textbooks put it for a/h1 = 0.2
    assert!(
        d.coefficient > 0.56 && d.coefficient < 0.58,
        "{}",
        d.coefficient
    );
}

#[test]
fn a_low_tail_leaves_the_jet_free() {
    let g = Gate::new(0.8, 0.15).unwrap();
    let free = g.discharge(1.2, 0.0).unwrap();
    let low = g.discharge(1.2, free.free_limit * 0.99).unwrap();
    assert!(!low.drowned);
    close(low.flow, free.flow, 1e-12);
}

#[test]
fn a_high_tail_drowns_the_gate_and_cuts_the_flow() {
    let g = Gate::new(0.8, 0.15).unwrap();
    let free = g.discharge(1.2, 0.0).unwrap();
    let mut last = free.flow;
    for tail in [0.6, 0.8, 1.0, 1.15] {
        let d = g.discharge(1.2, tail).unwrap();
        assert!(d.drowned, "tail {tail}");
        assert!(d.flow < last, "tail {tail}: {} after {last}", d.flow);
        assert!(d.jet_depth > CONTRACTION * 0.15 && d.jet_depth < 1.2);
        last = d.flow;
    }
}

#[test]
fn drowning_steps_the_flow_down_a_little_at_the_free_limit() {
    // with a fixed contraction the method has no root near the jet once the jump is
    // drowned, so the flow drops a few per cent at once rather than easing down
    let g = Gate::new(1.0, 0.2).unwrap();
    let free = g.discharge(1.5, 0.0).unwrap();
    let just = g.discharge(1.5, free.free_limit * 1.001).unwrap();
    assert!(just.drowned);
    assert!(just.flow < free.flow);
    assert!(
        just.flow > 0.9 * free.flow,
        "{} against {}",
        just.flow,
        free.flow
    );
}

#[test]
fn drowned_flow_balances_energy_and_momentum() {
    let g = Gate::new(1.0, 0.25).unwrap();
    let (h1, y3) = (1.4, 0.9);
    let d = g.discharge(h1, y3).unwrap();
    let ca = CONTRACTION * 0.25;
    let v = d.flow / ca;
    let gr = 9.806_65;
    close(
        h1 + (d.flow / h1).powi(2) / (2.0 * gr),
        d.jet_depth + v * v / (2.0 * gr),
        1e-9,
    );
    let m_up = d.jet_depth.powi(2) / 2.0 + d.flow * v / gr;
    let m_down = y3 * y3 / 2.0 + d.flow * d.flow / (gr * y3);
    close(m_up, m_down, 1e-9);
}

#[test]
fn a_gate_clear_of_the_water_is_a_weir() {
    let g = Gate::new(1.0, 0.6).unwrap();
    let err = g.discharge(0.5, 0.0).unwrap_err();
    assert!(err.to_string().contains("weir"), "{err}");
    assert!(Gate::new(1.0, 0.1).unwrap().discharge(0.5, 0.6).is_err());
    assert!(Gate::new(0.0, 0.1).is_err());
}

#[test]
fn opening_for_a_flow_inverts_the_discharge() {
    for tail in [0.0, 0.7] {
        let a = Gate::opening_for(0.9, 0.35, 1.1, tail).unwrap();
        let d = Gate::new(0.9, a).unwrap().discharge(1.1, tail).unwrap();
        close(d.flow, 0.35, 1e-8);
    }
}

#[test]
fn opening_for_more_than_the_gate_can_pass() {
    let err = Gate::opening_for(0.3, 5.0, 0.8, 0.0).unwrap_err();
    assert!(err.to_string().contains("passes at most"), "{err}");
}

#[test]
fn thrust_and_lifting_force() {
    let g = Gate::new(1.0, 0.2).unwrap();
    // 0.8 m of water on a 1 m leaf: rho g 0.64 / 2
    close(g.thrust(1.0, 0.0), 999.7 * 9.806_65 * 0.32, 1e-12);
    close(
        g.thrust(1.0, 0.5),
        999.7 * 9.806_65 * (0.64 - 0.09) / 2.0,
        1e-12,
    );
    let lift = g.lifting_force(1.0, 0.0, 800.0, 0.5);
    close(lift, 800.0 + 0.5 * g.thrust(1.0, 0.0), 1e-12);
}
