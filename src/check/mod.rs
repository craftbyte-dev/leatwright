//! Checking a mill against the rules of the trade, part by part.
//!
//! Each rule looks at one part and says what is wrong with it, if anything: a fault where the
//! part will not work or will break, a warning where it will work badly or wear out early.

use crate::error::Result;
use crate::machine::Machine;
use crate::mill::Mill;
use crate::overshot::Performance;
use crate::wheel::Kind;

mod machinery;
mod water;
mod wheel;

pub use machinery::*;
pub use water::*;
pub use wheel::*;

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
