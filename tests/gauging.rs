mod common;

use common::{close, example, run};
use leatwright::gauging::{self, Vertical};

fn v(distance: f64, depth: f64, velocity: f64) -> Vertical {
    Vertical {
        distance,
        depth,
        velocity,
    }
}

#[test]
fn mid_section_against_a_hand_sum() {
    let g = gauging::mid_section(&[
        v(0.0, 0.0, 0.0),
        v(1.0, 0.5, 0.4),
        v(2.0, 0.6, 0.5),
        v(3.0, 0.0, 0.0),
    ])
    .unwrap();
    // each inner vertical stands for a metre: 0.5 * 0.4 + 0.6 * 0.5
    close(g.flow, 0.2 + 0.3, 1e-12);
    close(g.area, 1.1, 1e-12);
    close(g.width, 3.0, 1e-12);
    close(g.mean_velocity(), 0.5 / 1.1, 1e-12);
    close(g.largest_share(), 0.6, 1e-12);
}

#[test]
fn a_uniform_channel_gauges_to_its_area_times_velocity() {
    let mut vs = vec![v(0.0, 0.0, 0.0)];
    for i in 1..20 {
        vs.push(v(i as f64 * 0.1, 0.5, 0.8));
    }
    vs.push(v(2.0, 0.0, 0.0));
    let g = gauging::mid_section(&vs).unwrap();
    close(g.flow, 1.9 * 0.5 * 0.8, 1e-9);
}

#[test]
fn readings_in_every_form() {
    let two = gauging::read(
        "g",
        "distance m,depth m,v02 m/s,v08 m/s\n0,0,0,0\n1,0.5,0.5,0.3\n2,0,0,0\n",
    )
    .unwrap();
    close(two[1].velocity, 0.4, 1e-12);
    let float = gauging::read(
        "g",
        "distance ft,depth ft,surface ft/s\n0,0,0\n3,1.5,2\n6,0,0\n",
    )
    .unwrap();
    close(float[1].velocity, 0.85 * 2.0 * 0.3048, 1e-12);
    close(float[1].distance, 0.9144, 1e-12);
}

#[test]
fn bad_gaugings_are_refused() {
    assert!(gauging::read("g", "").is_err());
    assert!(gauging::read("g", "x m,y m,z m/s\n").is_err());
    assert!(gauging::read("g", "distance m,depth m,velocity m/s\n0,0\n").is_err());
    assert!(gauging::read("g", "distance m,depth m,velocity m/s\n0,a,0\n").is_err());
    assert!(gauging::read("g", "distance m,depth m,velocity m/s\n1,0,0\n0,0,0\n").is_err());
    assert!(gauging::read("g", "distance m,depth m,velocity m/s\n0,-1,0\n").is_err());
    assert!(gauging::read("g", "distance furlong,depth m,velocity m/s\n0,0,0\n").is_err());
    assert!(gauging::mid_section(&[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0)]).is_err());
    assert!(gauging::mid_section(&[v(0.0, 0.0, 0.0), v(1.0, 0.3, 0.0), v(2.0, 0.0, 0.0)]).is_err());
}

#[test]
fn gauge_command_on_the_example() {
    let (code, out) = run(&["gauge", &example("cleave-end-gauging.csv")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("mean velocity"), "{out}");
    assert!(!out.contains("note"), "{out}");
}

#[test]
fn gauge_command_asks_for_more_verticals() {
    let path = common::temp("sparse-gauging.csv");
    std::fs::write(
        &path,
        "distance m,depth m,velocity m/s\n0,0,0\n1,0.5,0.4\n2,0.5,0.4\n3,0,0\n",
    )
    .unwrap();
    let (code, out) = run(&["gauge", &path.display().to_string()]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("add verticals"), "{out}");
}
