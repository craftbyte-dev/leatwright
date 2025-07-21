mod common;

use common::{example, run};
use leatwright::check::{self, Severity};
use leatwright::mill::Mill;
use leatwright::site::Site;
use leatwright::wheel::Kind;
use std::path::Path;

fn mill(text: &str) -> Mill {
    Mill::from_site(&Site::parse("t.toml", text, Path::new(".")).unwrap()).unwrap()
}

const SOUND: &str = r#"
name = "Sound Mill"
[wheel]
diameter = "13 ft"
width = "4 ft"
head = "15 ft"
flow = "120 l/s"
"#;

#[test]
fn rim_speeds_by_kind() {
    assert_eq!(check::rim_speeds(Kind::Overshot), (0.8, 2.2));
    let (lo, hi) = check::rim_speeds(Kind::Poncelet);
    assert!(lo < hi);
}

#[test]
fn a_sound_overshot_has_little_to_say() {
    let f = check::check(&mill(SOUND)).unwrap();
    assert!(f.iter().all(|x| x.severity == Severity::Warning), "{f:?}");
}

#[test]
fn a_racing_overfull_wheel_is_found_out() {
    let text = SOUND.replace("120 l/s", "400 l/s") + "rpm = \"14 rpm\"\n";
    let f = check::check(&mill(&text)).unwrap();
    assert!(f.iter().any(|x| x.message.contains("rim runs at")), "{f:?}");
    // turning that fast tips the water out before the axle's level
    assert!(
        f.iter().any(|x| x.message.contains("begin to spill")),
        "{f:?}"
    );
    assert!(
        f.iter().any(|x| x.message.contains("an overshot wheel")),
        "{f:?}"
    );
}

#[test]
fn a_crawling_wheel_spilling_at_entry_is_a_fault() {
    let text = SOUND.replace("120 l/s", "500 l/s") + "rpm = \"2 rpm\"\n";
    let f = check::check(&mill(&text)).unwrap();
    assert_eq!(f[0].severity, Severity::Fault, "{f:?}");
    assert!(
        f.iter().any(|x| x.message.contains("spills at entry")),
        "{f:?}"
    );
}

#[test]
fn findings_come_worst_first() {
    let text = SOUND.replace("120 l/s", "500 l/s") + "rpm = \"2 rpm\"\n";
    let f = check::check(&mill(&text)).unwrap();
    for w in f.windows(2) {
        assert!(w[0].severity >= w[1].severity);
    }
    assert_eq!(Severity::Fault.word(), "fault");
}

#[test]
fn check_command_counts_and_exits_three() {
    let path = common::temp("check.toml");
    std::fs::write(
        &path,
        SOUND.replace("120 l/s", "500 l/s") + "rpm = \"2 rpm\"\n",
    )
    .unwrap();
    let (code, out) = run(&["check", &path.display().to_string()]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("fault: wheel:"), "{out}");
    let last = out.trim_end().lines().last().unwrap();
    assert!(
        last.ends_with("warning") || last.ends_with("warnings"),
        "{out}"
    );
    assert!(
        last.contains("1 fault,") || last.contains("faults,"),
        "{out}"
    );
    let (code, out) = run(&["check", &example("marrowby.toml")]);
    assert!(code == 0 || code == 3, "{out}");
    assert!(out.contains("Marrowby Mill:"), "{out}");
}

#[test]
fn articles_by_first_letter() {
    assert_eq!(check::article("overshot"), "an");
    assert_eq!(check::article("poncelet"), "a");
}

const GEARED: &str = r#"
name = "Geared Mill"
[wheel]
diameter = "13 ft"
width = "4 ft"
head = "15 ft"
flow = "120 l/s"
[gearing]
pit = 96
wallower = 32
spur = 120
nuts = [20]
pitch = "4 in"
face = "6 in"
[shaft]
span = "12 ft"
offset = "4 ft"
diameter = "8 in"
[[stones]]
name = "spout pair"
diameter = "4 ft"
"#;

#[test]
fn gearing_that_does_not_hunt_is_named() {
    let f = check::check(&mill(GEARED)).unwrap();
    let hunting: Vec<_> = f
        .iter()
        .filter(|x| x.part == "gearing" && x.message.contains("do not hunt"))
        .collect();
    assert_eq!(hunting.len(), 2, "{f:?}");
    assert!(hunting[0].message.contains("pit wheel of 96"), "{f:?}");
}

#[test]
fn a_thin_oak_shaft_is_a_fault() {
    let f = check::check(&mill(GEARED)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "shaft" && x.severity == Severity::Fault),
        "{f:?}"
    );
}

