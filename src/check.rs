//! Checking a mill against the rules of the trade, part by part.
//!
//! Each rule looks at one part and says what is wrong with it, if anything: a fault where the
//! part will not work or will break, a warning where it will work badly or wear out early.

use crate::error::Result;
use crate::machine::Machine;
use crate::mill::Mill;
use crate::overshot::Performance;
use crate::wheel::Kind;

/// How much a finding matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Fault,
}

impl Severity {
    /// The word for it.
    pub fn word(self) -> &'static str {
        match self {
            Severity::Warning => "warning",
            Severity::Fault => "fault",
        }
    }
}

/// One thing found wrong.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub part: &'static str,
    pub severity: Severity,
    pub message: String,
}

fn warn(part: &'static str, message: String) -> Finding {
    Finding {
        part,
        severity: Severity::Warning,
        message,
    }
}

fn fault(part: &'static str, message: String) -> Finding {
    Finding {
        part,
        severity: Severity::Fault,
        message,
    }
}

/// "a" or "an" before a word, by its first letter.
pub fn article(word: &str) -> &'static str {
    if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// The rim speeds a kind of wheel is best run at, in m/s.
pub fn rim_speeds(kind: Kind) -> (f64, f64) {
    match kind {
        Kind::Overshot | Kind::Pitchback => (0.8, 2.2),
        Kind::HighBreast | Kind::LowBreast => (1.0, 2.5),
        Kind::Undershot | Kind::Poncelet => (1.0, 4.0),
        Kind::Screw => (0.5, 6.0),
    }
}

/// The wheel's own rules, at its working point.
pub fn wheel_rules(mill: &Mill, p: &Performance) -> Vec<Finding> {
    let mut out = Vec::new();
    let kind = mill.wheel.kind();
    let (lo, hi) = rim_speeds(kind);
    if p.rim_speed < lo || p.rim_speed > hi {
        out.push(warn(
            "wheel",
            format!(
                "the rim runs at {:.2} m/s; {} {} wheel does best between {lo} and {hi}",
                p.rim_speed,
                article(kind.name()),
                kind.name()
            ),
        ));
    }
    if p.efficiency < 0.5 * kind.range().efficiency.0 {
        out.push(fault(
            "wheel",
            format!(
                "it turns only {:.0}% of the fall into work",
                100.0 * p.efficiency
            ),
        ));
    } else if p.efficiency < kind.range().efficiency.0 {
        out.push(warn(
            "wheel",
            format!(
                "{:.0}% of the fall turned into work is under the {:.0}% {} {} wheel usually manages",
                100.0 * p.efficiency,
                100.0 * kind.range().efficiency.0,
                article(kind.name()),
                kind.name()
            ),
        ));
    }
    if let Machine::Overshot(_) = mill.wheel {
        if p.overflow > 0.0 {
            out.push(fault(
                "wheel",
                format!(
                    "{:.0}% of the water spills at entry: the buckets are too small for the flow",
                    100.0 * p.overflow
                ),
            ));
        } else if p.fill_ratio > 0.5 {
            out.push(warn(
                "wheel",
                format!(
                    "the buckets are {:.0}% full; a third to a half spills less",
                    100.0 * p.fill_ratio
                ),
            ));
        }
        if let Some(s) = p.spill_start {
            if s.to_degrees() < 90.0 {
                out.push(warn("wheel", format!("the buckets begin to spill {:.0} degrees past the top, before the axle's level", s.to_degrees())));
            }
        }
    }
    out.extend(bucket_rules(mill));
    if let Machine::Breast(b) = mill.wheel {
        if p.overflow > 0.1 {
            out.push(warn("wheel", format!("{:.0}% of the water escapes round the paddles; the breast gap of {:.0} mm wants closing", 100.0 * p.overflow, b.gap * 1e3)));
        }
    }
    out
}

/// The gearing's rules: hunting teeth, and cogs within their working stress.
pub fn gearing_rules(mill: &Mill, p: &Performance) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    let Some(g) = &mill.gearing else {
        return Ok(out);
    };
    let mut seen = Vec::new();
    for t in &g.trains {
        for m in t.not_hunting() {
            let pair = (
                m.driver.name.clone(),
                m.driven.name.clone(),
                m.driver.teeth,
                m.driven.teeth,
            );
            if !seen.contains(&pair) {
                out.push(warn(
                    "gearing",
                    format!(
                        "{} of {} and {} of {} share a factor and do not hunt: the same teeth meet every {} turns",
                        m.driver.name, m.driver.teeth, m.driven.name, m.driven.teeth, m.turns_to_repeat()
                    ),
                ));
                seen.push(pair);
            }
        }
    }
    let t = &g.trains[0];
    let mut rpm = p.rpm;
    for m in &t.meshes {
        let load = m.load(p.shaft_power, rpm, g.face)?;
        let (cogs, pinion) = load.usage(&g.cogs, &g.pinions);
        for (what, use_, material) in [
            (&m.driver.name, cogs, g.cogs.name),
            (&m.driven.name, pinion, g.pinions.name),
        ] {
            if use_ > 1.0 {
                out.push(fault(
                    "gearing",
                    format!(
                        "the {what}'s {material} teeth work at {:.0}% of their working stress",
                        100.0 * use_
                    ),
                ));
            } else if use_ > 0.8 {
                out.push(warn(
                    "gearing",
                    format!(
                        "the {what}'s {material} teeth work at {:.0}% of their working stress",
                        100.0 * use_
                    ),
                ));
            }
        }
        if load.speed > COG_SPEED && ["hornbeam", "apple", "beech", "oak"].contains(&g.cogs.name) {
            out.push(warn(
                "gearing",
                format!(
                    "the {}'s wooden cogs run at {:.1} m/s on the pitch line; over {COG_SPEED} they knock and wear",
                    m.driver.name, load.speed
                ),
            ));
        }
        rpm *= m.step_up();
    }
    Ok(out)
}

