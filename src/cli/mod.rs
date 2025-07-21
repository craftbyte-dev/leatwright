//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

mod hydraulics;
mod milling;
mod mills;
mod wheels;

use std::io::Write;

use hydraulics::*;
use milling::*;
use mills::*;
use wheels::*;

use clap::{Parser, Subcommand};

use crate::channel::{self, Section};
use crate::date::MONTHS;
use crate::error::{Error, Result};
use crate::gear::{self, Train};
use crate::hydrology::Series;
use crate::licence::Licence;
use crate::machine::Machine;
use crate::overshot::{Overshot, Performance};
use crate::screen::{self, Bar, Screen};
use crate::screw::{self as archimedes, Screw, ScrewSite};
use crate::sluice::Gate;
use crate::table::{self, Table};
use crate::units::{self, Dimension, System};
use crate::weir::Weir;
use crate::wheel::Kind;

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
    /// Report in metric units even when a mill file asks for imperial
    #[arg(long, global = true, conflicts_with = "imperial")]
    metric: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Convert a quantity into another unit, as in: convert "14 ft 6 in" m; or into every
    /// unit of its kind with: convert "14 ft 6 in" all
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
    /// The flow under a sluice gate, the opening for a flow, and the effort to lift it
    Sluice(SluiceArgs),
    /// What a daily flow record says: duration curve, monthly flows, and what a licence leaves
    Flows(FlowsArgs),
    /// Head lost through a trash rack or fish screen, or the screen a protection class needs
    Screen(ScreenArgs),
    /// What a wheel makes from a flow: power, torque, efficiency, and the speed it does best at
    Wheel(WheelArgs),
    /// How the buckets hold their water on the way down, and where they spill
    Buckets(BucketsArgs),
    /// An Archimedes screw for a fall: its size, length, speed and power
    Screw(ScrewArgs),
    /// Size every kind of wheel and a screw for a site's head and flow, and compare them
    Compare {
        /// Fall from head water to tail water
        #[arg(long)]
        head: String,
        /// The flow the site can count on
        #[arg(long)]
        flow: String,
        /// Draw each kind's power as a bar chart into this SVG file
        #[arg(long)]
        svg: Option<std::path::PathBuf>,
    },
    /// A corn mill train: shaft speeds, hunting teeth, and the load on the cogs
    Gears(GearsArgs),
    /// Search tooth counts for a hunting train that brings the stones to speed
    Train(TrainArgs),
    /// Size the wheelshaft for the wheel, its water and the pit wheel, and its gudgeon losses
    Shaft(ShaftArgs),
    /// A pair of millstones: weight, speed, what it can grind and the power it takes
    Stones(StonesArgs),
    /// What the stones make in a day with the power the wheel gives them
    Grind(GrindArgs),
    /// A millstone's dress: furrows, the share of face they take and the scissor angle
    Dress(DressArgs),
    /// Everything about a mill described in its file
    Info {
        /// The mill file
        file: std::path::PathBuf,
        /// Print the figures as JSON, in SI units
        #[arg(long)]
        json: bool,
    },
    /// The leat of a mill file: each reach at a flow, the backwater from the pentrough, the
    /// capacity from the river
    Leat(LeatArgs),
    /// The millpond of a mill file: storage at each level and what a day's work may draw
    Pond {
        /// The mill file
        file: std::path::PathBuf,
        /// Silt laid down each year, to see the pond after --years of it
        #[arg(long)]
        silt: Option<String>,
        /// Years of silting
        #[arg(long, default_value_t = 20.0)]
        years: f64,
    },
    /// A day at the mill: the pond drawn down by the wheel and filled by the stream
    Day(DayArgs),
    /// Fit a river rating to gaugings: a CSV of level and flow with units in the heading
    Rating {
        /// The gaugings file
        file: std::path::PathBuf,
    },
    /// What the river's tail water does to the wheel through the year
    Tail {
        /// The mill file
        file: std::path::PathBuf,
    },
    /// The mill worked through its flow record: days at full work, short and standing, month by month
    Year(YearArgs),
    /// The mill making electricity: a year round the clock through a generator
    Generate(GenerateArgs),
    /// Reduce a level book by rise and fall, close it on a known level and find a fall
    Survey(SurveyArgs),
    /// Check a mill against the rules of the trade; exits 3 when anything is found
    Check {
        /// The mill file
        file: std::path::PathBuf,
        /// Print the findings as JSON
        #[arg(long)]
        json: bool,
        /// Only the findings for this part: wheel, gearing, stones, shaft, leat, licence,
        /// screen, pond, tail, intake or record
        #[arg(long)]
        only: Option<String>,
    },
    /// A written report on a mill, in Markdown
    Report {
        /// The mill file
        file: std::path::PathBuf,
        /// Write the report here rather than to the output
        #[arg(long)]
        output: Option<std::path::PathBuf>,
        /// Draw the mill into this directory and show the drawings in the report
        #[arg(long)]
        drawings: Option<std::path::PathBuf>,
        /// Add a first estimate, and a year's generation and payback with a generator this size
        #[arg(long)]
        generator: Option<String>,
    },
    /// Notes on the trade and the methods behind the figures; with no topic, the list
    Explain {
        /// The topic
        topic: Option<String>,
    },
    /// Write a first mill file for a site's head and flow
    New {
        /// The mill's name
        #[arg(long)]
        name: String,
        /// Fall from head water to tail water
        #[arg(long)]
        head: String,
        /// The flow the site can count on
        #[arg(long)]
        flow: String,
        /// The kind of wheel; the one that makes most when left out
        #[arg(long)]
        kind: Option<String>,
        /// Write the file here; an existing file is left alone
        #[arg(long)]
        output: Option<std::path::PathBuf>,
        /// Add a pond that feeds the wheel for this many hours with nothing coming in
        #[arg(long)]
        pond: Option<f64>,
    },
    /// Work out a stream's flow from a current meter or float gauging
    Gauge {
        /// The gauging: distance, depth and velocity at each vertical, units in the heading
        file: std::path::PathBuf,
    },
    /// The wheel across a range of speeds, to see how flat the top of its curve is
    Sweep(SweepArgs),
    /// How the wheel's power is shared between the gearing, the other machines and the stones
    Budget {
        /// The mill file
        file: std::path::PathBuf,
    },
    /// A bill of materials for building a bucket wheel
    Materials(MaterialsArgs),
    /// The catalogues: linings, materials, shafts, stones, products, screens, kinds or machines
    List {
        /// Which catalogue; all of their names when left out
        what: Option<String>,
    },
    /// A worked example of every command, to copy and change
    Examples,
    /// A first estimate of what a restoration costs, and its payback with a generator
    Cost {
        /// The mill file
        file: std::path::PathBuf,
        /// Add a generator of this rating and reckon the payback from a year's generation
        #[arg(long)]
        generator: Option<String>,
    },
    /// The head gate's opening at a range of river levels, to send the wheel's flow down the leat
    Intake {
        /// The mill file
        file: std::path::PathBuf,
        /// The lowest and highest river levels, as FROM,TO
        #[arg(long)]
        levels: Option<String>,
    },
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

