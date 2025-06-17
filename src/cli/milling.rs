//! Commands for the milling: gearing, tooth counts, stones, a day's grinding and the dress.

use super::*;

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

pub(super) fn gears_command(a: &GearsArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn train_command(a: &TrainArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
pub struct StonesArgs {
    #[command(flatten)]
    pub pair: PairArgs,
    /// Grain ground a year, for the dressing interval and the runner's life
    #[arg(long)]
    pub tonnes: Option<String>,
}

pub(super) fn stones_command(a: &StonesArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
    if let Some(t) = &a.tonnes {
        let tonnes = units::read(Dimension::Mass, t)? / 1000.0;
        let d = p.dressings(tonnes);
        text.push_str(&format!(
            "grinding {} a year: dressed {} times a year, about every {} weeks; the runner lasts {}\n",
            sys.show(Dimension::Mass, tonnes * 1000.0),
            units::fixed(d, 1),
            if d > 0.0 { units::fixed(52.0 / d, 0) } else { "-".into() },
            p.runner_life(tonnes).map_or("for ever".to_string(), |y| format!("{} years", units::fixed(y, 0)))
        ));
    }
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

pub(super) fn grind_command(a: &GrindArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn dress_command(a: &DressArgs, sys: System, out: &mut dyn Write) -> Result<u8> {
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
