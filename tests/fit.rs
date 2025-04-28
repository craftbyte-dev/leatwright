mod common;

use common::close;
use leatwright::fit::{self, Gauging};
use leatwright::tail::Rating;

fn gaugings(r: &Rating, levels: &[f64]) -> Vec<Gauging> {
    levels
        .iter()
        .map(|&h| Gauging {
            level: h,
            flow: r.flow(h),
        })
        .collect()
}

#[test]
fn a_rating_is_recovered_from_its_own_gaugings() {
    let truth = Rating::new(6.5, 1.7, 95.3).unwrap();
    let g = gaugings(&truth, &[95.45, 95.6, 95.8, 96.1, 96.5, 97.0]);
    let f = fit::fit(&g).unwrap();
    close(f.rating.zero, 95.3, 1e-3);
    close(f.rating.b, 1.7, 1e-2);
    close(f.rating.a, 6.5, 2e-2);
    assert!(f.r_squared > 0.9999);
    assert!(f.worst < 0.01);
}

#[test]
fn noisy_gaugings_still_fit_closely() {
    let truth = Rating::new(4.0, 2.0, 50.0).unwrap();
    let mut g = gaugings(&truth, &[50.2, 50.3, 50.45, 50.6, 50.8, 51.0, 51.3]);
    for (i, x) in g.iter_mut().enumerate() {
        x.flow *= 1.0 + if i % 2 == 0 { 0.04 } else { -0.04 };
    }
    let f = fit::fit(&g).unwrap();
    assert!(f.r_squared > 0.98, "{}", f.r_squared);
    assert!(f.worst < 0.15, "{}", f.worst);
    assert!(f.rating.zero < 50.2);
}

#[test]
fn too_few_or_level_gaugings_are_refused() {
    let g = vec![
        Gauging {
            level: 1.0,
            flow: 1.0
        };
        3
    ];
    assert!(fit::fit(&g).is_err());
    let g = vec![
        Gauging {
            level: 1.0,
            flow: 1.0
        };
        5
    ];
    assert!(fit::fit(&g)
        .unwrap_err()
        .to_string()
        .contains("different levels"));
}

#[test]
fn gaugings_read_with_their_units() {
    let text = "# gauged at the tail bridge\nlevel ft,flow cusec\n312.5,10\n313.0,25\n313.5,48\n314.2,90\n";
    let g = fit::read_gaugings("g.csv", text).unwrap();
    assert_eq!(g.len(), 4);
    close(g[0].level, 312.5 * 0.3048, 1e-12);
    close(g[3].flow, 90.0 * 0.028_316_846_592, 1e-12);
}

#[test]
fn bad_gauging_files_are_named() {
    assert!(fit::read_gaugings("g.csv", "").is_err());
    let err = fit::read_gaugings("g.csv", "level,flow\n1,2\n").unwrap_err();
    assert!(err.to_string().contains("level m,flow m3/s"), "{err}");
    let err = fit::read_gaugings("g.csv", "level m,flow m3/s\n1,x\n").unwrap_err();
    assert!(err.to_string().contains("gauging 1"), "{err}");
    let err = fit::read_gaugings("g.csv", "level m,flow m3/s\n1,0\n").unwrap_err();
    assert!(err.to_string().contains("no flow"), "{err}");
    assert!(fit::read_gaugings("g.csv", "level furlong,flow m3/s\n1,1\n").is_err());
}