#[derive(clap::Args, Debug, Clone, Default)]
pub struct LicenceArgs {
    /// Flow left in the river before any is taken
    #[arg(long)]
    pub hands_off: Option<String>,
    /// Share of the flow above the hands off flow that may be taken
    #[arg(long, default_value_t = 0.5)]
    pub share: f64,
    /// The most the leat may draw
    #[arg(long)]
    pub max_rate: Option<String>,
    /// The most that may be taken in a water year, October to September
    #[arg(long)]
    pub annual: Option<String>,
}

impl LicenceArgs {
    /// The licence these options give, if a hands off flow and a rate were given.
    pub fn licence(&self) -> Result<Option<Licence>> {
        match (&self.hands_off, &self.max_rate) {
            (None, None) => Ok(None),
            (Some(h), Some(m)) => {
                let annual = match &self.annual {
                    Some(v) => Some(units::read_positive(Dimension::Volume, v)?),
                    None => None,
                };
                Ok(Some(Licence::new(
                    units::flow(h)?,
                    self.share,
                    units::flow(m)?,
                    annual,
                )?))
            }
            _ => Err(Error::spec(
                "a licence needs both --hands-off and --max-rate",
            )),
        }
    }
}

/// The measurements of a bucket wheel in its pit.
#[derive(clap::Args, Debug, Clone)]
pub struct WheelShape {
    /// Outside diameter of the wheel
    #[arg(long)]
    pub diameter: String,
    /// Width between the shrouds
    #[arg(long)]
    pub width: String,
    /// Depth of the shrouds from rim to sole
    #[arg(long, default_value = "0.3 m")]
    pub shroud: String,
    /// Number of buckets
    #[arg(long, default_value_t = 40)]
    pub buckets: usize,
    /// Fall from the pentrough water to the tail water
    #[arg(long)]
    pub head: String,
    /// Height of the bottom of the wheel above the tail water
    #[arg(long, default_value = "0.1 m")]
    pub clearance: String,
    /// Share of the shroud depth each bucket board rises straight from the sole
    #[arg(long, default_value_t = 0.4)]
    pub start: f64,
    /// How far each lip trails its board's root, as a share of the angle between boards
    #[arg(long, default_value_t = 0.8)]
    pub lean: f64,
    /// The kind of wheel: overshot, high-breast, low-breast, undershot or poncelet
    #[arg(long, default_value = "overshot")]
    pub kind: String,
    /// Degrees from the top at which water enters a breast wheel
    #[arg(long)]
    pub entry: Option<f64>,
    /// Gap between the paddle tips and the breast or race floor
    #[arg(long)]
    pub gap: Option<String>,
}