#[test]
fn stones_driven_too_fast_are_warned_of() {
    // a big pit wheel on a small wallower and a big spur wheel drive the stones far too fast
    let text = GEARED
        .replace("pit = 96", "pit = 121")
        .replace("wallower = 32", "wallower = 25")
        .replace("spur = 120", "spur = 151")
        .replace("nuts = [20]", "nuts = [16]");
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "stones" && x.message.contains("skirt")),
        "{f:?}"
    );
}

#[test]
fn overloaded_cogs_are_a_fault() {
    let text = GEARED
        .replace("pitch = \"4 in\"", "pitch = \"1.5 in\"")
        .replace("face = \"6 in\"", "face = \"2 in\"");
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter().any(|x| x.part == "gearing"
            && x.severity == Severity::Fault
            && x.message.contains("working stress")),
        "{f:?}"
    );
}

#[test]
fn many_stones_on_a_small_wheel_are_starved() {
    let mut text = GEARED
        .replace("nuts = [20]", "nuts = [21, 21, 21, 21, 21, 21]")
        .replace("120 l/s", "40 l/s");
    for i in 0..5 {
        text.push_str(&format!(
            "[[stones]]\nname = \"pair {i}\"\ndiameter = \"4 ft 6 in\"\n"
        ));
    }
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "stones" && x.message.contains("too little power")),
        "{f:?}"
    );
}

#[test]
fn a_long_slender_iron_shaft_sags() {
    let text = GEARED
        .replace("span = \"12 ft\"", "span = \"30 ft\"\nmaterial = \"steel\"")
        .replace("offset = \"4 ft\"", "offset = \"15 ft\"")
        .replace("diameter = \"8 in\"", "diameter = \"7 in\"");
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "shaft" && x.message.contains("sags")),
        "{f:?}"
    );
}

#[test]
fn the_example_mills_check_without_faults() {
    for name in ["cleave-end.toml", "brindle-weir.toml", "marrowby.toml"] {
        let m = Mill::read(Path::new(&example(name))).unwrap();
        let f = check::check(&m).unwrap();
        assert!(
            f.iter().all(|x| x.severity == Severity::Warning),
            "{name}: {f:?}"
        );
    }
}

#[test]
fn a_wheel_set_beyond_its_licence_and_a_small_pond() {
    let text = format!(
        "{}\n[river]\nhands_off = \"50 l/s\"\nmax_rate = \"80 l/s\"\n[pond]\nfloor = \"10 m\"\ndepth = \"0.8 m\"\narea = \"300 m2\"\nbywash = \"1 m\"\n",
        SOUND
    );
    let f = check::check(&mill(&text)).unwrap();
    assert!(f.iter().any(|x| x.part == "licence"), "{f:?}");
    assert!(
        f.iter()
            .any(|x| x.part == "pond" && x.message.contains("hours")),
        "{f:?}"
    );
}

#[test]
fn a_leat_too_small_for_the_wheel_is_a_fault() {
    let text = format!(
        "{}\n[river]\nintake_level = \"10.30 m\"\n[leat]\nintake_bed = \"10.0 m\"\n[[leat.reach]]\nname = \"narrow\"\nlength = \"300 m\"\nfall = \"0.05 m\"\nwidth = \"0.4 m\"\nlining = \"weedy\"\n",
        SOUND.replace("head = \"15 ft\"", "head_level = \"10.2 m\"")
    ) + "[tail]\nlevel = \"5.6 m\"\n";
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "leat" && x.severity == Severity::Fault),
        "{f:?}"
    );
}

#[test]
fn a_coarse_fast_screen_is_warned_of() {
    let text = format!(
        "{SOUND}\n[screen]\nwidth = \"0.4 m\"\ndepth = \"0.4 m\"\ngap = \"40 mm\"\nprotect = \"adult-fish\"\n"
    );
    let f = check::check(&mill(&text)).unwrap();
    let screens: Vec<_> = f.iter().filter(|x| x.part == "screen").collect();
    assert!(screens.iter().any(|x| x.message.contains("gap")), "{f:?}");
    assert!(
        screens.iter().any(|x| x.message.contains("arrives at")),
        "{f:?}"
    );
}

#[test]
fn a_screen_of_closely_set_flat_bars_costs_head() {
    let text = format!(
        "{SOUND}\n[screen]\nwidth = \"0.5 m\"\ndepth = \"0.3 m\"\ngap = \"3 mm\"\nthickness = \"12 mm\"\nangle = 90.0\nprotect = \"trash\"\n"
    );
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "screen" && x.message.contains("of head")),
        "{f:?}"
    );
}

#[test]
fn the_cleave_end_screen_meets_its_class() {
    let m = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    let (s, class) = m.screen.as_ref().unwrap();
    assert!(s.shortfalls(m.flow, class).is_empty());
    let (code, out) = run(&["--metric", "info", &example("cleave-end.toml")]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("screen: "), "{out}");
    assert!(out.contains("for eels-and-smolts"), "{out}");
}

