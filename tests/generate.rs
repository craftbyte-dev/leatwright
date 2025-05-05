mod common;

use common::{close, example, run};
use leatwright::generate::{self, Generator, Prices};
use leatwright::mill::Mill;
use std::path::Path;

#[test]
fn output_balances_the_losses() {
    let g = Generator::new(10_000.0).unwrap();
    let shaft = 8000.0;
    let out = g.output(shaft);
    let losses = 10_000.0 * (0.03 + 0.05 * (out / 10_000.0).powi(2));
    close(out + losses, shaft * 0.95, 1e-9);
}

#[test]
fn efficiency_falls_away_at_light_load() {
    let g = Generator::new(10_000.0).unwrap();
    assert!(g.efficiency(10_000.0) > 0.8);
    assert!(g.efficiency(1000.0) < g.efficiency(8000.0));
    assert_eq!(g.output(200.0), 0.0);
    assert_eq!(g.efficiency(0.0), 0.0);
}

#[test]
fn a_generator_gives_no_more_than_its_rating() {
    let g = Generator::new(5000.0).unwrap();
    close(g.output(50_000.0), 5000.0, 1e-12);
}

#[test]
fn prices_refuse_nonsense() {
    assert!(Prices::new(-1.0, 0.2, 0.3).is_err());
    assert!(Prices::new(0.05, 0.2, 1.3).is_err());
    assert!(Generator::new(0.0).is_err());
}

#[test]
fn a_year_of_generation_at_cleave_end() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let y = leatwright::year::work(&m, 24.0).unwrap();
    let g = Generator::new(3000.0).unwrap();
    let r = generate::generate(&y, &g, &Prices::new(0.06, 0.24, 0.3).unwrap());
    assert!(
        r.capacity_factor > 0.2 && r.capacity_factor < 0.95,
        "{}",
        r.capacity_factor
    );
    close(r.value, r.energy * (0.3 * 0.24 + 0.7 * 0.06), 1e-9);
    assert!(r.monthly[0] > r.monthly[7]);
}

#[test]
fn generate_command_prints_the_year() {
    let (code, out) = run(&["--metric", "generate", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("capacity factor:"), "{out}");
    assert!(out.contains("pounds (30% used on site)"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("Aug")), "{out}");
    let (code, out) = run(&[
        "generate",
        &example("cleave-end.toml"),
        "--rated",
        "5 kW",
        "--own-use",
        "1.5",
    ]);
    assert_eq!(code, 2, "{out}");
}
