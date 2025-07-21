//! Absurd input must give an answer or a clean refusal: never a panic, never NaN or infinity.
mod common;

use common::{example, run};

fn sane(words: &[&str]) {
    let result = std::panic::catch_unwind(|| run(words));
    let (code, out) = result.unwrap_or_else(|_| panic!("panicked on {words:?}"));
    assert!(matches!(code, 0 | 2 | 3), "{words:?} exited {code}");
    for bad in ["NaN", "inf ", "-inf", "inf\n"] {
        assert!(!out.contains(bad), "{words:?} printed {bad}: {out}");
    }
}

#[test]
fn huge_and_tiny_quantities() {
    sane(&["convert", "1e300 m", "ft"]);
    sane(&["convert", "1e400 m", "ft"]);
    sane(&["show", "-0 m"]);
    sane(&[
        "channel",
        "--width",
        "1 m",
        "--slope",
        "1 in 1000",
        "--flow",
        "1e9 m3/s",
    ]);
    sane(&[
        "channel",
        "--width",
        "1e-9 m",
        "--slope",
        "1 in 1000",
        "--flow",
        "1 m3/s",
    ]);
    sane(&["weir", "--vnotch", "90", "--flow", "1e10 m3/s"]);
    sane(&[
        "weir", "--plate", "1 m", "--crest", "0.5 m", "--head", "1e-12 m",
    ]);
    sane(&[
        "sluice",
        "--width",
        "1 m",
        "--upstream",
        "1e6 m",
        "--opening",
        "0.1 m",
    ]);
}

#[test]
fn wheels_pushed_past_their_limits() {
    let shape = ["--diameter", "13 ft", "--width", "4 ft", "--head", "15 ft"];
    for flow in ["1e-6 m3/s", "50 m3/s"] {
        for rpm in ["0.01 rpm", "200 rpm"] {
            let mut w = vec!["wheel", "--flow", flow, "--rpm", rpm];
            w.extend(shape);
            sane(&w);
        }
    }
    sane(&[
        "wheel",
        "--diameter",
        "1 mm",
        "--width",
        "1 m",
        "--head",
        "1 m",
        "--flow",
        "1 l/s",
    ]);
    sane(&[
        "screw",
        "--diameter",
        "50 m",
        "--head",
        "1 m",
        "--flow",
        "1 m3/s",
    ]);
    sane(&[
        "screw",
        "--diameter",
        "0.1 m",
        "--head",
        "100 m",
        "--flow",
        "100 m3/s",
    ]);
    sane(&["compare", "--head", "1000 m", "--flow", "1e-4 m3/s"]);
    sane(&["compare", "--head", "0.01 m", "--flow", "500 m3/s"]);
}

#[test]
fn gearing_and_stones_at_the_edges() {
    sane(&[
        "gears",
        "--pit",
        "400",
        "--wallower",
        "6",
        "--spur",
        "400",
        "--nut",
        "6",
        "--pitch",
        "1 mm",
        "--rpm",
        "100 rpm",
        "--power",
        "1 MW",
    ]);
    sane(&[
        "train",
        "--wheel-rpm",
        "0.001 rpm",
        "--stone-rpm",
        "1000 rpm",
    ]);
    sane(&["stones", "--diameter", "2.2 m", "--rpm", "1e6 rpm"]);
    sane(&["grind", "--diameter", "4 ft", "--power", "1 W"]);
    sane(&[
        "dress",
        "--diameter",
        "4 ft",
        "--harps",
        "24",
        "--furrows",
        "8",
        "--land",
        "0 mm",
    ]);
}

#[test]
fn mill_commands_with_strange_flows() {
    for flow in ["0.0001 m3/s", "100 m3/s"] {
        sane(&["leat", &example("cleave-end.toml"), "--flow", flow]);
        sane(&["day", &example("cleave-end.toml"), "--inflow", flow]);
    }
    sane(&["day", &example("cleave-end.toml"), "--start", "0 m"]);
    sane(&["day", &example("cleave-end.toml"), "--start", "1000 m"]);
}