#[test]
fn a_worn_thin_runner_is_warned_of() {
    let text = std::fs::read_to_string(example("cleave-end.toml"))
        .unwrap()
        .replace("thickness = \"11 in\"", "thickness = \"6.2 in\"")
        .replace(
            "flows = \"cleave-end-flows.csv\"",
            &format!(
                "flows = \"{}\"",
                toml_path(&example("cleave-end-flows.csv"))
            ),
        )
        .replace(
            "gaugings = \"cleave-end-gaugings.csv\"",
            &format!(
                "gaugings = \"{}\"",
                toml_path(&example("cleave-end-gaugings.csv"))
            ),
        );
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "stones" && x.message.contains("worn out in")),
        "{f:?}"
    );
    let sound = Mill::read(Path::new(&example("cleave-end.toml"))).unwrap();
    assert!(check::wear_rules(&sound).unwrap().is_empty());
}

#[test]
fn small_gudgeons_under_a_heavy_wheel_are_warned_of() {
    let text = GEARED.replace(
        "diameter = \"8 in\"",
        "diameter = \"30 in\"\ngudgeon = \"2 in\"\ngudgeon_length = \"3 in\"",
    );
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "shaft" && x.message.contains("gudgeon")),
        "{f:?}"
    );
    let roomy = GEARED.replace(
        "diameter = \"8 in\"",
        "diameter = \"30 in\"\ngudgeon = \"6 in\"\ngudgeon_length = \"8 in\"",
    );
    let f = check::check(&mill(&roomy)).unwrap();
    assert!(!f.iter().any(|x| x.message.contains("gudgeon")), "{f:?}");
}

#[test]
fn bucket_spacing_and_shroud_depth_are_checked() {
    let sparse = SOUND.replace("[wheel]\n", "[wheel]\nbuckets = 16\nshroud = \"6 in\"\n");
    let f = check::bucket_rules(&mill(&sparse));
    assert!(
        f.iter().any(|x| x.message.contains("apart at the rim")),
        "{f:?}"
    );
    assert!(
        f.iter().any(|x| x.message.contains("of its radius")),
        "{f:?}"
    );
    assert!(check::bucket_rules(&mill(SOUND)).is_empty());
}

#[test]
fn fast_wooden_cogs_are_warned_of() {
    let text = GEARED
        .replace("pitch = \"4 in\"", "pitch = \"8 in\"")
        .replace("pit = 96", "pit = 131");
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter().any(|x| x.message.contains("knock and wear")),
        "{f:?}"
    );
}

#[test]
fn a_head_gate_the_river_cannot_feed_is_a_fault() {
    let text = std::fs::read_to_string(example("cleave-end.toml"))
        .unwrap()
        .replace("intake_level = \"100.42 m\"", "intake_level = \"100.20 m\"")
        .replace(
            "flows = \"cleave-end-flows.csv\"",
            &format!(
                "flows = \"{}\"",
                toml_path(&example("cleave-end-flows.csv"))
            ),
        )
        .replace(
            "gaugings = \"cleave-end-gaugings.csv\"",
            &format!(
                "gaugings = \"{}\"",
                toml_path(&example("cleave-end-gaugings.csv"))
            ),
        );
    let f = check::check(&mill(&text)).unwrap();
    assert!(
        f.iter()
            .any(|x| x.part == "intake" && x.severity == Severity::Fault),
        "{f:?}"
    );
}

#[test]
fn check_one_part_at_a_time() {
    let path = common::temp("check-only.toml");
    std::fs::write(
        &path,
        SOUND.replace("120 l/s", "500 l/s") + "rpm = \"2 rpm\"\n",
    )
    .unwrap();
    let p = path.display().to_string();
    let (code, out) = run(&["check", &p, "--only", "wheel"]);
    assert_eq!(code, 3, "{out}");
    assert!(
        out.lines()
            .filter(|l| l.contains(": "))
            .all(|l| l.contains("wheel") || l.ends_with("warnings") || l.ends_with("warning")),
        "{out}"
    );
    let (code, out) = run(&["check", &p, "--only", "pond"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("0 faults, 0 warnings"), "{out}");
    let (code, out) = run(&["check", &p, "--only", "roof"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("the parts are"), "{out}");
    let (code, out) = run(&["check", &p, "--only", "wheel", "--json"]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("\"part\": \"wheel\""), "{out}");
}

/// A path written into a TOML string: Windows backslashes would read as escapes there, and
/// forward slashes serve every system.
fn toml_path(path: &str) -> String {
    path.replace('\\', "/")
}