/// The stones' rules: run at a sound skirt speed, with power enough to grind.
pub fn stone_rules(mill: &Mill, p: &Performance) -> Vec<Finding> {
    let mut out = Vec::new();
    if mill.stones.is_empty() {
        return out;
    }
    let (lo, hi) = crate::stones::RIM_SPEEDS;
    for w in mill.stone_work(p.shaft_power, p.rpm, mill.gear_loss()) {
        let s = mill
            .stones
            .iter()
            .find(|s| s.name == w.name)
            .expect("work comes from the stones");
        let skirt = s.pair.rim_speed(w.rpm);
        if skirt < lo || skirt > hi {
            out.push(warn(
                "stones",
                format!(
                    "the {} run their skirt at {skirt:.1} m/s; millers kept to {lo} to {hi}",
                    w.name
                ),
            ));
        }
        if w.power < 1.2 * s.pair.idle_power(w.rpm) {
            out.push(fault("stones", format!("the {} get too little power to grind: hardly more than turning them empty takes", w.name)));
        }
    }
    out
}

/// The stones' wear: a runner that a year's work through the record would wear out within
/// five years.
pub fn wear_rules(mill: &Mill) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    if mill.series.is_none() || mill.stones.is_empty() {
        return Ok(out);
    }
    let energy = crate::year::work(mill, 10.0)?.yearly_energy();
    let pairs = mill.stones.len() as f64;
    for s in &mill.stones {
        let tonnes = energy / s.product.energy / pairs;
        if let Some(years) = s.pair.runner_life(tonnes) {
            if years < 5.0 {
                out.push(warn(
                    "stones",
                    format!("the {} runner, grinding {tonnes:.0} t a year, is worn out in {years:.1} years", s.name),
                ));
            }
        }
    }
    Ok(out)
}

/// The shaft's rules: as thick as the loads need, and stiff enough.
pub fn shaft_rules(mill: &Mill, p: &Performance) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    let (Some(sh), Machine::Overshot(o)) = (&mill.shaft, &mill.wheel) else {
        return Ok(out);
    };
    let water = o.water_carried(mill.flow, p.rpm)?;
    let load = crate::shaft::Loading::new(
        sh.span,
        sh.offset,
        mill.wheel_mass + water + sh.pit_mass,
        p.torque,
    )?;
    let need = load.size(&sh.material);
    let (gd, gl) = sh.gudgeon;
    let heavier = need.reactions.0.max(need.reactions.1);
    let pressure = crate::shaft::gudgeon_pressure(heavier, gd, gl);
    if pressure > crate::shaft::GUDGEON_PRESSURE {
        out.push(warn(
            "shaft",
            format!(
                "the heavier gudgeon bears {:.1} MPa on its brass, over the {:.0} a slow journal stands",
                pressure / 1e6,
                crate::shaft::GUDGEON_PRESSURE / 1e6
            ),
        ));
    }
    if let Some(d) = sh.diameter {
        if d < need.diameter {
            out.push(fault(
                "shaft",
                format!(
                    "built {:.0} mm through, it needs {:.0} mm of {}",
                    d * 1e3,
                    need.diameter * 1e3,
                    sh.material.name
                ),
            ));
        }
        // sag goes as the inverse fourth power of the diameter
        let sag = need.deflection * (need.diameter / d).powi(4);
        if sag > sh.span / 1000.0 {
            out.push(warn(
                "shaft",
                format!(
                    "it sags {:.1} mm under the wheel, over a thousandth of its span",
                    sag * 1e3
                ),
            ));
        }
    }
    Ok(out)
}