#[test]
fn units_refuse_quantities_too_large_to_be_real() {
    let err = leatwright::units::length("1e13 m").unwrap_err();
    assert!(err.to_string().contains("too large"), "{err}");
    assert!(leatwright::units::flow("2e12 m3/s").is_err());
    assert!(leatwright::units::length("1e13 ft 6 in").is_err());
    assert!(leatwright::units::length("1e11 m").is_ok());
}

/// Each example with one quoted quantity at a time turned into something absurd.
fn spoiled_mills() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for name in [
        "cleave-end.toml",
        "brindle-weir.toml",
        "marrowby.toml",
        "wetherhope.toml",
    ] {
        let text = std::fs::read_to_string(example(name)).unwrap();
        let base = example(name);
        // forward slashes, since a Windows backslash would read as an escape in a TOML string
        let dir = std::path::Path::new(&base)
            .parent()
            .unwrap()
            .display()
            .to_string()
            .replace('\\', "/");
        // the flow record's years of days are slow to work and are spoiled elsewhere
        let text: String = text
            .lines()
            .filter(|l| !l.starts_with("flows = "))
            .flat_map(|l| [l, "\n"])
            .collect();
        let text = text.replace("gaugings = \"", &format!("gaugings = \"{dir}/"));
        let quantities: Vec<(usize, usize)> = text
            .match_indices('"')
            .collect::<Vec<_>>()
            .chunks(2)
            .filter(|p| p.len() == 2)
            .map(|p| (p[0].0 + 1, p[1].0))
            .filter(|&(a, b)| text[a..b].starts_with(|c: char| c.is_ascii_digit()))
            .collect();
        for (k, &(a, b)) in quantities.iter().enumerate() {
            let unit = text[a..b].split_once(' ').map_or("", |u| u.1);
            for bad in [format!("0 {unit}"), format!("-3 {unit}"), "7".to_string()] {
                let spoiled = format!("{}{}{}", &text[..a], bad, &text[b..]);
                out.push((format!("{name} quantity {k} as {bad}"), spoiled));
            }
        }
    }
    out
}

#[test]
fn spoiled_mill_files_are_refused_cleanly() {
    let path = common::temp("spoiled.toml");
    let p = path.display().to_string();
    let mut runs = 0;
    for (what, text) in spoiled_mills() {
        std::fs::write(&path, &text).unwrap();
        for cmd in ["check", "info"] {
            let result = std::panic::catch_unwind(|| run(&[cmd, &p]));
            let (code, out) = result.unwrap_or_else(|_| panic!("{cmd} panicked on {what}"));
            assert!(matches!(code, 0 | 2 | 3), "{cmd} on {what}: exit {code}");
            for bad in ["NaN", "inf "] {
                assert!(!out.contains(bad), "{cmd} on {what} printed {bad}: {out}");
            }
            runs += 1;
        }
    }
    assert!(runs > 150, "only {runs} runs");
}

#[test]
fn spoiled_flow_records_are_refused_cleanly() {
    let text = std::fs::read_to_string(example("cleave-end-flows.csv")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let path = common::temp("spoiled-flows.csv");
    let p = path.display().to_string();
    for (k, bad) in [
        "-5",
        "lots",
        "1e400",
        "",
        "2021-13-01,5",
        "2021-10-01,1",
        "NA",
    ]
    .iter()
    .enumerate()
    {
        let mut spoiled: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        let at = 10 + 37 * k;
        spoiled[at] = if bad.contains(',') {
            bad.to_string()
        } else {
            format!("{},{bad}", lines[at].split(',').next().unwrap())
        };
        std::fs::write(&path, spoiled.join("\n")).unwrap();
        sane(&["flows", &p]);
        sane(&["flows", &p, "--fill", "3", "--years", "--months"]);
    }
}