impl WheelShape {
    /// The build these measurements describe.
    pub fn build(&self) -> Result<crate::machine::WheelBuild> {
        let kind = Kind::parse(&self.kind)?;
        let radius = units::read_positive(Dimension::Length, &self.diameter)? / 2.0;
        let mut b = crate::machine::WheelBuild::new(
            kind,
            radius,
            units::read_positive(Dimension::Length, &self.width)?,
            units::read_positive(Dimension::Length, &self.head)?,
        );
        b.depth = units::read_positive(Dimension::Length, &self.shroud)?;
        b.count = self.buckets;
        b.clearance = units::read(Dimension::Length, &self.clearance)?;
        b.entry = self.entry;
        b.gap = self
            .gap
            .as_deref()
            .map(|g| units::read(Dimension::Length, g))
            .transpose()?;
        b.start = self.start;
        b.lean = self.lean;
        Ok(b)
    }

    /// The wheel these measurements describe, of whichever kind was asked for.
    pub fn machine(&self) -> Result<Machine> {
        self.build()?.build()
    }

    /// The overshot wheel these measurements describe, whatever kind was asked for; a
    /// pitchback stays a pitchback.
    pub fn overshot(&self) -> Result<Overshot> {
        let mut b = self.build()?;
        if b.kind != Kind::Pitchback {
            b.kind = Kind::Overshot;
        }
        match b.build()? {
            Machine::Overshot(o) => Ok(o),
            _ => unreachable!("an overshot build makes an overshot wheel"),
        }
    }
}

fn performance_rows(p: &Performance, sys: System) -> Vec<(&'static str, String)> {
    vec![
        ("speed", sys.show(Dimension::Rotation, p.rpm)),
        ("rim speed", sys.show(Dimension::Speed, p.rim_speed)),
        ("jet speed", sys.show(Dimension::Speed, p.jet_speed)),
        (
            "buckets filled",
            format!("{}%", units::fixed(100.0 * p.fill_ratio, 0)),
        ),
        (
            "spilt at entry",
            format!("{}%", units::fixed(100.0 * p.overflow, 1)),
        ),
        (
            "buckets begin to spill",
            p.spill_start.map_or("at entry".to_string(), |a| {
                format!("{} degrees past the top", units::fixed(a.to_degrees(), 0))
            }),
        ),
        (
            "power from the water's weight",
            sys.show(Dimension::Power, p.weight_power),
        ),
        (
            "power from the jet",
            sys.show(Dimension::Power, p.jet_power),
        ),
        ("shaft power", sys.show(Dimension::Power, p.shaft_power)),
        ("torque", sys.show(Dimension::Torque, p.torque)),
        (
            "efficiency",
            format!("{}%", units::fixed(100.0 * p.efficiency, 1)),
        ),
    ]
}

/// The measurements of a pair of millstones.
#[derive(clap::Args, Debug, Clone)]
pub struct PairArgs {
    /// Diameter of the stones
    #[arg(long)]
    pub diameter: String,
    /// The kind of stone: french-burr, composition, peak or cullin
    #[arg(long, default_value = "french-burr")]
    pub kind: String,
    /// Thickness of the runner
    #[arg(long, default_value = "12 in")]
    pub thickness: String,
    /// The speed they turn at; the usual speed for their size when left out
    #[arg(long)]
    pub rpm: Option<String>,
}