/// The water's rules: the leat, the licence, the pond, the tail and the record.
pub fn water_rules(mill: &Mill) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    if let Some(leat) = &mill.leat {
        // weed by midsummer raises the water: the freeboard is judged then, the rest as dug
        let summer = leat.in_summer().uniform(mill.flow)?;
        for r in &summer {
            for n in r.notes.iter().filter(|n| n.contains("freeboard")) {
                out.push(warn("leat", format!("{} by midsummer: {n}", r.name)));
            }
        }
        for r in leat.uniform(mill.flow)? {
            for n in r.notes {
                out.push(warn("leat", format!("{}: {n}", r.name)));
            }
        }
        if let (Some(river), Some(head)) = (mill.intake_level, mill.head_level) {
            let cap = leat.capacity(river, head)?;
            if cap < mill.flow {
                out.push(fault(
                    "leat",
                    format!("it carries {cap:.3} m3/s with the river at its ordinary level, less than the {:.3} m3/s the wheel is set for", mill.flow),
                ));
            }
        }
    }
    if let Some(l) = &mill.licence {
        if l.max_rate < mill.flow {
            out.push(warn(
                "licence",
                format!(
                    "the wheel is set for {:.3} m3/s but the licence allows at most {:.3}",
                    mill.flow, l.max_rate
                ),
            ));
        }
    }
    if let Some((s, class)) = &mill.screen {
        for short in s.shortfalls(mill.flow, class) {
            out.push(warn("screen", short));
        }
        let loss = s.head_loss(mill.flow, 0.3)?;
        if loss > 0.05 * mill.wheel.head() {
            out.push(warn(
                "screen",
                format!(
                    "partly blinded it costs {:.0} mm of head, over a twentieth of the fall",
                    loss * 1e3
                ),
            ));
        }
    }
    if let Some(p) = &mill.pond {
        let hours = p.storage(p.crest()) / mill.flow / 3600.0;
        if hours < 2.0 {
            out.push(warn(
                "pond",
                format!(
                    "full, it feeds the wheel for only {hours:.1} hours with nothing coming in"
                ),
            ));
        }
    }
    if let Some(s) = &mill.series {
        if s.completeness() < 0.9 {
            out.push(warn(
                "record",
                format!(
                    "only {:.0}% of its days were gauged",
                    100.0 * s.completeness()
                ),
            ));
        }
        if mill.rating.is_some() && mill.wheel_bottom().is_some() {
            let y = crate::year::work(mill, 24.0)?;
            let tail: usize = y.months.iter().map(|m| m.tail).sum();
            let per_year = tail as f64 / (s.flows.len() as f64 / 365.25);
            if per_year > 20.0 {
                out.push(warn(
                    "tail",
                    format!("the wheel works in tail water on {per_year:.0} days a year"),
                ));
            }
        }
    }
    Ok(out)
}

/// Bucket spacing a millwright keeps to at the rim, in metres.
pub const BUCKET_SPACING: (f64, f64) = (0.25, 0.42);

/// Shroud depth as a share of the wheel's radius, in practice.
pub const SHROUD_SHARE: (f64, f64) = (0.08, 0.2);

/// Fastest pitch line speed wooden cogs run at before they knock and wear, in m/s.
pub const COG_SPEED: f64 = 3.0;

/// The buckets' layout: spacing at the rim, and shroud depth against the wheel's size.
pub fn bucket_rules(mill: &Mill) -> Vec<Finding> {
    let mut out = Vec::new();
    let Machine::Overshot(o) = &mill.wheel else {
        return out;
    };
    let b = &o.buckets;
    let spacing = b.pitch() * b.radius;
    if spacing < BUCKET_SPACING.0 || spacing > BUCKET_SPACING.1 {
        out.push(warn(
            "wheel",
            format!(
                "the buckets stand {:.0} mm apart at the rim; {:.0} to {:.0} mm fills and empties them cleanly",
                spacing * 1e3,
                BUCKET_SPACING.0 * 1e3,
                BUCKET_SPACING.1 * 1e3
            ),
        ));
    }
    let share = b.depth / b.radius;
    if share < SHROUD_SHARE.0 || share > SHROUD_SHARE.1 {
        out.push(warn(
            "wheel",
            format!(
                "shrouds {:.0} mm deep on a {:.2} m wheel are {:.0}% of its radius; {:.0} to {:.0}% is usual",
                b.depth * 1e3,
                2.0 * b.radius,
                100.0 * share,
                100.0 * SHROUD_SHARE.0,
                100.0 * SHROUD_SHARE.1
            ),
        ));
    }
    out
}

/// Every rule, on the mill at its working point, worst first.
pub fn check(mill: &Mill) -> Result<Vec<Finding>> {
    let p = mill.working_point()?;
    let mut out = wheel_rules(mill, &p);
    out.extend(gearing_rules(mill, &p)?);
    out.extend(stone_rules(mill, &p));
    out.extend(shaft_rules(mill, &p)?);
    out.extend(water_rules(mill)?);
    out.extend(wear_rules(mill)?);
    out.sort_by(|a, b| b.severity.cmp(&a.severity));
    Ok(out)
}
