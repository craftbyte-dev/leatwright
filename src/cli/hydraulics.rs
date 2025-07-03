//! Commands for the water: channels, weirs, sluices, screens, the flow record, the leat, the
//! tail's rating and the level book.

use super::*;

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

pub(super) fn channel_command(a: &ChannelArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    /// A Crump weir this wide
    #[arg(long)]
    pub crump: Option<String>,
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
        if let Some(c) = &self.crump {
            if self.plate.is_some() || self.vnotch.is_some() || self.broad.is_some() {
                return Err(Error::spec(
                    "give only one weir: --plate, --vnotch, --broad or --crump",
                ));
            }
            return Weir::crump(units::length(c)?);
        }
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

pub(super) fn weir_command(a: &WeirArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn sluice_command(a: &SluiceArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    /// Also print the duration curve month by month
    #[arg(long)]
    pub months: bool,
    /// Fill gaps of up to this many days by a straight line before working the record
    #[arg(long)]
    pub fill: Option<usize>,
    /// Also print each water year's mean flow
    #[arg(long)]
    pub years: bool,
}

pub(super) fn flows_command(a: &FlowsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let read = Series::read(&a.file)?;
    let (series, filled) = match a.fill {
        Some(n) => read.filled(n),
        None => (read, 0),
    };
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
    let minima = series.seven_day_minima();
    if !minima.is_empty() {
        let mut lows: Vec<f64> = minima.iter().map(|m| m.1).collect();
        lows.sort_by(f64::total_cmp);
        let (driest, worst) =
            minima
                .iter()
                .copied()
                .fold((0, f64::INFINITY), |a, m| if m.1 < a.1 { m } else { a });
        text.push_str(&format!(
            "driest week in an average year: {}, the worst {} in {driest}\n",
            sys.show(Dimension::Flow, lows[lows.len() / 2]),
            sys.show(Dimension::Flow, worst)
        ));
    }
    if filled > 0 {
        text.push_str(&format!("{filled} missing days filled by straight lines\n"));
    }
    if a.years {
        let mut t = Table::new(&["water year", "mean flow", "gauged"]);
        for (wy, mean, share) in series.water_years() {
            t.row(vec![
                format!("{}-{:02}", wy - 1, wy % 100),
                mean.map_or("-".to_string(), |q| sys.show(Dimension::Flow, q)),
                format!("{}%", units::fixed(100.0 * share, 0)),
            ]);
        }
        text.push_str("\nwater years\n");
        text.push_str(&t.render());
    }
    if a.months {
        let (q10, q50, q95) = (
            series.monthly_exceeded(10.0)?,
            series.monthly_exceeded(50.0)?,
            series.monthly_exceeded(95.0)?,
        );
        let mut t = Table::new(&["month", "Q10", "Q50", "Q95"]);
        let show = |q: Option<f64>| q.map_or("-".to_string(), |q| sys.show(Dimension::Flow, q));
        for m in 0..12 {
            t.row(vec![
                MONTHS[m].into(),
                show(q10[m]),
                show(q50[m]),
                show(q95[m]),
            ]);
        }
        text.push_str("\nmonth by month\n");
        text.push_str(&t.render());
    }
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

pub(super) fn screen_command(a: &ScreenArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    /// Take the leat as it is by midsummer, its earthen reaches grown with weed
    #[arg(long)]
    pub summer: bool,
}

pub(super) fn leat_command(
    a: &LeatArgs,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(&a.file)?;
    let sys = chosen.unwrap_or(mill.system);
    let found = mill
        .leat
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no leat", mill.name)))?;
    let summer = found.in_summer();
    let leat = if a.summer { &summer } else { found };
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

pub(super) fn rating_command(
    path: &std::path::Path,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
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
    /// Reduce by height of collimation instead of rise and fall
    #[arg(long)]
    pub collimation: bool,
}

pub(super) fn survey_command(a: &SurveyArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let text = std::fs::read_to_string(&a.file).map_err(|e| Error::io(&a.file, e))?;
    let readings = crate::survey::read_book(&a.file.display().to_string(), &text)?;
    let start = units::length(&a.start)?;
    let book = crate::survey::reduce(&readings, start)?;
    if a.collimation {
        let lines = crate::survey::collimate(&readings, start)?;
        let mut t = Table::new(&["station", "collimation", "level", "remark"]).text_columns(&[3]);
        for (c, r) in lines.iter().zip(&readings) {
            t.row(vec![
                c.station.clone(),
                sys.show(Dimension::Length, c.collimation),
                sys.show(Dimension::Length, c.level),
                r.remark.clone(),
            ]);
        }
        let worst = lines
            .iter()
            .zip(&book.lines)
            .map(|(c, l)| (c.level - l.level).abs())
            .fold(0.0, f64::max);
        let mut text = t.render();
        text.push_str(&format!(
            "\nagrees with rise and fall to {}\n",
            sys.mark(worst)
        ));
        write_out(out, &text)?;
        return Ok(if worst > 1e-6 { 3 } else { 0 });
    }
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
    let mut t =
        Table::new(&["station", "rise", "fall", "level", "adjusted", "remark"]).text_columns(&[5]);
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

pub(super) fn gauge_command(
    path: &std::path::Path,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
    let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let verticals = crate::gauging::read(&path.display().to_string(), &text)?;
    let g = crate::gauging::mid_section(&verticals)?;
    let mut t = Table::new(&["across", "depth", "velocity", "width", "flow", "share"]);
    for s in &g.strips {
        t.row(vec![
            sys.show(Dimension::Length, s.vertical.distance),
            sys.show(Dimension::Length, s.vertical.depth),
            sys.show(Dimension::Speed, s.vertical.velocity),
            sys.show(Dimension::Length, s.width),
            sys.show(Dimension::Flow, s.flow),
            format!("{}%", units::fixed(100.0 * s.flow / g.flow, 1)),
        ]);
    }
    let mut text = t.render();
    text.push_str(&format!(
        "\nflow {} through {} over {} wide, mean velocity {}\n",
        sys.show(Dimension::Flow, g.flow),
        sys.show(Dimension::Area, g.area),
        sys.show(Dimension::Length, g.width),
        sys.show(Dimension::Speed, g.mean_velocity())
    ));
    let crowded = g.largest_share() > 0.1;
    if crowded {
        text.push_str(&format!(
            "note: one strip carries {}% of the flow; add verticals so none carries more than a tenth\n",
            units::fixed(100.0 * g.largest_share(), 0)
        ));
    }
    write_out(out, &text)?;
    Ok(if crowded { 3 } else { 0 })
}

pub(super) fn intake_command(
    path: &std::path::Path,
    levels: Option<&str>,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let (lo, hi) = match levels {
        Some(l) => {
            let (a, b) = l.split_once(',').ok_or_else(|| Error::Parse {
                what: "two levels (FROM,TO)",
                text: l.to_string(),
            })?;
            (units::length(a.trim())?, units::length(b.trim())?)
        }
        None => {
            let mid = mill.intake_level.ok_or_else(|| {
                Error::spec("give --levels, or the river's intake_level in the mill file")
            })?;
            (mid - 0.2, mid + 0.4)
        }
    };
    if hi <= lo {
        return Err(Error::range("the levels must rise"));
    }
    let mut t = Table::new(&["river", "opening"]).text_columns(&[1]);
    for river in crate::numeric::linspace(lo, hi, 7) {
        let s = mill.gate_setting(river)?;
        t.row(vec![
            sys.show(Dimension::Length, river),
            match s.opening {
                Ok(a) => sys.mark(a),
                Err(e) => e,
            },
        ]);
    }
    let mut text = format!(
        "{}: the head gate passing {}\n\n",
        mill.name,
        sys.show(Dimension::Flow, mill.flow)
    );
    text.push_str(&t.render());
    write_out(out, &text)?;
    Ok(0)
}
