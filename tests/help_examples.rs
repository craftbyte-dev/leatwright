//! Every command has an example, and every example works.
mod common;

use leatwright::cli::{self, EXAMPLES};

fn run_line(line: &str) -> (u8, String) {
    let words = cli::words(line);
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    common::run(&refs)
}

#[test]
fn every_command_has_an_example() {
    let names: Vec<&str> = EXAMPLES.iter().map(|e| e.0).collect();
    for c in cli::command_names() {
        assert!(names.contains(&c.as_str()), "{c} has no example");
    }
    for n in &names {
        assert!(
            cli::command_names().iter().any(|c| c == n),
            "{n} is not a command"
        );
    }
}

#[test]
fn every_example_runs_from_the_crate_root() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
    for (name, line) in EXAMPLES {
        assert!(
            line.starts_with(name) || line.contains(&format!(" {name} ")),
            "{name}: {line}"
        );
        let (code, out) = run_line(line);
        assert!(code == 0 || code == 3, "{name}: exit {code}\n{out}");
        assert!(!out.trim().is_empty(), "{name} printed nothing");
    }
}

#[test]
fn words_honour_quotes() {
    assert_eq!(
        cli::words("convert \"14 ft 6 in\" m"),
        vec!["convert", "14 ft 6 in", "m"]
    );
    assert_eq!(cli::words("  a  \"\"  b "), vec!["a", "", "b"]);
}

#[test]
fn the_examples_command_lists_them_all() {
    let (code, out) = common::run(&["examples"]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), EXAMPLES.len() + 1);
}