impl PairArgs {
    /// The pair and the speed it runs at.
    pub fn pair(&self) -> Result<(crate::stones::Pair, f64)> {
        let pair = crate::stones::Pair::new(
            crate::stones::kind(&self.kind)?,
            units::read_positive(Dimension::Length, &self.diameter)?,
            units::read_positive(Dimension::Length, &self.thickness)?,
        )?;
        let rpm = match &self.rpm {
            Some(n) => units::read_positive(Dimension::Rotation, n)?,
            None => pair.usual_speed(),
        };
        Ok((pair, rpm))
    }
}

/// A worked example of every command, run from the crate's root where the example mills live.
pub const EXAMPLES: [(&str, &str); 39] = [
    ("convert", "convert \"14 ft 6 in\" m"),
    ("show", "--imperial show \"4.42 m\""),
    ("channel", "channel --bottom \"1.2 m\" --banks 1.5 --lining weedy --slope \"1 in 2000\" --flow \"150 l/s\""),
    ("weir", "weir --vnotch 90 --head \"150 mm\""),
    ("sluice", "sluice --width \"0.9 m\" --upstream \"1.1 m\" --flow \"200 l/s\" --weight \"2 cwt\""),
    ("flows", "flows examples/cleave-end-flows.csv --suggest"),
    ("screen", "screen --flow \"150 l/s\" --depth \"0.5 m\""),
    ("wheel", "wheel --diameter \"13 ft\" --width \"4 ft\" --head \"15 ft\" --flow \"150 l/s\""),
    ("buckets", "buckets --diameter \"13 ft\" --width \"4 ft\" --head \"15 ft\" --flow \"150 l/s\" --rpm \"6 rpm\""),
    ("screw", "screw --diameter \"2.4 m\" --head \"2.5 m\" --flow \"1.5 m3/s\""),
    ("compare", "compare --head \"15 ft\" --flow \"150 l/s\""),
    ("gears", "gears --pit 97 --wallower 33 --spur 121 --nut 19 --pitch \"4 in\" --spur-pitch \"3 in\" --rpm \"6 rpm\" --power \"5 kW\""),
    ("train", "train --wheel-rpm \"6 rpm\" --stone-rpm \"125 rpm\" --count 5"),
    ("shaft", "shaft --diameter \"13 ft\" --width \"4 ft\" --head \"15 ft\" --flow \"150 l/s\" --span \"12 ft\" --offset \"4 ft\""),
    ("stones", "stones --diameter \"4 ft\" --thickness \"11 in\""),
    ("grind", "grind --diameter \"4 ft\" --product white-flour --power \"5 kW\" --pairs 2"),
    ("dress", "dress --diameter \"4 ft\""),
    ("info", "info examples/cleave-end.toml"),
    ("leat", "leat examples/cleave-end.toml --profile 40"),
    ("pond", "pond examples/cleave-end.toml"),
    ("day", "day examples/cleave-end.toml --inflow \"60 l/s\""),
    ("rating", "rating examples/cleave-end-gaugings.csv"),
    ("tail", "tail examples/cleave-end.toml"),
    ("year", "year examples/cleave-end.toml --hours 10"),
    ("generate", "generate examples/cleave-end.toml --rated \"3 kW\""),
    ("survey", "survey examples/cleave-end-levels.csv --start \"100 m\" --close \"BM1=100 m\" --fall INTAKE,TAIL"),
    ("check", "check examples/brindle-weir.toml"),
    ("report", "report examples/marrowby.toml"),
    ("explain", "explain hunting"),
    ("new", "new --name \"Lower Mill\" --head \"12 ft\" --flow \"4 cusec\""),
    ("gauge", "gauge examples/cleave-end-gauging.csv"),
    ("sweep", "sweep --diameter \"13 ft\" --width \"4 ft\" --head \"15 ft\" --flow \"150 l/s\" --steps 6"),
    ("budget", "budget examples/cleave-end.toml"),
    ("cost", "cost examples/cleave-end.toml --generator \"3 kW\""),
    ("intake", "intake examples/cleave-end.toml"),
    ("materials", "materials --diameter \"13 ft\" --width \"4 ft\" --head \"15 ft\""),
    ("list", "list kinds"),
    ("examples", "examples"),
    ("help", "help wheel"),
];

/// Split an example into words, honouring double quotes as a shell would.
pub fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            ' ' if !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

/// The names of every command the command line knows.
pub fn command_names() -> Vec<String> {
    use clap::CommandFactory;
    let mut names: Vec<String> = Cli::command()
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .collect();
    names.push("help".into());
    names
}

