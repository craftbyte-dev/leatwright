//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

use clap::{Parser, Subcommand};

use crate::channel::{self, Section};
use crate::error::{Error, Result};
use crate::table;
use crate::units::{self, Dimension, System};
use crate::weir::Weir;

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
    /// The flow a leat, launder or culvert carries, or the depth it runs at for a flow
    Channel(ChannelArgs),
    /// The flow over a gauging or head weir for a head, or the head for a flow
    Weir(WeirArgs),
    /// Print a quantity the way a report in the chosen units would, as in: show "4.42 m"
    Show {
        /// The quantity with its unit
        quantity: String,
    },
}

/// The shape of a channel, given by whichever of its measurements fits.
#[derive(clap::Args, Debug, Clone, Default)]
pub struct SectionArgs {
    /// Width of a rectangular channel or launder
    #[arg(long)]
    pub width: Option<String>,
    /// Bed width of a trapezoidal leat (use with --banks)
    #[arg(long)]
    pub bottom: Option<String>,
    /// Side slope of the banks, horizontal to 1 vertical
    #[arg(long)]
    pub banks: Option<f64>,
    /// Bore of a culvert or pipe
    #[arg(long)]
    pub bore: Option<String>,
}

impl SectionArgs {
    /// The section these options describe; exactly one shape must be given.
    pub fn section(&self) -> Result<Section> {
        match (&self.width, &self.bottom, &self.bore) {
            (Some(w), None, None) => Section::rectangle(units::length(w)?),
            (None, Some(b), None) => {
                Section::trapezoid(units::length(b)?, self.banks.unwrap_or(1.0))
            }
            (None, None, Some(d)) => Section::circle(units::length(d)?),
            (None, None, None) => Err(Error::spec(
                "give the channel's shape: --width, --bottom with --banks, or --bore",
            )),
            _ => Err(Error::spec(
                "give only one shape: --width, --bottom or --bore",
            )),
        }
    }
}

#[derive(clap::Args, Debug)]
pub struct ChannelArgs {
    #[command(flatten)]
    pub shape: SectionArgs,
    /// What the channel is lined with (see the list in the error for a wrong name), or n=0.03
    #[arg(long, default_value = "earth")]
    pub lining: String,
    /// Bed slope: 1 in 1500, 1:1500, 0.07% or 0.0007
    #[arg(long)]
    pub slope: String,
    /// The flow to find the depth for
    #[arg(long)]
    pub flow: Option<String>,
    /// The depth to find the flow for
    #[arg(long)]
    pub depth: Option<String>,
}

fn channel_command(a: &ChannelArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let section = a.shape.section()?;
    let lining = channel::lining(&a.lining)?;
    let slope = units::slope(&a.slope)?;
    let n = lining.manning_n;
    let (q, y) = match (&a.flow, &a.depth) {
        (Some(q), None) => {
            let q = units::flow(q)?;
            (q, channel::normal_depth(&section, q, n, slope)?)
        }
        (None, Some(y)) => {
            let y = units::read_positive(Dimension::Length, y)?;
            if y > section.max_depth() {
                return Err(Error::range("that depth is over the crown of the culvert"));
            }
            (channel::manning_flow(&section, y, n, slope), y)
        }
        _ => return Err(Error::spec("give either --flow or --depth")),
    };
    let st = channel::state(&section, q, y)?;
    let yc = channel::critical_depth(&section, q)?;
    let text = table::pairs(&[
        ("section", section.describe()),
        ("lining", format!("{} (n = {})", lining.name, n)),
        ("slope", format!("1 in {:.0}", 1.0 / slope)),
        ("flow", sys.show(Dimension::Flow, q)),
        ("normal depth", sys.show(Dimension::Length, y)),
        ("critical depth", sys.show(Dimension::Length, yc)),
        ("wetted area", sys.show(Dimension::Area, st.area)),
        ("mean velocity", sys.show(Dimension::Speed, st.velocity)),
        ("Froude number", units::fixed(st.froude, 2)),
        ("regime", st.regime.word().to_string()),
        (
            "specific energy",
            sys.show(Dimension::Length, st.specific_energy),
        ),
    ]);
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct WeirArgs {
    /// A thin rectangular plate this wide (use with --crest, and --channel if contracted)
    #[arg(long)]
    pub plate: Option<String>,
    /// Width of the approach channel; the plate's width when left out
    #[arg(long)]
    pub channel: Option<String>,
    /// Height of the plate's crest above the approach bed
    #[arg(long)]
    pub crest: Option<String>,
    /// A thin plate V notch with this included angle in degrees
    #[arg(long)]
    pub vnotch: Option<f64>,
    /// A broad crested weir this wide
    #[arg(long)]
    pub broad: Option<String>,
    /// The broad crest's discharge coefficient
    #[arg(long, default_value_t = 0.9)]
    pub cd: f64,
    /// The head over the crest, to find the flow for
    #[arg(long)]
    pub head: Option<String>,
    /// The flow, to find the head for
    #[arg(long)]
    pub flow: Option<String>,
    /// Tail water above the crest, for a drowned weir
    #[arg(long)]
    pub tail: Option<String>,
}

impl WeirArgs {
    /// The weir these options describe.
    pub fn weir(&self) -> Result<Weir> {
        match (&self.plate, self.vnotch, &self.broad) {
            (Some(p), None, None) => {
                let width = units::length(p)?;
                let channel = match &self.channel {
                    Some(c) => units::length(c)?,
                    None => width,
                };
                let crest = self.crest.as_deref().ok_or_else(|| {
                    Error::spec("a thin plate needs --crest, its height above the approach bed")
                })?;
                Weir::rectangular(width, channel, units::length(crest)?)
            }
            (None, Some(angle), None) => Weir::v_notch(angle),
            (None, None, Some(b)) => Weir::broad_crested(units::length(b)?, self.cd),
            (None, None, None) => Err(Error::spec("give the weir: --plate, --vnotch or --broad")),
            _ => Err(Error::spec(
                "give only one weir: --plate, --vnotch or --broad",
            )),
        }
    }
}

fn weir_command(a: &WeirArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let weir = a.weir()?;
    let tail = match &a.tail {
        Some(t) => units::read(Dimension::Length, t)?,
        None => 0.0,
    };
    let (h, q) = match (&a.head, &a.flow) {
        (Some(h), None) => {
            let h = units::read_positive(Dimension::Length, h)?;
            if tail >= h {
                return Err(Error::range(
                    "the tail stands as high as the head: nothing flows",
                ));
            }
            (h, weir.drowned_flow(h, tail))
        }
        (None, Some(q)) => {
            let q = units::flow(q)?;
            (weir.drowned_head(q, tail)?, q)
        }
        _ => return Err(Error::spec("give either --head or --flow")),
    };
    let free = weir.flow(h);
    let mut rows = vec![
        ("weir", weir.describe()),
        ("head over crest", sys.show(Dimension::Length, h)),
        ("flow", sys.show(Dimension::Flow, q)),
    ];
    if tail > 0.0 {
        rows.push(("tail over crest", sys.show(Dimension::Length, tail)));
        rows.push(("free flow at that head", sys.show(Dimension::Flow, free)));
        rows.push((
            "drowning cuts it by",
            format!("{}%", units::fixed(100.0 * (1.0 - q / free), 1)),
        ));
    }
    let mut text = table::pairs(&rows);
    if let Some(note) = weir.limits(h) {
        text.push_str(&format!("note: {note}\n"));
    }
    write_out(out, &text)?;
    Ok(0)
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
        Command::Channel(a) => channel_command(&a, sys, out),
        Command::Weir(a) => weir_command(&a, sys, out),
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
