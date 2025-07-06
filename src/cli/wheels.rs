//! Commands for the wheel: its working point, its buckets, the kinds compared, the screw and
//! the wheelshaft.

use super::*;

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
    /// Also say how long the wheel takes to start and to stop, built this way: timber or iron
    #[arg(long)]
    pub timing: Option<String>,
}

pub(super) fn wheel_command(a: &WheelArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    if let (Some(build), Machine::Overshot(o)) = (&a.timing, &w) {
        let build = crate::shaft::Build::parse(build)?;
        let inertia = crate::inertia::wheel_inertia(&o.buckets, build)?;
        let up = crate::inertia::spin_up(o, q, p.rpm, inertia)?;
        let weight =
            (crate::shaft::wheel_mass(&o.buckets, build) + o.water_carried(q, p.rpm)?) * units::G;
        let down = crate::inertia::coast_down(inertia, p.rpm, 0.08 * weight * 0.06)?;
        text.push_str(&format!(
            "\nbuilt in {}, its inertia is {} kg m2: from rest it reaches {} in {} s, and shut off it runs on for {} s\n",
            build_name(build),
            units::fixed(inertia, 0),
            sys.show(Dimension::Rotation, p.rpm),
            units::fixed(up, 0),
            units::fixed(down, 0)
        ));
    }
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

pub(super) fn buckets_command(a: &BucketsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    /// Also print the power from a fifth of the flow to all of it, at fixed and matched speed
    #[arg(long)]
    pub curve: bool,
    /// Draw the efficiency at fixed and matched speed against flow into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

pub(super) fn screw_command(a: &ScrewArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    let mut text = table::pairs(&rows);
    if a.curve {
        let mut t = Table::new(&[
            "flow",
            "fixed speed",
            "efficiency",
            "matched speed",
            "efficiency",
        ]);
        for k in 1..=5 {
            let qk = q * 0.2 * k as f64;
            let fixed = site.perform(qk, top)?;
            let n = site.matched_speed(qk).clamp(top * 0.05, top);
            let matched = site.perform(qk, n)?;
            t.row(vec![
                sys.show(Dimension::Flow, qk),
                sys.show(Dimension::Power, fixed.shaft_power),
                format!("{}%", units::fixed(100.0 * fixed.efficiency, 0)),
                sys.show(Dimension::Power, matched.shaft_power),
                format!("{}%", units::fixed(100.0 * matched.efficiency, 0)),
            ]);
        }
        text.push_str(&format!(
            "\nat {} fixed, or with the speed matched to the flow\n",
            sys.show(Dimension::Rotation, top)
        ));
        text.push_str(&t.render());
    }
    if let Some(path) = &a.svg {
        let mut fixed = Vec::new();
        let mut matched = Vec::new();
        for k in 1..=20 {
            let qk = q * 0.05 * k as f64;
            fixed.push((qk, 100.0 * site.perform(qk, top)?.efficiency));
            let n = site.matched_speed(qk).clamp(top * 0.05, top);
            matched.push((qk, 100.0 * site.perform(qk, n)?.efficiency));
        }
        let mut chart =
            crate::svg::Chart::new("Screw efficiency against flow", "flow m3/s", "efficiency %");
        chart.add("fixed speed", fixed);
        chart.add("matched speed", matched);
        crate::svg::save(path, &chart.render())?;
    }
    write_out(out, &text)?;
    Ok(0)
}

pub(super) fn compare_command(
    head: &str,
    flow: &str,
    svg: Option<&std::path::Path>,
    sys: System,
    out: &mut dyn Write,
) -> Result<u8> {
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
    ])
    .text_columns(&[6]);
    let candidates = crate::sizing::candidates(h, q)?;
    if let Some(path) = svg {
        let items: Vec<(String, Option<f64>)> = candidates
            .iter()
            .map(|c| {
                (
                    c.kind.name().to_string(),
                    c.result.as_ref().ok().map(|p| p.shaft_power / 1000.0),
                )
            })
            .collect();
        crate::svg::save(
            path,
            &crate::svg::bars("Shaft power by kind of wheel", "kW", &items),
        )?;
    }
    for c in candidates {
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
    /// Length of the gudgeons in their brasses, for the pressure on them
    #[arg(long, default_value = "150 mm")]
    pub gudgeon_length: String,
}

pub(super) fn shaft_command(a: &ShaftArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
        (
            "pressure on the heavier gudgeon",
            sys.show(
                Dimension::Stress,
                crate::shaft::gudgeon_pressure(
                    s.reactions.0.max(s.reactions.1),
                    2.0 * gudgeon,
                    units::read_positive(Dimension::Length, &a.gudgeon_length)?,
                ),
            ),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct SweepArgs {
    #[command(flatten)]
    pub shape: WheelShape,
    /// The flow onto the wheel
    #[arg(long)]
    pub flow: String,
    /// Slowest and fastest speeds, as FROM,TO in rpm
    #[arg(long)]
    pub speeds: Option<String>,
    /// Number of speeds
    #[arg(long, default_value_t = 12)]
    pub steps: usize,
    /// Draw the power and efficiency curves into this SVG file
    #[arg(long)]
    pub svg: Option<std::path::PathBuf>,
}

pub(super) fn sweep_command(a: &SweepArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let w = a.shape.machine()?;
    let q = units::flow(&a.flow)?;
    if !(2..=200).contains(&a.steps) {
        return Err(Error::range("a sweep takes 2 to 200 speeds"));
    }
    let best = w.best_speed(q)?;
    let (lo, hi) = match &a.speeds {
        Some(s) => {
            let (x, y) = s.split_once(',').ok_or_else(|| Error::Parse {
                what: "two speeds (3,9)",
                text: s.clone(),
            })?;
            let parse = |t: &str| {
                t.trim().parse::<f64>().map_err(|_| Error::Parse {
                    what: "a speed in rpm",
                    text: t.to_string(),
                })
            };
            (parse(x)?, parse(y)?)
        }
        None => (best.rpm * 0.4, best.rpm * 1.8),
    };
    if !(lo > 0.0 && hi > lo) {
        return Err(Error::range("the speeds must rise from above zero"));
    }
    let mut t = Table::new(&["speed", "rim", "power", "efficiency", "filled"]);
    let mut power = Vec::new();
    let mut efficiency = Vec::new();
    for n in crate::numeric::linspace(lo, hi, a.steps) {
        let p = w.perform(q, n)?;
        t.row(vec![
            sys.show(Dimension::Rotation, n),
            sys.show(Dimension::Speed, p.rim_speed),
            sys.show(Dimension::Power, p.shaft_power),
            format!("{}%", units::fixed(100.0 * p.efficiency, 1)),
            format!("{}%", units::fixed(100.0 * p.fill_ratio.min(9.99), 0)),
        ]);
        power.push((n, p.shaft_power / 1000.0));
        efficiency.push((n, 10.0 * p.efficiency));
    }
    let mut text = format!(
        "{} taking {}: best at {}, making {}\n\n",
        w.describe(),
        sys.show(Dimension::Flow, q),
        sys.show(Dimension::Rotation, best.rpm),
        sys.show(Dimension::Power, best.shaft_power)
    );
    text.push_str(&t.render());
    if let Some(path) = &a.svg {
        let mut chart = crate::svg::Chart::new(
            "Power and efficiency against speed",
            "rpm",
            "kW, and efficiency in tenths",
        );
        chart.add("shaft power kW", power);
        chart.add("efficiency x 10", efficiency);
        crate::svg::save(path, &chart.render())?;
    }
    write_out(out, &text)?;
    Ok(0)
}

#[derive(clap::Args, Debug)]
pub struct MaterialsArgs {
    #[command(flatten)]
    pub shape: WheelShape,
    /// How it is built: timber or iron
    #[arg(long, default_value = "timber")]
    pub build: String,
}

pub(super) fn materials_command(a: &MaterialsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
    let w = a.shape.overshot()?;
    let build = crate::shaft::Build::parse(&a.build)?;
    let lines = crate::bom::bill(&w.buckets, build)?;
    let mut t = Table::new(&["part", "count", "each", "weight"]);
    for l in &lines {
        t.row(vec![
            l.part.into(),
            l.count.to_string(),
            l.size.clone(),
            sys.show(Dimension::Mass, l.mass),
        ]);
    }
    let mut text = format!(
        "{} {} wheel, {} buckets\n\n",
        sys.show(Dimension::Length, 2.0 * w.buckets.radius),
        a.build.to_ascii_lowercase(),
        w.buckets.count
    );
    text.push_str(&t.render());
    text.push_str(&format!(
        "\nin all {}\n",
        sys.show(Dimension::Mass, crate::bom::total(&lines))
    ));
    write_out(out, &text)?;
    Ok(0)
}

fn build_name(b: crate::shaft::Build) -> &'static str {
    match b {
        crate::shaft::Build::Timber => "timber",
        crate::shaft::Build::Iron => "iron",
    }
}
