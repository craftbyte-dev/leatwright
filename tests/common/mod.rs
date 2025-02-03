//! Helpers shared by the integration tests.
#![allow(dead_code)]

/// Run the command line with the given words after the program name; returns the exit code
/// (2 for an error, as `main` would) and everything written to the output, with the error
/// message appended when there was one.
pub fn run(words: &[&str]) -> (u8, String) {
    let mut args = vec!["leatwright".to_string()];
    args.extend(words.iter().map(|w| w.to_string()));
    let mut out = Vec::new();
    match leatwright::cli::run(&args, &mut out) {
        Ok(code) => (code, String::from_utf8(out).expect("output is UTF-8")),
        Err(e) => {
            let mut text = String::from_utf8(out).expect("output is UTF-8");
            text.push_str(&e.to_string());
            (2, text)
        }
    }
}

/// Assert two numbers agree within a relative tolerance (or an absolute one near zero).
#[track_caller]
pub fn close(got: f64, want: f64, rel: f64) {
    let scale = want.abs().max(1e-12);
    assert!(
        (got - want).abs() <= rel * scale,
        "got {got}, wanted {want} within {rel}"
    );
}

/// The path of an example file, from the crate root.
pub fn example(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// A path in the system temporary directory, unique to the test that asks for it.
pub fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("leatwright-tests-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir.join(name)
}
