//! The command line: parse the arguments, run one command, write to the given output.
//!
//! Exit codes: 0 for an answer, 2 for an error, 3 when a check found something to look at.

use std::io::Write;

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
    },
    /// The leat of a mill file: each reach at a flow, the backwater from the pentrough, the
    /// capacity from the river
    Leat(LeatArgs),
    /// The millpond of a mill file: storage at each level and what a day's work may draw
    Pond {
        /// The mill file
        file: std::path::PathBuf,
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
    },
    /// A written report on a mill, in Markdown
    Report {
        /// The mill file
        file: std::path::PathBuf,
        /// Write the report here rather than to the output
        #[arg(long)]
        output: Option<std::path::PathBuf>,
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

#[derive(clap::Args, Debug)]
pub struct SluiceArgs {
    /// Width of the gate between its guides
    #[arg(long)]
    pub width: String,
    /// Depth of water above the gate's sill
    #[arg(long)]
    pub upstream: String,
    /// Depth of the tail water below the gate, from the same sill
    #[arg(long)]
    pub tail: Option<String>,
    /// How far the gate is raised, to find the flow for
    #[arg(long)]
    pub opening: Option<String>,
    /// The flow wanted, to find the opening for
    #[arg(long)]
    pub flow: Option<String>,
    /// Weight of the gate leaf and its rack, for the lifting effort
    #[arg(long)]
    pub weight: Option<String>,
    /// Friction between the leaf and its guides
    #[arg(long, default_value_t = 0.5)]
    pub friction: f64,
    /// Print a setting chart of this many openings instead
    #[arg(long)]
    pub chart: Option<usize>,
}

fn sluice_command(a: &SluiceArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let width = units::read_positive(Dimension::Length, &a.width)?;
    let upstream = units::read_positive(Dimension::Length, &a.upstream)?;
    let tail = match &a.tail {
        Some(t) => units::read(Dimension::Length, t)?.max(0.0),
        None => 0.0,
    };
    if let Some(steps) = a.chart {
        if !(2..=50).contains(&steps) {
            return Err(Error::range("a chart has 2 to 50 openings"));
        }
        let mut t = Table::new(&["opening", "flow", "Cd", "jet"]);
        for i in 1..=steps {
            let opening = upstream * 0.9 * i as f64 / steps as f64;
            let d = Gate::new(width, opening)?.discharge(upstream, tail)?;
            t.row(vec![
                sys.mark(opening),
                sys.show(Dimension::Flow, d.flow),
                units::fixed(d.coefficient, 3),
                if d.drowned { "drowned" } else { "free" }.to_string(),
            ]);
        }
        write_out(out, &t.render())?;
        return Ok(0);
    }
    let gate = match (&a.opening, &a.flow) {
        (Some(o), None) => Gate::new(width, units::read_positive(Dimension::Length, o)?)?,
        (None, Some(q)) => {
            let q = units::flow(q)?;
            Gate::new(width, Gate::opening_for(width, q, upstream, tail)?)?
        }
        _ => {
            return Err(Error::spec(
                "give either --opening or --flow, or ask for a --chart",
            ))
        }
    };
    let d = gate.discharge(upstream, tail)?;
    let mut rows = vec![
        (
            "gate",
            format!(
                "{} wide, raised {}",
                sys.show(Dimension::Length, width),
                sys.mark(gate.opening)
            ),
        ),
        ("flow", sys.show(Dimension::Flow, d.flow)),
        ("coefficient", units::fixed(d.coefficient, 3)),
        (
            "jet",
            if d.drowned {
                "drowned by the tail".to_string()
            } else {
                "free".to_string()
            },
        ),
        (
            "tail it can stand free",
            sys.show(Dimension::Length, d.free_limit),
        ),
        (
            "thrust on the leaf",
            sys.show(Dimension::Force, gate.thrust(upstream, tail)),
        ),
    ];
    if let Some(w) = &a.weight {
        let weight = units::read(Dimension::Mass, w)? * units::G;
        crate::error::not_negative("the friction coefficient", a.friction)?;
        rows.push((
            "force to start it lifting",
            sys.show(
                Dimension::Force,
                gate.lifting_force(upstream, tail, weight, a.friction),
            ),
        ));
    }
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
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

#[derive(clap::Args, Debug)]
pub struct FlowsArgs {
    /// The record: a CSV of date and mean daily flow, the unit in the heading
    pub file: std::path::PathBuf,
    #[command(flatten)]
    pub licence: LicenceArgs,
    /// Work the starting terms a regulator might offer (Q95, half, the mean) through the record
    #[arg(long)]
    pub suggest: bool,
    /// Draw the duration curve into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

fn flows_command(a: &FlowsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let series = Series::read(&a.file)?;
    let sum = series.summary()?;
    let mut text = table::pairs(&[
        (
            "record",
            format!("{} to {}, {} days", series.start, series.end(), sum.days),
        ),
        (
            "missing days",
            format!(
                "{} ({}% gauged)",
                sum.missing,
                units::fixed(100.0 * series.completeness(), 1)
            ),
        ),
        ("mean flow", sys.show(Dimension::Flow, sum.mean)),
        (
            "lowest and highest",
            format!(
                "{} and {}",
                sys.show(Dimension::Flow, sum.min),
                sys.show(Dimension::Flow, sum.max)
            ),
        ),
        (
            "base flow index",
            sum.base_flow_index
                .map_or("too short to tell".to_string(), |b| units::fixed(b, 2)),
        ),
    ]);
    text.push_str("\nflow duration\n");
    let mut t = Table::new(&["exceeded", "flow"]);
    for (p, q) in &sum.duration {
        t.row(vec![format!("Q{p}"), sys.show(Dimension::Flow, *q)]);
    }
    text.push_str(&t.render());
    text.push_str("\nmonthly mean\n");
    let mut t = Table::new(&["month", "flow"]);
    for (m, q) in sum.monthly.iter().enumerate() {
        t.row(vec![
            MONTHS[m].to_string(),
            q.map_or("-".to_string(), |q| sys.show(Dimension::Flow, q)),
        ]);
    }
    text.push_str(&t.render());
    let licence = if a.suggest {
        Some(Licence::suggested(&sum)?)
    } else {
        a.licence.licence()?
    };
    if let Some(path) = &a.svg {
        crate::svg::save(
            path,
            &crate::drawings::duration(&series.known(), licence.as_ref())?,
        )?;
    }
    if let Some(l) = licence {
        let ab = l.apply(&series);
        text.push_str(&format!(
            "\nlicence: leave {}, take {}% above it, at most {}\n",
            sys.show(Dimension::Flow, l.hands_off),
            units::fixed(100.0 * l.share, 0),
            sys.show(Dimension::Flow, l.max_rate)
        ));
        let gauged = sum.days - sum.missing;
        let pct = |n: usize| units::fixed(100.0 * n as f64 / gauged as f64, 1);
        text.push_str(&table::pairs(&[
            (
                "days at the full rate",
                format!("{} ({}%)", ab.full_days, pct(ab.full_days)),
            ),
            (
                "days shut by the hands off flow",
                format!("{} ({}%)", ab.shut_days, pct(ab.shut_days)),
            ),
            ("days shut by the annual cap", ab.capped_days.to_string()),
        ]));
        let mut t = Table::new(&["water year", "taken"]);
        for (y, v) in &ab.yearly {
            t.row(vec![
                format!("{}-{:02}", y - 1, y % 100),
                sys.show(Dimension::Volume, *v),
            ]);
        }
        text.push_str(&t.render());
    }
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct ScreenArgs {
    /// The flow through the screen
    #[arg(long)]
    pub flow: String,
    /// Depth of water at the screen
    #[arg(long)]
    pub depth: String,
    /// Width of the screen across the channel; sized for the protection class when left out
    #[arg(long)]
    pub width: Option<String>,
    /// Clear gap between bars; the protection class's widest when left out
    #[arg(long)]
    pub gap: Option<String>,
    /// Bar thickness
    #[arg(long, default_value = "10 mm")]
    pub thickness: String,
    /// Bar shape: flat, rounded, round or streamlined
    #[arg(long, default_value = "flat")]
    pub bar: String,
    /// Angle of the bars to the horizontal in degrees
    #[arg(long, default_value_t = 60.0)]
    pub angle: f64,
    /// What the screen must keep out: trash, adult-fish, eels-and-smolts or fry
    #[arg(long, default_value = "eels-and-smolts")]
    pub protect: String,
    /// Share of the screen blinded by leaves, for the dirty head loss
    #[arg(long, default_value_t = 0.3)]
    pub blocked: f64,
}

fn screen_command(a: &ScreenArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let q = units::flow(&a.flow)?;
    let depth = units::read_positive(Dimension::Length, &a.depth)?;
    let bar = Bar::parse(&a.bar)?;
    let thickness = units::read_positive(Dimension::Length, &a.thickness)?;
    let class = screen::protection(&a.protect)?;
    let mut s = match &a.width {
        Some(w) => Screen::new(
            units::read_positive(Dimension::Length, w)?,
            depth,
            bar,
            thickness,
            class.max_gap,
            a.angle,
        )?,
        None => Screen::sized_for(q, depth, &class, bar, thickness, a.angle)?,
    };
    if let Some(g) = &a.gap {
        s.gap = units::read_positive(Dimension::Length, g)?;
    }
    let short = s.shortfalls(q, &class);
    let mut text = table::pairs(&[
        ("protecting", format!("{} ({})", class.name, class.note)),
        (
            "screen",
            format!(
                "{} wide, {} deep, bars at {} degrees",
                sys.show(Dimension::Length, s.width),
                sys.show(Dimension::Length, s.depth),
                s.angle
            ),
        ),
        (
            "bars",
            format!(
                "{} {} bars {} thick, {} gap",
                s.bars(),
                a.bar.to_ascii_lowercase(),
                sys.mark(s.thickness),
                sys.mark(s.gap)
            ),
        ),
        (
            "face to keep clean",
            sys.show(Dimension::Area, s.face_area()),
        ),
        (
            "approach velocity",
            sys.show(Dimension::Speed, s.approach_velocity(q)),
        ),
        ("head lost clean", sys.mark(s.head_loss(q, 0.0)?)),
        (
            &format!("head lost {}% blinded", units::fixed(100.0 * a.blocked, 0)),
            sys.mark(s.head_loss(q, a.blocked)?),
        ),
    ]);
    for line in &short {
        text.push_str(&format!("short of {}: {line}\n", class.name));
    }
    write_out(out, &text)?;
    Ok(if short.is_empty() { 0 } else { 3 })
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

    /// The overshot wheel these measurements describe, whatever kind was asked for.
    pub fn overshot(&self) -> Result<Overshot> {
        let mut b = self.build()?;
        b.kind = Kind::Overshot;
        match b.build()? {
            Machine::Overshot(o) => Ok(o),
            _ => unreachable!("an overshot build makes an overshot wheel"),
        }
    }
}

#[derive(clap::Args, Debug)]
pub struct WheelArgs {
    #[command(flatten)]
    pub shape: WheelShape,
    /// The flow onto the wheel
    #[arg(long)]
    pub flow: String,
    /// The speed it turns at; the speed that makes most power when left out
    #[arg(long)]
    pub rpm: Option<String>,
    /// Also print the power from a fifth of the flow to half as much again, at this speed
    #[arg(long)]
    pub curve: bool,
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

fn wheel_command(a: &WheelArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let w = a.shape.machine()?;
    let q = units::flow(&a.flow)?;
    let p = match &a.rpm {
        Some(n) => w.perform(q, units::read_positive(Dimension::Rotation, n)?)?,
        None => w.best_speed(q)?,
    };
    let mut rows = vec![("wheel", w.describe())];
    if let Machine::Overshot(o) = &w {
        rows.push((
            "pentrough over the top",
            sys.show(Dimension::Length, o.jet_head()),
        ));
    }
    rows.push(("flow", sys.show(Dimension::Flow, q)));
    rows.extend(performance_rows(&p, sys));
    let mut text = table::pairs(&rows);
    if a.curve {
        let mut t = Table::new(&["flow", "filled", "power", "efficiency"]);
        for i in 1..=8 {
            let qi = q * (0.2 * i as f64);
            let pi = w.perform(qi, p.rpm)?;
            t.row(vec![
                sys.show(Dimension::Flow, qi),
                format!("{}%", units::fixed(100.0 * pi.fill_ratio, 0)),
                sys.show(Dimension::Power, pi.shaft_power),
                format!("{}%", units::fixed(100.0 * pi.efficiency, 1)),
            ]);
        }
        text.push_str(&format!("\nat {}\n", sys.show(Dimension::Rotation, p.rpm)));
        text.push_str(&t.render());
    }
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct BucketsArgs {
    #[command(flatten)]
    pub shape: WheelShape,
    /// The flow onto the wheel
    #[arg(long)]
    pub flow: String,
    /// The speed it turns at; the speed that makes most power when left out
    #[arg(long)]
    pub rpm: Option<String>,
    /// Degrees between rows of the table
    #[arg(long, default_value_t = 15.0)]
    pub every: f64,
    /// Draw the wheel with its water into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

fn buckets_command(a: &BucketsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let w = a.shape.overshot()?;
    let q = units::flow(&a.flow)?;
    let rpm = match &a.rpm {
        Some(n) => units::read_positive(Dimension::Rotation, n)?,
        None => w.best_speed(q, None)?.rpm,
    };
    if !(1.0..=90.0).contains(&a.every) {
        return Err(Error::range("rows are 1 to 90 degrees apart"));
    }
    let b = &w.buckets;
    let fill = b.fill_area(q, rpm)?;
    let ret = w.retention(q, rpm)?;
    let omega = std::f64::consts::TAU * rpm / 60.0;
    let mut text = table::pairs(&[
        ("speed", sys.show(Dimension::Rotation, rpm)),
        (
            "bucket",
            format!(
                "{} deep, {} between boards at the rim, {} of section",
                sys.mark(b.depth),
                sys.mark(b.pitch() * b.radius),
                sys.show(Dimension::Area, b.area())
            ),
        ),
        (
            "each bucket takes",
            format!(
                "{} ({}% full)",
                sys.show(Dimension::Volume, fill * b.width),
                units::fixed(100.0 * fill / b.area(), 0)
            ),
        ),
        (
            "spilt at entry",
            format!("{}%", units::fixed(100.0 * ret.overflow / fill, 1)),
        ),
        (
            "begins to spill",
            ret.spill_start.map_or("at entry".into(), |s| {
                format!("{} degrees", units::fixed(s.to_degrees(), 0))
            }),
        ),
        (
            "empty by",
            format!("{} degrees", units::fixed(ret.empty.to_degrees(), 0)),
        ),
        (
            "water leaves on average",
            format!(
                "{} below the axle, {} above the tail",
                sys.show(Dimension::Length, -ret.exit_height(b.radius)),
                sys.show(
                    Dimension::Length,
                    ret.exit_height(b.radius) + b.radius + w.clearance
                )
            ),
        ),
    ]);
    let mut t = Table::new(&["degrees", "holds", "of its fill", "could hold"]);
    let mut deg = (w.entry.to_degrees() / a.every).ceil() * a.every;
    while deg < ret.empty.to_degrees() + a.every {
        let theta = deg.to_radians();
        let share = ret.share_at(theta, fill).min(1.0);
        t.row(vec![
            units::fixed(deg, 0),
            sys.show(Dimension::Volume, share * fill * b.width),
            format!("{}%", units::fixed(100.0 * share, 0)),
            sys.show(
                Dimension::Volume,
                b.capacity_spinning(theta, omega) * b.width,
            ),
        ]);
        deg += a.every;
    }
    text.push('\n');
    text.push_str(&t.render());
    if let Some(path) = &a.svg {
        crate::svg::save(path, &crate::drawings::overshot(&w, q, rpm)?)?;
        text.push_str(&format!("drawn in {}\n", path.display()));
    }
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct ScrewArgs {
    /// Outside diameter of the blades
    #[arg(long)]
    pub diameter: String,
    /// Fall from head water to tail water
    #[arg(long)]
    pub head: String,
    /// The flow onto the screw
    #[arg(long)]
    pub flow: String,
    /// Diameter of the core; half the outside diameter when left out
    #[arg(long)]
    pub core: Option<String>,
    /// Pitch of each blade; 1.2 diameters when left out
    #[arg(long)]
    pub pitch: Option<String>,
    /// Number of blades
    #[arg(long, default_value_t = 3)]
    pub blades: usize,
    /// Angle to the horizontal in degrees
    #[arg(long, default_value_t = 22.0)]
    pub incline: f64,
    /// Gap between blade tips and trough
    #[arg(long, default_value = "5 mm")]
    pub gap: String,
    /// Turn at this fixed speed instead of matching the speed to the flow
    #[arg(long)]
    pub rpm: Option<String>,
}

fn screw_command(a: &ScrewArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let d = units::read_positive(Dimension::Length, &a.diameter)?;
    let core = match &a.core {
        Some(c) => units::read_positive(Dimension::Length, c)?,
        None => d / 2.0,
    };
    let pitch = match &a.pitch {
        Some(p) => units::read_positive(Dimension::Length, p)?,
        None => 1.2 * d,
    };
    let screw = Screw::new(d / 2.0, core / 2.0, pitch, a.blades, a.incline.to_radians())?;
    let site = ScrewSite::new(
        screw,
        units::read_positive(Dimension::Length, &a.head)?,
        units::read(Dimension::Length, &a.gap)?,
    )?;
    let q = units::flow(&a.flow)?;
    let top = archimedes::top_speed(d);
    let rpm = match &a.rpm {
        Some(n) => units::read_positive(Dimension::Rotation, n)?,
        None => site.matched_speed(q).clamp(top * 0.05, top),
    };
    let p = site.perform(q, rpm)?;
    let mut rows = vec![
        (
            "screw",
            format!(
                "{} blades {} across on a {} core, pitch {}, at {} degrees",
                a.blades,
                sys.show(Dimension::Length, d),
                sys.show(Dimension::Length, core),
                sys.show(Dimension::Length, pitch),
                a.incline
            ),
        ),
        (
            "length",
            format!(
                "{} ({} turns)",
                sys.show(Dimension::Length, site.length()),
                units::fixed(site.turns(), 1)
            ),
        ),
        (
            "water per turn",
            sys.show(Dimension::Volume, screw.volume_per_turn()),
        ),
        ("top speed", sys.show(Dimension::Rotation, top)),
        (
            "carries at top speed",
            sys.show(Dimension::Flow, site.capacity(top)),
        ),
        (
            "leakage past the blades",
            sys.show(Dimension::Flow, site.leakage()),
        ),
        ("flow", sys.show(Dimension::Flow, q)),
        (
            "speed",
            format!(
                "{}{}",
                sys.show(Dimension::Rotation, rpm),
                if a.rpm.is_none() {
                    ", matched to the flow"
                } else {
                    ""
                }
            ),
        ),
        (
            "buckets filled",
            format!("{}%", units::fixed(100.0 * p.fill_ratio.min(1.0), 0)),
        ),
        ("shaft power", sys.show(Dimension::Power, p.shaft_power)),
        ("torque", sys.show(Dimension::Torque, p.torque)),
        (
            "efficiency",
            format!("{}%", units::fixed(100.0 * p.efficiency, 1)),
        ),
    ];
    if p.overflow > 0.0 {
        rows.push((
            "spilling over the core",
            format!("{}% of the flow", units::fixed(100.0 * p.overflow, 0)),
        ));
    }
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

fn compare_command(head: &str, flow: &str, sys: System, out: &mut dyn Write) -> Result<u8> {
    let h = units::read_positive(Dimension::Length, head)?;
    let q = units::flow(flow)?;
    let mut t = Table::new(&[
        "kind",
        "diameter",
        "width",
        "speed",
        "power",
        "efficiency",
        "note",
    ]);
    for c in crate::sizing::candidates(h, q)? {
        let size = |v: f64| {
            if v > 0.0 {
                sys.show(Dimension::Length, v)
            } else {
                "-".into()
            }
        };
        let note = if c.usual {
            String::new()
        } else {
            "outside its usual range".into()
        };
        match &c.result {
            Ok(p) => t.row(vec![
                c.kind.name().into(),
                size(c.diameter),
                size(c.width),
                sys.show(Dimension::Rotation, p.rpm),
                sys.show(Dimension::Power, p.shaft_power),
                format!("{}%", units::fixed(100.0 * p.efficiency, 0)),
                note,
            ]),
            Err(e) => t.row(vec![
                c.kind.name().into(),
                size(c.diameter),
                size(c.width),
                "-".into(),
                "-".into(),
                "-".into(),
                format!("cannot be built: {e}"),
            ]),
        }
    }
    let mut text = format!(
        "{} falling {}: {} in the water\n\n",
        sys.show(Dimension::Flow, q),
        sys.show(Dimension::Length, h),
        sys.show(Dimension::Power, crate::wheel::water_power(q, h))
    );
    text.push_str(&t.render());
    text.push_str("(for a screw the width column is its length)\n");
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct GearsArgs {
    /// Cogs on the pit wheel
    #[arg(long)]
    pub pit: u32,
    /// Teeth on the wallower
    #[arg(long)]
    pub wallower: u32,
    /// Cogs on the great spur wheel
    #[arg(long)]
    pub spur: u32,
    /// Teeth on the stone nut
    #[arg(long)]
    pub nut: u32,
    /// Circular pitch of the pit wheel and wallower
    #[arg(long)]
    pub pitch: String,
    /// Circular pitch of the spur wheel and stone nut; the same as --pitch when left out
    #[arg(long)]
    pub spur_pitch: Option<String>,
    /// The wheel's speed
    #[arg(long)]
    pub rpm: String,
    /// Power carried, for the load on the teeth
    #[arg(long)]
    pub power: Option<String>,
    /// Face width of the teeth
    #[arg(long, default_value = "6 in")]
    pub face: String,
    /// What the cogs of the pit and spur wheels are made of
    #[arg(long, default_value = "hornbeam")]
    pub cogs: String,
    /// What the wallower and stone nut are made of
    #[arg(long, default_value = "cast-iron")]
    pub pinions: String,
}

fn gears_command(a: &GearsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let pitch = units::read_positive(Dimension::Length, &a.pitch)?;
    let spur_pitch = match &a.spur_pitch {
        Some(p) => units::read_positive(Dimension::Length, p)?,
        None => pitch,
    };
    let train = Train::corn_mill(a.pit, a.wallower, a.spur, a.nut, pitch, spur_pitch)?;
    let rpm = units::read_positive(Dimension::Rotation, &a.rpm)?;
    let mut t = Table::new(&["gear", "teeth", "pitch circle", "turns at", "hunts"]);
    let speeds = train.speeds(rpm);
    // each mesh's driver shares a shaft with the gear driven before it
    for (m, shaft) in train.meshes.iter().zip(&speeds) {
        for (g, n) in [(&m.driver, shaft.rpm), (&m.driven, shaft.rpm * m.step_up())] {
            t.row(vec![
                g.name.clone(),
                g.teeth.to_string(),
                sys.mark(g.pitch_diameter()),
                sys.show(Dimension::Rotation, n),
                if m.hunts() {
                    "yes".into()
                } else {
                    format!("no, repeats every {} turns", m.turns_to_repeat())
                },
            ]);
        }
    }
    let mut text = t.render();
    let stone = speeds.last().expect("a train has shafts").rpm;
    text.push_str(&format!(
        "\nstones turn {} times as fast as the wheel, at {}\n",
        units::fixed(train.step_up(), 2),
        sys.show(Dimension::Rotation, stone)
    ));
    let mut findings = train.not_hunting().len();
    if let Some(p) = &a.power {
        let power = units::read_positive(Dimension::Power, p)?;
        let face = units::read_positive(Dimension::Length, &a.face)?;
        let (cogs, pinions) = (gear::material(&a.cogs)?, gear::material(&a.pinions)?);
        let mut t = Table::new(&["mesh", "pitch line", "force", "cogs used", "pinion used"]);
        // the upright shaft turns at the wallower's speed and carries the spur wheel
        let mut n = rpm;
        for m in &train.meshes {
            let l = m.load(power, n, face)?;
            let (u_cogs, u_pins) = l.usage(&cogs, &pinions);
            if u_cogs > 1.0 || u_pins > 1.0 {
                findings += 1;
            }
            t.row(vec![
                format!("{} to {}", m.driver.name, m.driven.name),
                sys.show(Dimension::Speed, l.speed),
                sys.show(Dimension::Force, l.force),
                format!("{}%", units::fixed(100.0 * u_cogs, 0)),
                format!("{}%", units::fixed(100.0 * u_pins, 0)),
            ]);
            n *= m.step_up();
        }
        text.push_str(&format!(
            "\ncarrying {} on {} teeth, {} cogs into {}\n",
            sys.show(Dimension::Power, power),
            sys.mark(face),
            cogs.name,
            pinions.name
        ));
        text.push_str(&t.render());
    }
    write_out(out, &text)?;
    Ok(if findings > 0 { 3 } else { 0 })
}

#[derive(clap::Args, Debug)]
pub struct TrainArgs {
    /// The wheel's speed
    #[arg(long)]
    pub wheel_rpm: String,
    /// The speed wanted at the stones
    #[arg(long)]
    pub stone_rpm: String,
    /// How near the ratio must come, as a percentage
    #[arg(long, default_value_t = 0.5)]
    pub tolerance: f64,
    /// How many trains to list
    #[arg(long, default_value_t = 10)]
    pub count: usize,
}

fn train_command(a: &TrainArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let wheel = units::read_positive(Dimension::Rotation, &a.wheel_rpm)?;
    let stone = units::read_positive(Dimension::Rotation, &a.stone_rpm)?;
    let found = gear::search(
        wheel,
        stone,
        a.tolerance / 100.0,
        &gear::Ranges::default(),
        a.count,
    )?;
    let mut t = Table::new(&["pit", "wallower", "spur", "nut", "stones at", "off by"]);
    for c in &found {
        let n = wheel * c.step_up();
        t.row(vec![
            c.pit.to_string(),
            c.wallower.to_string(),
            c.spur.to_string(),
            c.nut.to_string(),
            sys.show(Dimension::Rotation, n),
            format!("{}%", units::fixed(100.0 * (n / stone - 1.0), 2)),
        ]);
    }
    write_out(out, &t.render())?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct ShaftArgs {
    #[command(flatten)]
    pub shape: WheelShape,
    /// The flow onto the wheel
    #[arg(long)]
    pub flow: String,
    /// The speed it turns at; the speed that makes most power when left out
    #[arg(long)]
    pub rpm: Option<String>,
    /// What the shaft is made of: oak, cast-iron, wrought-iron or steel
    #[arg(long, default_value = "oak")]
    pub material: String,
    /// Distance between the gudgeons
    #[arg(long)]
    pub span: String,
    /// Distance from the nearer gudgeon to the middle of the wheel; mid span when left out
    #[arg(long)]
    pub offset: Option<String>,
    /// The wheel's own mass; estimated from its size and --build when left out
    #[arg(long)]
    pub wheel_mass: Option<String>,
    /// How the wheel is built, for the estimate: timber or iron
    #[arg(long, default_value = "timber")]
    pub build: String,
    /// Mass of the pit wheel on the same shaft
    #[arg(long, default_value = "0 kg")]
    pub pit_mass: String,
    /// Radius of the gudgeons, for their friction
    #[arg(long, default_value = "60 mm")]
    pub gudgeon: String,
}

fn shaft_command(a: &ShaftArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let w = a.shape.overshot()?;
    let q = units::flow(&a.flow)?;
    let p = match &a.rpm {
        Some(n) => w.perform(q, units::read_positive(Dimension::Rotation, n)?)?,
        None => w.best_speed(q, None)?,
    };
    let material = crate::shaft::shaft_material(&a.material)?;
    let span = units::read_positive(Dimension::Length, &a.span)?;
    let offset = match &a.offset {
        Some(o) => units::read(Dimension::Length, o)?,
        None => span / 2.0,
    };
    let wheel = match &a.wheel_mass {
        Some(m) => units::read(Dimension::Mass, m)?,
        None => crate::shaft::wheel_mass(&w.buckets, crate::shaft::Build::parse(&a.build)?),
    };
    let water = w.water_carried(q, p.rpm)?;
    let pit = units::read(Dimension::Mass, &a.pit_mass)?;
    let load = crate::shaft::Loading::new(span, offset, wheel + water + pit, p.torque)?;
    let s = load.size(&material);
    let gudgeon = units::read_positive(Dimension::Length, &a.gudgeon)?;
    let loss = crate::shaft::gudgeon_loss(load.mass * units::G, gudgeon, p.rpm, 0.08);
    let rows = vec![
        (
            "wheel",
            format!(
                "{}{}",
                sys.show(Dimension::Mass, wheel),
                if a.wheel_mass.is_none() {
                    format!(" ({} build, estimated)", a.build)
                } else {
                    String::new()
                }
            ),
        ),
        ("water in the buckets", sys.show(Dimension::Mass, water)),
        ("pit wheel", sys.show(Dimension::Mass, pit)),
        ("torque at the shaft", sys.show(Dimension::Torque, p.torque)),
        (
            "bending moment",
            sys.show(Dimension::Torque, s.bending_moment),
        ),
        ("diameter by shear", sys.mark(s.by_shear)),
        ("diameter by bending", sys.mark(s.by_normal)),
        (
            "shaft needed",
            format!("{} of {}", sys.mark(s.diameter), material.name),
        ),
        ("sag under the wheel", sys.mark(s.deflection)),
        (
            "gudgeon loads",
            format!(
                "{} and {}",
                sys.show(Dimension::Force, s.reactions.0),
                sys.show(Dimension::Force, s.reactions.1)
            ),
        ),
        (
            "lost in the gudgeons",
            format!(
                "{} of {}",
                sys.show(Dimension::Power, loss),
                sys.show(Dimension::Power, p.shaft_power)
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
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

#[derive(clap::Args, Debug)]
pub struct StonesArgs {
    #[command(flatten)]
    pub pair: PairArgs,
}

fn stones_command(a: &StonesArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let (p, rpm) = a.pair.pair()?;
    let (lo, hi) = crate::stones::RIM_SPEEDS;
    let rim = p.rim_speed(rpm);
    let mut text = table::pairs(&[
        (
            "stones",
            format!(
                "{} {} across, runner {} thick",
                p.kind.name,
                sys.mark(p.diameter),
                sys.mark(p.thickness)
            ),
        ),
        ("grinding face", sys.show(Dimension::Area, p.face())),
        ("runner weighs", sys.show(Dimension::Mass, p.runner_mass())),
        (
            "usual speed",
            sys.show(Dimension::Rotation, p.usual_speed()),
        ),
        (
            "speeds millers kept to",
            format!(
                "{} to {}",
                sys.show(Dimension::Rotation, p.speed_for(lo)),
                sys.show(Dimension::Rotation, p.speed_for(hi))
            ),
        ),
        (
            "running at",
            format!(
                "{}, skirt at {}",
                sys.show(Dimension::Rotation, rpm),
                sys.show(Dimension::Speed, rim)
            ),
        ),
        (
            "turning empty takes",
            sys.show(Dimension::Power, p.idle_power(rpm)),
        ),
        (
            "most it can take",
            format!(
                "{} of grain an hour",
                sys.show(Dimension::Mass, p.capacity(rpm))
            ),
        ),
    ]);
    let mut t = Table::new(&["product", "power at full rate", "makes an hour"]);
    for prod in crate::grain::PRODUCTS {
        let rate = p.capacity(rpm);
        t.row(vec![
            prod.name.into(),
            sys.show(Dimension::Power, p.power_at(rpm, rate, prod.energy)),
            sys.show(Dimension::Mass, rate * prod.extraction),
        ]);
    }
    text.push('\n');
    text.push_str(&t.render());
    let fast = !(lo..=hi).contains(&rim);
    if fast {
        text.push_str(&format!(
            "note: a skirt at {} is outside the {lo} to {hi} m/s millers kept to\n",
            sys.show(Dimension::Speed, rim)
        ));
    }
    write_out(out, &text)?;
    Ok(if fast { 3 } else { 0 })
}

#[derive(clap::Args, Debug)]
pub struct GrindArgs {
    #[command(flatten)]
    pub pair: PairArgs,
    /// What is being made: wholemeal, white-flour, oatmeal and so on, or a grain
    #[arg(long, default_value = "wholemeal")]
    pub product: String,
    /// Power reaching the stones, shared among the pairs
    #[arg(long)]
    pub power: String,
    /// Pairs of stones at work
    #[arg(long, default_value_t = 1)]
    pub pairs: usize,
    /// Hours of grinding
    #[arg(long, default_value_t = 8.0)]
    pub hours: f64,
    /// The sack the product goes into
    #[arg(long, default_value = "280 lb")]
    pub sack: String,
}

fn grind_command(a: &GrindArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let (p, rpm) = a.pair.pair()?;
    let prod = crate::grain::product(&a.product)?;
    if !(1..=12).contains(&a.pairs) {
        return Err(Error::range("a mill works 1 to 12 pairs of stones"));
    }
    let power = units::read_positive(Dimension::Power, &a.power)?;
    let each = power / a.pairs as f64;
    let rate = p.rate_at(rpm, each, prod.energy)?;
    let sack = units::read_positive(Dimension::Mass, &a.sack)?;
    let o = prod.output(rate * a.pairs as f64, a.hours, sack)?;
    let limited = if rate >= p.capacity(rpm) * (1.0 - 1e-9) {
        "by the stones' face"
    } else {
        "by the power"
    };
    let text = table::pairs(&[
        ("making", format!("{} from {}", prod.name, prod.grain)),
        ("each pair gets", sys.show(Dimension::Power, each)),
        (
            "each pair grinds",
            format!(
                "{} an hour, held {limited}",
                sys.show(Dimension::Mass, rate)
            ),
        ),
        (
            "grain in",
            format!(
                "{} ({} bushels)",
                sys.show(Dimension::Mass, o.grain),
                units::fixed(o.bushels, 0)
            ),
        ),
        (
            &format!("{} out", prod.name),
            format!(
                "{} ({} sacks)",
                sys.show(Dimension::Mass, o.product),
                units::fixed(o.sacks, 1)
            ),
        ),
        (
            "offal",
            format!("{} of {}", sys.show(Dimension::Mass, o.offal), prod.offal),
        ),
    ]);
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct DressArgs {
    /// Diameter of the stone
    #[arg(long)]
    pub diameter: String,
    /// Number of harps; one to every five inches of diameter when left out
    #[arg(long)]
    pub harps: Option<usize>,
    /// Furrows in each harp, the master included
    #[arg(long, default_value_t = 4)]
    pub furrows: usize,
    /// Radius of the draft circle; an inch to the foot of diameter when left out
    #[arg(long)]
    pub draft: Option<String>,
    /// Width of a furrow
    #[arg(long, default_value = "1.5 in")]
    pub furrow: String,
    /// Width of a land
    #[arg(long, default_value = "2.25 in")]
    pub land: String,
    /// Draw the stone's face into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

fn dress_command(a: &DressArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let diameter = units::read_positive(Dimension::Length, &a.diameter)?;
    let mut d = crate::dress::Dress::usual(diameter)?;
    if let Some(h) = a.harps {
        d.harps = h;
    }
    d.furrows = a.furrows;
    if let Some(r) = &a.draft {
        d.draft = units::read(Dimension::Length, r)?;
    }
    d.furrow_width = units::read_positive(Dimension::Length, &a.furrow)?;
    d.land_width = units::read(Dimension::Length, &a.land)?;
    let d = d.checked()?;
    let furrows = d.furrows();
    let mut t = Table::new(&["furrow", "from centre", "length"]);
    for f in furrows.iter().filter(|f| f.harp == 0) {
        let name = if f.rank == 0 {
            "master".to_string()
        } else {
            format!("journeyman {}", f.rank)
        };
        t.row(vec![name, sys.mark(f.offset), sys.mark(f.length())]);
    }
    let rpm = 8.0 * 60.0 / (std::f64::consts::PI * diameter);
    let mut text = table::pairs(&[
        (
            "dress",
            format!(
                "{} harps of up to {} furrows, {} furrows cut in all",
                d.harps,
                d.furrows,
                furrows.len()
            ),
        ),
        ("draft circle", sys.mark(d.draft)),
        (
            "furrows and lands",
            format!(
                "{} and {}",
                sys.mark(d.furrow_width),
                sys.mark(d.land_width)
            ),
        ),
        (
            "face in furrow",
            format!("{}%", units::fixed(100.0 * d.furrow_share(), 0)),
        ),
        (
            "scissor at the eye",
            format!(
                "{} degrees",
                units::fixed(d.scissor(d.eye.max(d.draft))?.to_degrees(), 1)
            ),
        ),
        (
            "scissor at the skirt",
            format!(
                "{} degrees",
                units::fixed(d.scissor(d.radius)?.to_degrees(), 1)
            ),
        ),
        ("crossings each turn", d.crossings_per_turn().to_string()),
        (
            "crossings a second at the usual speed",
            units::fixed(d.crossings_per_turn() as f64 * rpm / 60.0, 0),
        ),
    ]);
    text.push_str("\neach harp\n");
    text.push_str(&t.render());
    if let Some(path) = &a.svg {
        crate::svg::save(path, &crate::drawings::dress(&d))?;
    }
    write_out(out, &text)?;
    Ok(0)
}

fn info_command(path: &std::path::Path, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let p = mill.working_point()?;
    let mut rows = vec![("mill", mill.name.clone())];
    if let Some(d) = &mill.datum {
        rows.push(("levels above", d.clone()));
    }
    rows.push(("wheel", mill.wheel.describe()));
    rows.push(("fall", sys.show(Dimension::Length, mill.wheel.head())));
    rows.push(("set for", sys.show(Dimension::Flow, mill.flow)));
    rows.push((
        "water power",
        sys.show(
            Dimension::Power,
            crate::wheel::water_power(mill.flow, mill.wheel.head()),
        ),
    ));
    let mut text = table::pairs(&rows);
    text.push_str("\nthe wheel\n");
    text.push_str(&table::pairs(&performance_rows(&p, sys)));
    if !mill.stones.is_empty() {
        let meshes = mill
            .gearing
            .as_ref()
            .map_or(0, |g| g.trains[0].meshes.len());
        let loss = 1.0 - (1.0 - crate::mill::MESH_LOSS).powi(meshes as i32);
        let mut t = Table::new(&[
            "stones",
            "kind",
            "turning at",
            "power",
            "grinding",
            "making",
        ]);
        for (w, s) in mill
            .stone_work(p.shaft_power, p.rpm, loss)
            .iter()
            .zip(&mill.stones)
        {
            t.row(vec![
                w.name.clone(),
                format!("{} {}", sys.mark(s.pair.diameter), s.pair.kind.name),
                sys.show(Dimension::Rotation, w.rpm),
                sys.show(Dimension::Power, w.power),
                format!("{} an hour", sys.show(Dimension::Mass, w.rate)),
                s.product.name.into(),
            ]);
        }
        text.push_str(&format!(
            "\nthe stones, after {}% lost in the gearing\n",
            units::fixed(100.0 * loss, 0)
        ));
        text.push_str(&t.render());
    }
    if let Some(g) = &mill.gearing {
        let t0 = &g.trains[0];
        let hunting = g.trains.iter().all(|t| t.not_hunting().is_empty());
        let l = t0.meshes[0].load(p.shaft_power, p.rpm, g.face)?;
        let (u, _) = l.usage(&g.cogs, &g.pinions);
        text.push_str(&format!(
            "\ngearing: pit wheel {} cogs to wallower {}, {}; {} pit wheel cogs at {}% of their working stress\n",
            t0.meshes[0].driver.teeth,
            t0.meshes[0].driven.teeth,
            if hunting { "every pair hunting" } else { "not every pair hunts" },
            g.cogs.name,
            units::fixed(100.0 * u, 0)
        ));
    }
    if let (Some(sh), Machine::Overshot(o)) = (&mill.shaft, &mill.wheel) {
        let water = o.water_carried(mill.flow, p.rpm)?;
        let load = crate::shaft::Loading::new(
            sh.span,
            sh.offset,
            mill.wheel_mass + water + sh.pit_mass,
            p.torque,
        )?;
        let need = load.size(&sh.material).diameter;
        let built = sh
            .diameter
            .map_or(String::new(), |d| format!(", built {}", sys.mark(d)));
        text.push_str(&format!(
            "shaft: {} needs {}{built}\n",
            sh.material.name,
            sys.mark(need)
        ));
    }
    if let Some(leat) = &mill.leat {
        let rows = leat.uniform(mill.flow)?;
        let worst = rows
            .iter()
            .flat_map(|r| r.notes.iter().map(move |n| format!("{}: {n}", r.name)))
            .collect::<Vec<_>>();
        text.push_str(&format!(
            "leat: {} long, falling {}, {}\n",
            sys.show(Dimension::Length, leat.length()),
            sys.show(Dimension::Length, leat.fall()),
            if worst.is_empty() {
                "no notes at the set flow".to_string()
            } else {
                worst.join("; ")
            }
        ));
    }
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct LeatArgs {
    /// The mill file
    pub file: std::path::PathBuf,
    /// The flow; the wheel's set flow when left out
    #[arg(long)]
    pub flow: Option<String>,
    /// Work the water surface up from the pentrough level and print it every this many points
    #[arg(long)]
    pub profile: Option<usize>,
    /// Draw the long section into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

fn leat_command(a: &LeatArgs, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(&a.file)?;
    let sys = chosen.unwrap_or(mill.system);
    let leat = mill
        .leat
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no leat", mill.name)))?;
    let q = match &a.flow {
        Some(f) => units::flow(f)?,
        None => mill.flow,
    };
    let rows = leat.uniform(q)?;
    let mut t = Table::new(&[
        "reach",
        "depth",
        "velocity",
        "Froude",
        "freeboard",
        "level out",
    ]);
    for r in &rows {
        t.row(vec![
            r.name.clone(),
            sys.show(Dimension::Length, r.depth),
            sys.show(Dimension::Speed, r.velocity),
            units::fixed(r.froude, 2),
            r.freeboard
                .map_or("-".into(), |f| sys.show(Dimension::Length, f)),
            sys.show(Dimension::Length, r.level_out),
        ]);
    }
    let mut text = format!(
        "{} at {}: {} long, bed falling {}\n\n",
        mill.name,
        sys.show(Dimension::Flow, q),
        sys.show(Dimension::Length, leat.length()),
        sys.show(Dimension::Length, leat.fall())
    );
    text.push_str(&t.render());
    let mut findings = 0;
    for r in &rows {
        for n in &r.notes {
            text.push_str(&format!("note: {}: {n}\n", r.name));
            findings += 1;
        }
    }
    let end = mill.head_level.unwrap_or(f64::NEG_INFINITY);
    let profile = leat.backwater(q, end)?;
    if let Some(every) = a.profile {
        let every = every.max(1);
        let mut t = Table::new(&["from intake", "bed", "water", "depth"]);
        for p in profile.iter().step_by(every) {
            t.row(vec![
                sys.show(Dimension::Length, p.chainage),
                sys.show(Dimension::Length, p.bed),
                sys.show(Dimension::Length, p.level),
                sys.show(Dimension::Length, p.depth),
            ]);
        }
        text.push_str(&format!(
            "\nwater surface{}\n",
            if mill.head_level.is_some() {
                " held up by the pentrough"
            } else {
                " falling freely at the end"
            }
        ));
        text.push_str(&t.render());
    }
    if let (Some(river), Some(head)) = (mill.intake_level, mill.head_level) {
        let cap = leat.capacity(river, head)?;
        text.push_str(&format!(
            "with the river at {} and the pentrough at {} the leat carries {}\n",
            sys.show(Dimension::Length, river),
            sys.show(Dimension::Length, head),
            sys.show(Dimension::Flow, cap)
        ));
        if cap < mill.flow {
            text.push_str("note: less than the wheel is set for\n");
            findings += 1;
        }
    }
    if let Some(path) = &a.svg {
        crate::svg::save(path, &crate::drawings::long_section(leat, &profile))?;
    }
    write_out(out, &text)?;
    Ok(if findings > 0 { 3 } else { 0 })
}

fn pond_of(mill: &crate::mill::Mill) -> Result<&crate::pond::Pond> {
    mill.pond
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no pond", mill.name)))
}

fn pond_command(path: &std::path::Path, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let pond = pond_of(&mill)?;
    let mut t = Table::new(&["level", "area", "stored", "usable above"]);
    for z in crate::numeric::linspace(pond.floor(), pond.crest(), 7) {
        t.row(vec![
            sys.show(Dimension::Length, z),
            sys.show(Dimension::Area, pond.area(z)),
            sys.show(Dimension::Volume, pond.storage(z)),
            sys.show(Dimension::Volume, pond.usable(z)),
        ]);
    }
    let full = pond.storage(pond.crest());
    let hours = full / mill.flow / 3600.0;
    let mut text = format!(
        "{}: the pond holds {} at its crest, {} hours of the wheel's {} with nothing coming in\n\n",
        mill.name,
        sys.show(Dimension::Volume, full),
        units::fixed(hours, 1),
        sys.show(Dimension::Flow, mill.flow)
    );
    text.push_str(&t.render());
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct DayArgs {
    /// The mill file
    pub file: std::path::PathBuf,
    /// The stream's flow into the pond; the record's median, or half the wheel's flow, when left out
    #[arg(long)]
    pub inflow: Option<String>,
    /// Working hours; the file's, or 07:00-12:00,13:00-17:00, when left out
    #[arg(long)]
    pub hours: Option<String>,
    /// Pond level at midnight; the bywash crest when left out
    #[arg(long)]
    pub start: Option<String>,
    /// Draw the day into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

fn day_command(a: &DayArgs, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(&a.file)?;
    let sys = chosen.unwrap_or(mill.system);
    let pond = pond_of(&mill)?.clone();
    let tail = mill.tail_level.unwrap_or(pond.crest() - mill.wheel.head());
    let inflow = match (&a.inflow, &mill.series) {
        (Some(q), _) => units::flow(q)?,
        (None, Some(s)) => crate::hydrology::exceeded(&s.known(), 50.0)?,
        (None, None) => mill.flow / 2.0,
    };
    let spells = match (&a.hours, &mill.hours) {
        (Some(h), _) => crate::day::parse_hours(h)?,
        (None, Some(h)) => h.clone(),
        (None, None) => crate::day::parse_hours("07:00-12:00,13:00-17:00")?,
    };
    let rpm = match mill.rpm {
        Some(n) => n,
        None => mill.wheel.best_speed(mill.flow)?.rpm,
    };
    let start = match &a.start {
        Some(z) => units::length(z)?,
        None => pond.crest(),
    };
    let floor = pond.floor();
    let day = crate::day::Day {
        pond,
        wheel: mill.wheel,
        tail,
        inflow,
        draw: mill.flow,
        rpm,
        spells,
    };
    let o = day.run(start)?;
    let mut text = table::pairs(&[
        ("mill", mill.name.clone()),
        ("stream into the pond", sys.show(Dimension::Flow, inflow)),
        (
            "wheel draws",
            format!(
                "{} at {}",
                sys.show(Dimension::Flow, mill.flow),
                sys.show(Dimension::Rotation, rpm)
            ),
        ),
        ("hours worked", units::fixed(o.worked, 1)),
        ("hours lost to low water", units::fixed(o.lost, 1)),
        ("work done", sys.show(Dimension::Energy, o.energy)),
        ("lowest pond level", sys.show(Dimension::Length, o.lowest)),
        (
            "level at midnight",
            sys.show(Dimension::Length, o.end_level),
        ),
        ("over the bywash", sys.show(Dimension::Volume, o.spilled)),
    ]);
    let mut t = Table::new(&["hour", "pond", "power"]);
    for s in o.samples.iter().filter(|s| s.minute % 60 == 0) {
        t.row(vec![
            format!("{:02}:00", s.minute / 60),
            sys.show(Dimension::Length, s.level),
            sys.show(Dimension::Power, s.power),
        ]);
    }
    text.push('\n');
    text.push_str(&t.render());
    if let Some(path) = &a.svg {
        crate::svg::save(path, &crate::drawings::day(&o, floor))?;
    }
    write_out(out, &text)?;
    Ok(if o.lost > 0.0 { 3 } else { 0 })
}

fn rating_command(path: &std::path::Path, sys: System, out: &mut dyn Write) -> Result<u8> {
    let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let g = crate::fit::read_gaugings(&path.display().to_string(), &text)?;
    let f = crate::fit::fit(&g)?;
    let r = f.rating;
    let mut out_text = format!(
        "Q = {} (h - {})^{}\nr squared {}, worst gauging off by {}%\n\n",
        units::fixed(r.a, 3),
        units::fixed(r.zero, 3),
        units::fixed(r.b, 3),
        units::fixed(f.r_squared, 4),
        units::fixed(100.0 * f.worst, 1)
    );
    let mut t = Table::new(&["level", "gauged", "rated", "off by"]);
    for x in &g {
        let q = r.flow(x.level);
        t.row(vec![
            sys.show(Dimension::Length, x.level),
            sys.show(Dimension::Flow, x.flow),
            sys.show(Dimension::Flow, q),
            format!("{}%", units::fixed(100.0 * (q / x.flow - 1.0), 1)),
        ]);
    }
    out_text.push_str(&t.render());
    write_out(out, &out_text)?;
    Ok(0)
}

fn tail_command(path: &std::path::Path, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let rating = mill
        .rating
        .ok_or_else(|| Error::spec(format!("{} has no tail rating or gaugings", mill.name)))?;
    let bottom = mill
        .wheel_bottom()
        .ok_or_else(|| Error::spec("the tail needs its ordinary level"))?;
    let head_level = mill.tail_level.expect("a bottom means a tail level") + mill.wheel.head();
    let series = mill
        .series
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no flow record", mill.name)))?;
    let known = series.known();
    let rpm = match mill.rpm {
        Some(n) => n,
        None => mill.wheel.best_speed(mill.flow)?.rpm,
    };
    let width = mill.wheel_width();
    let power_at = |river: f64| {
        crate::tail::working_in_tail(
            &mill.wheel,
            mill.flow,
            rpm,
            head_level,
            bottom,
            width,
            rating.level(river),
        )
        .map(|p| p.shaft_power)
    };
    let mut t = Table::new(&[
        "river exceeded",
        "river",
        "tail",
        "over wheel bottom",
        "power",
    ]);
    for p in [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 95.0] {
        let q = crate::hydrology::exceeded(&known, p)?;
        let level = rating.level(q);
        t.row(vec![
            format!("Q{p}"),
            sys.show(Dimension::Flow, q),
            sys.show(Dimension::Length, level),
            sys.show(Dimension::Length, (level - bottom).max(0.0)),
            sys.show(Dimension::Power, power_at(q)?),
        ]);
    }
    let still = power_at(rating.flow(bottom).max(1e-6))?;
    // the wheel's power against tail level, worked once and read off for every day
    let top = known.iter().copied().fold(0.0, f64::max);
    let levels = crate::numeric::linspace(rating.level(0.0), rating.level(top), 40);
    let powers = levels
        .iter()
        .map(|&z| {
            crate::tail::working_in_tail(&mill.wheel, mill.flow, rpm, head_level, bottom, width, z)
                .map(|p| p.shaft_power)
        })
        .collect::<Result<Vec<_>>>()?;
    let mut stopped = 0;
    let mut slowed = 0;
    for &q in &known {
        let p = crate::numeric::interpolate(&levels, &powers, rating.level(q));
        if p <= 1e-9 {
            stopped += 1;
        } else if p < 0.9 * still {
            slowed += 1;
        }
    }
    let years = known.len() as f64 / 365.25;
    let mut text = format!(
        "{}: wheel bottom at {}, tail rises over it above {}\n\n",
        mill.name,
        sys.show(Dimension::Length, bottom),
        sys.show(Dimension::Flow, rating.flow(bottom))
    );
    text.push_str(&t.render());
    text.push_str(&format!(
        "\nin an average year the tail stops the wheel on {} days and costs it a tenth or more on {} more\n",
        units::fixed(stopped as f64 / years, 1),
        units::fixed(slowed as f64 / years, 1)
    ));
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct YearArgs {
    /// The mill file
    pub file: std::path::PathBuf,
    /// Hours worked each day
    #[arg(long, default_value_t = 10.0)]
    pub hours: f64,
    /// Write every day of the record to this CSV file
    #[arg(long)]
    pub csv: Option<std::path::PathBuf>,
}

fn year_command(a: &YearArgs, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(&a.file)?;
    let sys = chosen.unwrap_or(mill.system);
    let y = crate::year::work(&mill, a.hours)?;
    let mut t = Table::new(&[
        "month", "days", "full", "short", "standing", "in tail", "work",
    ]);
    for (i, m) in y.months.iter().enumerate() {
        if m.days == 0 {
            continue;
        }
        t.row(vec![
            MONTHS[i].into(),
            m.days.to_string(),
            m.full.to_string(),
            m.short.to_string(),
            m.stood.to_string(),
            m.tail.to_string(),
            sys.show(Dimension::Energy, m.energy),
        ]);
    }
    let mut text = format!(
        "{}: {} hours a day through {} days of record\n\n",
        mill.name,
        units::fixed(a.hours, 1),
        y.days.len()
    );
    text.push_str(&t.render());
    text.push_str(&format!(
        "\nwork at the shaft in an average year: {}\n",
        sys.show(Dimension::Energy, y.yearly_energy())
    ));
    if let Some(s) = mill.stones.first() {
        let tonnes = y.yearly_energy() / s.product.energy;
        text.push_str(&format!(
            "enough to grind about {} of grain a year into {}\n",
            sys.show(Dimension::Mass, tonnes * 1000.0),
            s.product.name
        ));
    }
    if let Some(path) = &a.csv {
        let mut csv = String::from("date,river_m3s,wheel_m3s,power_kw,tail_bound\n");
        for d in &y.days {
            let river = d.river.map_or(String::new(), |q| format!("{q:.4}"));
            csv.push_str(&format!(
                "{},{river},{:.4},{:.3},{}\n",
                d.date,
                d.flow,
                d.power / 1000.0,
                d.tail_bound
            ));
        }
        std::fs::write(path, csv).map_err(|e| Error::io(path, e))?;
    }
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct GenerateArgs {
    /// The mill file
    pub file: std::path::PathBuf,
    /// The generator's rating; the wheel's power at its set flow when left out
    #[arg(long)]
    pub rated: Option<String>,
    /// Paid for each kWh exported, in pounds
    #[arg(long, default_value_t = 0.06)]
    pub export: f64,
    /// Saved for each kWh used on site, in pounds
    #[arg(long, default_value_t = 0.24)]
    pub import: f64,
    /// Share of the electricity the site uses itself
    #[arg(long, default_value_t = 0.3)]
    pub own_use: f64,
}

fn generate_command(a: &GenerateArgs, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(&a.file)?;
    let sys = chosen.unwrap_or(mill.system);
    let year = crate::year::work(&mill, 24.0)?;
    let rated = match &a.rated {
        Some(r) => units::read_positive(Dimension::Power, r)?,
        None => {
            let p = mill.working_point()?.shaft_power;
            crate::generate::Generator::new(p.max(1.0))?
                .output(p)
                .max(1.0)
        }
    };
    let g = crate::generate::Generator::new(rated)?;
    let prices = crate::generate::Prices::new(a.export, a.import, a.own_use)?;
    let r = crate::generate::generate(&year, &g, &prices);
    let full = mill.working_point()?.shaft_power;
    let mut text = table::pairs(&[
        ("mill", mill.name.clone()),
        ("generator", sys.show(Dimension::Power, rated)),
        (
            "at the wheel's set flow",
            format!(
                "{} from {} at the shaft, {}% through",
                sys.show(Dimension::Power, g.output(full)),
                sys.show(Dimension::Power, full),
                units::fixed(100.0 * g.efficiency(full), 0)
            ),
        ),
        (
            "made in an average year",
            sys.show(Dimension::Energy, r.energy),
        ),
        (
            "capacity factor",
            format!("{}%", units::fixed(100.0 * r.capacity_factor, 0)),
        ),
        (
            "worth a year",
            format!(
                "{} pounds ({}% used on site)",
                units::fixed(r.value, 0),
                units::fixed(100.0 * a.own_use, 0)
            ),
        ),
    ]);
    let mut t = Table::new(&["month", "made over the record"]);
    for (i, kwh) in r.monthly.iter().enumerate() {
        t.row(vec![MONTHS[i].into(), sys.show(Dimension::Energy, *kwh)]);
    }
    text.push('\n');
    text.push_str(&t.render());
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct SurveyArgs {
    /// The level book: station,bs m,is m,fs m,remark
    pub file: std::path::PathBuf,
    /// Level of the first station, the benchmark
    #[arg(long)]
    pub start: String,
    /// A station whose level is known, to close on, as STATION=LEVEL
    #[arg(long)]
    pub close: Option<String>,
    /// Two stations to give the fall between, as FROM,TO
    #[arg(long)]
    pub fall: Option<String>,
}

fn survey_command(a: &SurveyArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let text = std::fs::read_to_string(&a.file).map_err(|e| Error::io(&a.file, e))?;
    let readings = crate::survey::read_book(&a.file.display().to_string(), &text)?;
    let book = crate::survey::reduce(&readings, units::length(&a.start)?)?;
    let closure = match &a.close {
        Some(c) => {
            let (station, level) = c.split_once('=').ok_or_else(|| Error::Parse {
                what: "a closing level (BM1=100.000 m)",
                text: c.clone(),
            })?;
            Some(book.close_on(&readings, station.trim(), units::length(level)?)?)
        }
        None => None,
    };
    let mut t = Table::new(&["station", "rise", "fall", "level", "adjusted", "remark"]);
    for (i, l) in book.lines.iter().enumerate() {
        t.row(vec![
            l.station.clone(),
            if l.rise > 0.0 {
                sys.show(Dimension::Length, l.rise)
            } else {
                String::new()
            },
            if l.fall > 0.0 {
                sys.show(Dimension::Length, l.fall)
            } else {
                String::new()
            },
            sys.show(Dimension::Length, l.level),
            closure.as_ref().map_or(String::new(), |c| {
                sys.show(Dimension::Length, c.adjusted[i])
            }),
            l.remark.clone(),
        ]);
    }
    let mut out_text = t.render();
    let ok = book.checks();
    out_text.push_str(&format!(
        "\nbacksights less foresights {}, rises less falls {}: {}\n",
        sys.show(Dimension::Length, book.sum_backsights - book.sum_foresights),
        sys.show(Dimension::Length, book.sum_rises - book.sum_falls),
        if ok {
            "the arithmetic checks"
        } else {
            "THE ARITHMETIC DOES NOT CHECK"
        }
    ));
    let mut findings = usize::from(!ok);
    if let Some(c) = &closure {
        out_text.push_str(&format!(
            "misclosure {} against {} allowed over {} set ups: {}\n",
            sys.mark(c.misclosure),
            sys.mark(c.allowed),
            book.setups,
            if c.acceptable() {
                "acceptable"
            } else {
                "too large, level it again"
            }
        ));
        findings += usize::from(!c.acceptable());
    }
    if let Some(f) = &a.fall {
        let (from, to) = f.split_once(',').ok_or_else(|| Error::Parse {
            what: "two stations (A,B)",
            text: f.clone(),
        })?;
        let level = |name: &str| -> Result<f64> {
            let i = book
                .lines
                .iter()
                .rposition(|l| l.station.eq_ignore_ascii_case(name.trim()))
                .ok_or_else(|| Error::spec(format!("no station {name:?} in the book")))?;
            Ok(closure
                .as_ref()
                .map_or(book.lines[i].level, |c| c.adjusted[i]))
        };
        out_text.push_str(&format!(
            "fall from {} to {}: {}\n",
            from.trim(),
            to.trim(),
            sys.show(Dimension::Length, level(from)? - level(to)?)
        ));
    }
    write_out(out, &out_text)?;
    Ok(if findings > 0 { 3 } else { 0 })
}

fn check_command(path: &std::path::Path, out: &mut dyn Write) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let findings = crate::check::check(&mill)?;
    let mut text = String::new();
    for f in &findings {
        text.push_str(&format!(
            "{}: {}: {}\n",
            f.severity.word(),
            f.part,
            f.message
        ));
    }
    let faults = findings
        .iter()
        .filter(|f| f.severity == crate::check::Severity::Fault)
        .count();
    text.push_str(&format!(
        "{}: {} faults, {} warnings\n",
        mill.name,
        faults,
        findings.len() - faults
    ));
    write_out(out, &text)?;
    Ok(if findings.is_empty() { 0 } else { 3 })
}

fn report_command(
    path: &std::path::Path,
    output: Option<&std::path::Path>,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let text = crate::report::report(&mill, chosen.unwrap_or(mill.system))?;
    match output {
        Some(p) => {
            std::fs::write(p, &text).map_err(|e| Error::io(p, e))?;
            write_out(
                out,
                &format!("report on {} written to {}\n", mill.name, p.display()),
            )?;
        }
        None => write_out(out, &text)?,
    }
    Ok(0)
}

fn explain_command(topic: Option<&str>, out: &mut dyn Write) -> Result<u8> {
    let text = match topic {
        None => {
            let names: Vec<&str> = crate::topics::TOPICS.iter().map(|(t, _)| *t).collect();
            format!(
                "topics: {}\n",
                crate::topics::wrap(&names.join(", "), 80)
                    .trim_end()
                    .replace('\n', "\n  ")
            )
        }
        Some(t) => match crate::topics::note(t) {
            Some(n) => crate::topics::wrap(n, 80),
            None => {
                return Err(Error::spec(format!(
                    "no topic called {t:?}; did you mean {}? explain on its own lists them all",
                    crate::topics::nearest(t)
                )))
            }
        },
    };
    write_out(out, &text)?;
    Ok(0)
}

fn new_command(
    name: &str,
    head: &str,
    flow: &str,
    kind: Option<&str>,
    output: Option<&std::path::Path>,
    out: &mut dyn Write,
) -> Result<u8> {
    let kind = kind.map(Kind::parse).transpose()?;
    let text = crate::template::mill_file(
        name,
        units::read_positive(Dimension::Length, head)?,
        units::flow(flow)?,
        kind,
    )?;
    match output {
        Some(p) if p.exists() => Err(Error::spec(format!(
            "{} already exists: it is left as it is",
            p.display()
        ))),
        Some(p) => {
            std::fs::write(p, &text).map_err(|e| Error::io(p, e))?;
            write_out(out, &format!("wrote {}\n", p.display()))?;
            Ok(0)
        }
        None => {
            write_out(out, &text)?;
            Ok(0)
        }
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
        Command::Compare { head, flow } => compare_command(&head, &flow, sys, out),
        Command::Gears(a) => gears_command(&a, sys, out),
        Command::Train(a) => train_command(&a, sys, out),
        Command::Shaft(a) => shaft_command(&a, sys, out),
        Command::Stones(a) => stones_command(&a, sys, out),
        Command::Grind(a) => grind_command(&a, sys, out),
        Command::Dress(a) => dress_command(&a, sys, out),
        Command::Info { file } => info_command(&file, chosen, out),
        Command::Leat(a) => leat_command(&a, chosen, out),
        Command::Pond { file } => pond_command(&file, chosen, out),
        Command::Day(a) => day_command(&a, chosen, out),
        Command::Rating { file } => rating_command(&file, sys, out),
        Command::Tail { file } => tail_command(&file, chosen, out),
        Command::Year(a) => year_command(&a, chosen, out),
        Command::Generate(a) => generate_command(&a, chosen, out),
        Command::Survey(a) => survey_command(&a, sys, out),
        Command::Check { file } => check_command(&file, out),
        Command::Report { file, output } => report_command(&file, output.as_deref(), chosen, out),
        Command::Explain { topic } => explain_command(topic.as_deref(), out),
        Command::New {
            name,
            head,
            flow,
            kind,
            output,
        } => new_command(&name, &head, &flow, kind.as_deref(), output.as_deref(), out),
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
