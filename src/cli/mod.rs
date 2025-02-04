//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

use clap::{Parser, Subcommand};

use crate::error::{Error, Result};
use crate::units;

#[derive(Parser, Debug)]
#[command(
    name = "leatwright",
    version,
    about = "Watermill design and restoration calculations"
)]
struct Cli {
    /// Report in feet, cusecs, horsepower and pounds rather than metric units
    #[arg(long, global = true)]
    imperial: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Convert a quantity into another unit, as in: convert "14 ft 6 in" m
    Convert {
        /// The quantity with its unit
        quantity: String,
        /// The unit to express it in
        unit: String,
    },
    /// Print a quantity the way a report in the chosen units would, as in: show "4.42 m"
    Show {
        /// The quantity with its unit
        quantity: String,
    },
}

/// Write text to the output, turning a closed pipe into an error message.
pub(crate) fn write_out(out: &mut dyn Write, text: &str) -> Result<()> {
    out.write_all(text.as_bytes())
        .map_err(|e| Error::io("the output", e))
}

/// A number with enough figures to be useful and no trailing zeros.
pub(crate) fn tidy(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let digits = (6 - value.abs().log10().floor() as i32).clamp(0, 12) as usize;
    let s = format!("{value:.digits$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    if s == "-0" {
        "0".to_string()
    } else {
        s
    }
}

/// Run the command line given as the program's arguments and return the exit code.
pub fn run(args: &[String], out: &mut dyn Write) -> Result<u8> {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            use clap::error::ErrorKind;
            let text = e.render().to_string();
            return match e.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                    write_out(out, &text)?;
                    Ok(0)
                }
                _ => Err(Error::Parse {
                    what: "the command line",
                    text: text.trim_end().to_string(),
                }),
            };
        }
    };
    let sys = if cli.imperial {
        units::System::Imperial
    } else {
        units::System::Metric
    };
    match cli.command {
        Command::Show { quantity } => {
            let mut text = String::new();
            for d in units::Dimension::ALL {
                if let Ok(v) = units::read(d, &quantity) {
                    text.push_str(&format!("{}: {}", d.noun(), sys.show(d, v)));
                    if d == units::Dimension::Length {
                        text.push_str(&format!(", marked {}", sys.mark(v)));
                    }
                    text.push('\n');
                }
            }
            if text.is_empty() {
                return Err(units::convert(&quantity, "m").unwrap_err());
            }
            write_out(out, &text)?;
            Ok(0)
        }
        Command::Convert { quantity, unit } => {
            let (value, dimension) = units::convert(&quantity, &unit)?;
            write_out(
                out,
                &format!("{} {}    ({})\n", tidy(value), unit, dimension.noun()),
            )?;
            Ok(0)
        }
    }
}
