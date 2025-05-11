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
    assert!(out.trim_end().ends_with("warnings"), "{out}");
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