/// The catalogues the list command prints.
pub const CATALOGUES: [&str; 9] = [
    "linings",
    "materials",
    "shafts",
    "stones",
    "products",
    "screens",
    "kinds",
    "machines",
    "units",
];

fn list_command(what: Option<&str>, sys: System, out: &mut dyn Write) -> Result<u8> {
    let Some(what) = what else {
        write_out(out, &format!("catalogues: {}\n", CATALOGUES.join(", ")))?;
        return Ok(0);
    };
    let mut t;
    match what.trim().to_ascii_lowercase().as_str() {
        "linings" => {
            t = Table::new(&["lining", "Manning n", "scours above", "note"]).text_columns(&[3]);
            for l in channel::LININGS {
                t.row(vec![
                    l.name.into(),
                    units::fixed(l.manning_n, 3),
                    sys.show(Dimension::Speed, l.scour_velocity),
                    l.note.into(),
                ]);
            }
        }
        "materials" => {
            t = Table::new(&["material", "working stress", "note"]).text_columns(&[2]);
            for m in gear::MATERIALS {
                t.row(vec![
                    m.name.into(),
                    sys.show(Dimension::Stress, m.stress),
                    m.note.into(),
                ]);
            }
        }
        "shafts" => {
            t = Table::new(&["material", "bending", "shear", "stiffness"]);
            for m in crate::shaft::SHAFT_MATERIALS {
                t.row(vec![
                    m.name.into(),
                    sys.show(Dimension::Stress, m.bending),
                    sys.show(Dimension::Stress, m.shear),
                    sys.show(Dimension::Stress, m.modulus),
                ]);
            }
        }
        "stones" => {
            t = Table::new(&["stone", "density", "note"]).text_columns(&[2]);
            for k in crate::stones::KINDS {
                t.row(vec![
                    k.name.into(),
                    format!("{} kg/m3", k.density),
                    k.note.into(),
                ]);
            }
        }
        "products" => {
            t = Table::new(&["product", "grain", "bushel", "kept", "energy"]);
            for p in crate::grain::PRODUCTS {
                t.row(vec![
                    p.name.into(),
                    p.grain.into(),
                    sys.show(Dimension::Mass, p.bushel()),
                    format!("{}%", units::fixed(100.0 * p.extraction, 0)),
                    format!("{} kWh a tonne", p.energy),
                ]);
            }
        }
        "screens" => {
            t = Table::new(&["protection", "widest gap", "fastest approach", "note"])
                .text_columns(&[3]);
            for p in screen::PROTECTION {
                t.row(vec![
                    p.name.into(),
                    sys.mark(p.max_gap),
                    sys.show(Dimension::Speed, p.max_approach),
                    p.note.into(),
                ]);
            }
        }
        "kinds" => {
            t = Table::new(&["kind", "heads", "flows", "efficiency"]);
            for k in crate::wheel::KINDS {
                let r = k.range();
                t.row(vec![
                    k.name().into(),
                    format!(
                        "{} to {}",
                        sys.show(Dimension::Length, r.head.0),
                        sys.show(Dimension::Length, r.head.1)
                    ),
                    format!(
                        "{} to {}",
                        sys.show(Dimension::Flow, r.flow.0),
                        sys.show(Dimension::Flow, r.flow.1)
                    ),
                    format!(
                        "{:.0} to {:.0}%",
                        100.0 * r.efficiency.0,
                        100.0 * r.efficiency.1
                    ),
                ]);
            }
        }
        "machines" => {
            t = Table::new(&["machine", "power"]);
            for (n, p) in crate::auxiliary::PRESETS {
                t.row(vec![n.into(), sys.show(Dimension::Power, p)]);
            }
            t.row(vec!["sack-hoist".into(), "from its load and speed".into()]);
        }
        "units" => {
            t = Table::new(&["kind", "unit", "in base units"]).text_columns(&[1]);
            for d in Dimension::ALL {
                for (name, f) in units::units_of(d) {
                    t.row(vec![
                        d.noun()
                            .trim_start_matches("a ")
                            .trim_start_matches("an ")
                            .into(),
                        name.into(),
                        format!("{} {}", tidy(f), d.base()),
                    ]);
                }
            }
        }
        other => {
            return Err(Error::spec(format!(
                "no catalogue called {other:?}; the catalogues are {}",
                CATALOGUES.join(", ")
            )));
        }
    }
    write_out(out, &t.render())?;
    Ok(0)
}

