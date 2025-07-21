//! Commands that work a whole mill from its file.

use super::*;

pub(super) fn info_command(
    path: &std::path::Path,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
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
        let loss = mill.gear_loss();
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
        let sized = load.size(&sh.material);
        let need = sized.diameter;
        let built = sh
            .diameter
            .map_or(String::new(), |d| format!(", built {}", sys.mark(d)));
        let pressure = crate::shaft::gudgeon_pressure(
            sized.reactions.0.max(sized.reactions.1),
            sh.gudgeon.0,
            sh.gudgeon.1,
        );
        text.push_str(&format!(
            "shaft: {} needs {}{built}; the heavier gudgeon bears {}\n",
            sh.material.name,
            sys.mark(need),
            sys.show(Dimension::Stress, pressure)
        ));
    }
    if let Some(pond) = &mill.pond {
        let full = pond.storage(pond.crest());
        text.push_str(&format!(
            "pond: {} at its crest, {} hours of the wheel's flow with nothing coming in\n",
            sys.show(Dimension::Volume, full),
            units::fixed(full / mill.flow / 3600.0, 1)
        ));
    }
    if let (Some((width, sill)), Some(river)) = (mill.intake, mill.intake_level) {
        let setting = mill.gate_setting(river)?;
        text.push_str(&format!(
            "head gate: {} wide on a sill at {}, {}\n",
            sys.show(Dimension::Length, width),
            sys.show(Dimension::Length, sill),
            match setting.opening {
                Ok(a) => format!(
                    "raised {} with the river at its ordinary level",
                    sys.mark(a)
                ),
                Err(e) => e,
            }
        ));
    }
    if !mill.machines.is_empty() {
        let names: Vec<String> = mill
            .machines
            .iter()
            .map(|m| format!("{} ({})", m.name, sys.show(Dimension::Power, m.power)))
            .collect();
        text.push_str(&format!("also driven: {}\n", names.join(", ")));
    }
    if let Some((s, class)) = &mill.screen {
        text.push_str(&format!(
            "screen: {} bars {} apart for {}, water arriving at {}, losing {} clean and {} a third blinded\n",
            s.bars(),
            sys.mark(s.gap),
            class.name,
            sys.show(Dimension::Speed, s.approach_velocity(mill.flow)),
            sys.mark(s.head_loss(mill.flow, 0.0)?),
            sys.mark(s.head_loss(mill.flow, 0.3)?)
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

pub(super) fn pond_of(mill: &crate::mill::Mill) -> Result<&crate::pond::Pond> {
    mill.pond
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no pond", mill.name)))
}

pub(super) fn pond_command(
    path: &std::path::Path,
    silt: Option<&str>,
    years: f64,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let found = pond_of(&mill)?;
    let rate = silt
        .map(|t| units::read(Dimension::Length, t))
        .transpose()?;
    let silted;
    let pond = match rate {
        Some(r) => {
            crate::error::not_negative("years of silting", years)?;
            silted = found.silted(r * years)?;
            &silted
        }
        None => found,
    };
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
    if let Some(r) = rate {
        let lost = 1.0 - pond.storage(pond.crest()) / found.storage(found.crest());
        text.push_str(&format!(
            "\nafter {} years of {} of silt a year the pond has lost {}% of its water; half is gone after {} years\n",
            units::fixed(years, 0),
            sys.mark(r),
            units::fixed(100.0 * lost, 0),
            units::fixed(found.years_to_half(r)?, 0)
        ));
    }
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
    /// The sack the stones' product goes into
    #[arg(long, default_value = "280 lb")]
    pub sack: String,
    /// Write the day's samples, every ten minutes, to this CSV file
    #[arg(long)]
    pub csv: Option<std::path::PathBuf>,
}

pub(super) fn day_command(a: &DayArgs, chosen: Option<System>, out: &mut dyn Write) -> Result<u8> {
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
    if !mill.stones.is_empty() && o.worked > 0.0 {
        let sack = units::read_positive(Dimension::Mass, &a.sack)?;
        let spare = (o.mean_power() * (1.0 - mill.gear_loss())
            - mill.machines.iter().map(|m| m.power).sum::<f64>())
        .max(0.0);
        let mut g = Table::new(&["stones", "grain", "makes", "sacks"]);
        let (mut all_grain, mut all_sacks) = (0.0, 0.0);
        for w in mill.stone_work(spare, rpm, 0.0) {
            let s = mill
                .stones
                .iter()
                .find(|s| s.name == w.name)
                .expect("work comes from the stones");
            let made = s.product.output(w.rate, o.worked, sack)?;
            all_grain += made.grain;
            all_sacks += made.sacks;
            g.row(vec![
                w.name.clone(),
                sys.show(Dimension::Mass, made.grain),
                format!(
                    "{} of {}",
                    sys.show(Dimension::Mass, made.product),
                    s.product.name
                ),
                units::fixed(made.sacks, 1),
            ]);
        }
        if mill.stones.len() > 1 {
            g.row(vec![
                "all pairs".into(),
                sys.show(Dimension::Mass, all_grain),
                String::new(),
                units::fixed(all_sacks, 1),
            ]);
        }
        text.push_str(&format!(
            "\nthe stones over the day, the wheel giving {} on average while it ran\n",
            sys.show(Dimension::Power, o.mean_power())
        ));
        text.push_str(&g.render());
    }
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
    if let Some(path) = &a.csv {
        std::fs::write(path, o.csv()).map_err(|e| Error::io(path, e))?;
    }
    write_out(out, &text)?;
    Ok(if o.lost > 0.0 { 3 } else { 0 })
}

pub(super) fn tail_command(
    path: &std::path::Path,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let rating = mill
        .rating
        .ok_or_else(|| Error::spec(format!("{} has no tail rating or gaugings", mill.name)))?;
    let bottom = mill
        .wheel_bottom()
        .ok_or_else(|| Error::spec("the tail needs its ordinary level"))?;
    let series = mill
        .series
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no flow record", mill.name)))?;
    let known = series.known();
    let rpm = match mill.rpm {
        Some(n) => n,
        None => mill.wheel.best_speed(mill.flow)?.rpm,
    };
    let power_at = |river: f64| mill.power_in_tail(rpm, rating.level(river));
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
    let table = mill
        .tail_table(rpm, top)?
        .expect("a rating and a tail level were found above");
    let mut stopped = 0;
    let mut slowed = 0;
    for &q in &known {
        let p = table.power(rating.level(q));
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

pub(super) fn year_command(
    a: &YearArgs,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(&a.file)?;
    let sys = chosen.unwrap_or(mill.system);
    let y = crate::year::work(&mill, a.hours)?;
    let mut t = Table::new(&[
        "month", "days", "full", "ponded", "short", "standing", "in tail", "work",
    ]);
    for (i, m) in y.months.iter().enumerate() {
        if m.days == 0 {
            continue;
        }
        t.row(vec![
            MONTHS[i].into(),
            m.days.to_string(),
            m.full.to_string(),
            m.ponded.to_string(),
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
        let each = tonnes / mill.stones.len() as f64;
        text.push_str(&format!(
            "each pair dressed about {} times a year\n",
            units::fixed(s.pair.dressings(each), 0)
        ));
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

pub(super) fn generate_command(
    a: &GenerateArgs,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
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

pub(super) fn check_command(
    path: &std::path::Path,
    only: Option<&str>,
    out: &mut dyn Write,
) -> Result<u8> {
    const PARTS: [&str; 11] = [
        "wheel", "gearing", "stones", "shaft", "leat", "licence", "screen", "pond", "tail",
        "intake", "record",
    ];
    if let Some(o) = only {
        if !PARTS.iter().any(|p| p.eq_ignore_ascii_case(o)) {
            return Err(Error::spec(format!(
                "no part called {o:?}; the parts are {}",
                PARTS.join(", ")
            )));
        }
    }
    let mill = crate::mill::Mill::read(path)?;
    let findings: Vec<_> = crate::check::check(&mill)?
        .into_iter()
        .filter(|f| only.is_none_or(|o| f.part.eq_ignore_ascii_case(o)))
        .collect();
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
        "{}: {}, {}\n",
        mill.name,
        counted(faults, "fault"),
        counted(findings.len() - faults, "warning")
    ));
    write_out(out, &text)?;
    Ok(if findings.is_empty() { 0 } else { 3 })
}

pub(super) fn report_command(
    path: &std::path::Path,
    output: Option<&std::path::Path>,
    drawings: Option<&std::path::Path>,
    generator: Option<&str>,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let mut text = crate::report::report(&mill, chosen.unwrap_or(mill.system))?;
    if let Some(g) = generator {
        let rated = units::read_positive(Dimension::Power, g)?;
        text.push_str(&crate::report::costs(
            &mill,
            Some(rated),
            chosen.unwrap_or(mill.system),
        )?);
    }
    if let Some(dir) = drawings {
        let prefix = path
            .file_stem()
            .map_or("mill".into(), |s| s.to_string_lossy().into_owned());
        text.push_str(&crate::report::drawings(&mill, dir, &prefix)?);
    }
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

pub(super) fn explain_command(topic: Option<&str>, out: &mut dyn Write) -> Result<u8> {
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

pub(super) fn new_command(
    name: &str,
    head: &str,
    flow: &str,
    kind: Option<&str>,
    pond: Option<f64>,
    output: Option<&std::path::Path>,
    out: &mut dyn Write,
) -> Result<u8> {
    let kind = kind.map(Kind::parse).transpose()?;
    let (head, q) = (
        units::read_positive(Dimension::Length, head)?,
        units::flow(flow)?,
    );
    let text = match pond {
        Some(hours) => crate::template::mill_file_with_pond(name, head, q, kind, hours)?,
        None => crate::template::mill_file(name, head, q, kind)?,
    };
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

pub(super) fn budget_command(
    path: &std::path::Path,
    chosen: Option<System>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let sys = chosen.unwrap_or(mill.system);
    let p = mill.working_point()?;
    let b = crate::auxiliary::budget(p.shaft_power, mill.gear_loss(), &mill.machines);
    let mut t = Table::new(&["takes", "power", "share"]);
    let share = |w: f64| format!("{}%", units::fixed(100.0 * w / b.shaft.max(1e-9), 0));
    t.row(vec![
        "the gearing".into(),
        sys.show(Dimension::Power, b.gearing),
        share(b.gearing),
    ]);
    for m in &mill.machines {
        t.row(vec![
            m.name.clone(),
            sys.show(Dimension::Power, m.power),
            share(m.power),
        ]);
    }
    t.row(vec![
        "left for the stones".into(),
        sys.show(Dimension::Power, b.stones),
        share(b.stones),
    ]);
    let mut text = format!(
        "{}: {} at the wheelshaft\n\n",
        mill.name,
        sys.show(Dimension::Power, b.shaft)
    );
    text.push_str(&t.render());
    let starved = b.machines > 0.5 * (b.shaft - b.gearing);
    if starved {
        text.push_str("note: the other machines take more than the stones get; run them in turn\n");
    }
    write_out(out, &text)?;
    Ok(if starved { 3 } else { 0 })
}

pub(super) fn cost_command(
    path: &std::path::Path,
    generator: Option<&str>,
    out: &mut dyn Write,
) -> Result<u8> {
    let mill = crate::mill::Mill::read(path)?;
    let rated = generator
        .map(|g| units::read_positive(Dimension::Power, g))
        .transpose()?;
    let items = crate::cost::estimate(&mill, rated)?;
    let mut t = Table::new(&["item", "pounds"]);
    for i in &items {
        t.row(vec![i.what.clone(), units::fixed(i.pounds, 0)]);
    }
    let total = crate::cost::total(&items);
    t.row(vec!["in all".into(), units::fixed(total, 0)]);
    let mut text = format!("{}: a first estimate at 2025 rates\n\n", mill.name);
    text.push_str(&t.render());
    if let Some(r) = rated {
        let year = crate::year::work(&mill, 24.0)?;
        let g = crate::generate::Generator::new(r)?;
        let value =
            crate::generate::generate(&year, &g, &crate::generate::Prices::new(0.06, 0.24, 0.3)?)
                .value;
        text.push_str(&format!(
            "\ngenerating, it earns about {} pounds a year and pays back in {}\n",
            units::fixed(value, 0),
            crate::cost::payback(total, value).map_or("never".to_string(), |y| format!(
                "{} years",
                units::fixed(y, 0)
            ))
        ));
    }
    write_out(out, &text)?;
    Ok(0)
}
