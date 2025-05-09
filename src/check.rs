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
    if let Machine::Breast(b) = mill.wheel {
        if p.overflow > 0.1 {
            out.push(warn("wheel", format!("{:.0}% of the water escapes round the paddles; the breast gap of {:.0} mm wants closing", 100.0 * p.overflow, b.gap * 1e3)));
        }
    }
    out
}

/// Every rule, on the mill at its working point, worst first.
pub fn check(mill: &Mill) -> Result<Vec<Finding>> {
    let p = mill.working_point()?;
    let mut out = wheel_rules(mill, &p);
    out.sort_by(|a, b| b.severity.cmp(&a.severity));
    Ok(out)
}