/// A count with its noun, plural unless there is exactly one.
pub(crate) fn counted(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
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
    // a mill file's own units apply unless a flag says otherwise
    let chosen = (cli.imperial || cli.metric).then_some(sys);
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
        Command::Sluice(a) => sluice_command(&a, sys, out),
        Command::Flows(a) => flows_command(&a, sys, out),
        Command::Screen(a) => screen_command(&a, sys, out),
        Command::Wheel(a) => wheel_command(&a, sys, out),
        Command::Buckets(a) => buckets_command(&a, sys, out),
        Command::Screw(a) => screw_command(&a, sys, out),
        Command::Compare { head, flow, svg } => {
            compare_command(&head, &flow, svg.as_deref(), sys, out)
        }
        Command::Gears(a) => gears_command(&a, sys, out),
        Command::Train(a) => train_command(&a, sys, out),
        Command::Shaft(a) => shaft_command(&a, sys, out),
        Command::Stones(a) => stones_command(&a, sys, out),
        Command::Grind(a) => grind_command(&a, sys, out),
        Command::Dress(a) => dress_command(&a, sys, out),
        Command::Info { file, json: true } => {
            let mill = crate::mill::Mill::read(&file)?;
            write_out(
                out,
                &crate::summary::to_json(&crate::summary::summarise(&mill)?)?,
            )?;
            Ok(0)
        }
        Command::Info { file, json: false } => info_command(&file, chosen, out),
        Command::Leat(a) => leat_command(&a, chosen, out),
        Command::Pond { file, silt, years } => {
            pond_command(&file, silt.as_deref(), years, chosen, out)
        }
        Command::Day(a) => day_command(&a, chosen, out),
        Command::Rating { file } => rating_command(&file, sys, out),
        Command::Tail { file } => tail_command(&file, chosen, out),
        Command::Year(a) => year_command(&a, chosen, out),
        Command::Generate(a) => generate_command(&a, chosen, out),
        Command::Survey(a) => survey_command(&a, sys, out),
        Command::Check {
            file,
            json: true,
            only,
        } => {
            let mill = crate::mill::Mill::read(&file)?;
            let f: Vec<_> = crate::summary::findings(&mill)?
                .into_iter()
                .filter(|f| {
                    only.as_deref()
                        .is_none_or(|o| f.part.eq_ignore_ascii_case(o))
                })
                .collect();
            write_out(out, &crate::summary::to_json(&f)?)?;
            Ok(if f.is_empty() { 0 } else { 3 })
        }
        Command::Check {
            file,
            json: false,
            only,
        } => check_command(&file, only.as_deref(), out),
        Command::Report {
            file,
            output,
            drawings,
            generator,
        } => report_command(
            &file,
            output.as_deref(),
            drawings.as_deref(),
            generator.as_deref(),
            chosen,
            out,
        ),
        Command::Explain { topic } => explain_command(topic.as_deref(), out),
        Command::New {
            name,
            head,
            flow,
            kind,
            output,
            pond,
        } => new_command(
            &name,
            &head,
            &flow,
            kind.as_deref(),
            pond,
            output.as_deref(),
            out,
        ),
        Command::Gauge { file } => gauge_command(&file, sys, out),
        Command::Sweep(a) => sweep_command(&a, sys, out),
        Command::Budget { file } => budget_command(&file, chosen, out),
        Command::Materials(a) => materials_command(&a, sys, out),
        Command::List { what } => list_command(what.as_deref(), sys, out),
        Command::Examples => {
            let mut t = Table::new(&["command", "example"]).text_columns(&[1]);
            for (name, example) in EXAMPLES {
                t.row(vec![name.to_string(), format!("leatwright {example}")]);
            }
            write_out(out, &t.render())?;
            Ok(0)
        }
        Command::Cost { file, generator } => cost_command(&file, generator.as_deref(), out),
        Command::Intake { file, levels } => intake_command(&file, levels.as_deref(), chosen, out),
        Command::Convert { quantity, unit } if unit == "all" => {
            let d = units::Dimension::ALL
                .into_iter()
                .find(|&d| units::read(d, &quantity).is_ok())
                .ok_or_else(|| units::convert(&quantity, "m").unwrap_err())?;
            let base = units::read(d, &quantity)?;
            let mut t = Table::new(&["unit", d.noun()]).text_columns(&[]);
            for (name, f) in units::units_of(d) {
                t.row(vec![name.into(), tidy(base / f)]);
            }
            write_out(out, &t.render())?;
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
