//! Every sample in the README is run and its output compared byte for byte.
mod common;

fn samples() -> Vec<(String, String)> {
    let text =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let text = text.replace("\r\n", "\n");
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line != "```" {
            continue;
        }
        let block: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
        if let Some(first) = block.first() {
            if let Some(command) = first.strip_prefix("$ leatwright ") {
                let expected: String = block[1..].iter().flat_map(|l| [*l, "\n"]).collect();
                out.push((command.to_string(), expected));
            }
        }
    }
    out
}

#[test]
fn the_readme_has_samples() {
    assert!(samples().len() >= 5);
}

#[test]
fn every_readme_sample_prints_what_it_shows() {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
    for (command, expected) in samples() {
        let words = leatwright::cli::words(&command);
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let (code, out) = common::run(&refs);
        assert!(code == 0 || code == 3, "{command}: exit {code}\n{out}");
        assert_eq!(out, expected, "the README sample for {command} has drifted");
    }
}

#[test]
fn readme_samples_use_only_real_commands() {
    let names = leatwright::cli::command_names();
    for (command, _) in samples() {
        let first = leatwright::cli::words(&command)
            .into_iter()
            .find(|w| !w.starts_with("--"))
            .unwrap();
        assert!(names.contains(&first), "{command}");
    }
}
