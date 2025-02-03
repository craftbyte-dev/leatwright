use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut out = std::io::stdout().lock();
    match leatwright::cli::run(&args, &mut out) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("leatwright: {e}");
            ExitCode::from(2)
        }
    }
}
