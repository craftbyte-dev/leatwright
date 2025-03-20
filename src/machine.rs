//! Any of the wheels behind one face, so the commands and the mill file need not care which.

use crate::breast::Breast;
use crate::error::{positive, Error, Result};
use crate::impulse::Impulse;
use crate::overshot::{Overshot, Performance, RIM_SPEEDS};
use crate::wheel::Kind;

/// A wheel of any kind, ready to work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Machine {
    Overshot(Overshot),
    Breast(Breast),
    Impulse(Impulse),
}

impl Machine {
    /// The kind of wheel.
    pub fn kind(&self) -> Kind {
        match self {
            Machine::Overshot(_) => Kind::Overshot,
            Machine::Breast(b) if b.is_high() => Kind::HighBreast,
            Machine::Breast(_) => Kind::LowBreast,
            Machine::Impulse(i) if i.curved => Kind::Poncelet,
            Machine::Impulse(_) => Kind::Undershot,
        }
    }

    /// The outside radius.
    pub fn radius(&self) -> f64 {
        match self {
            Machine::Overshot(o) => o.buckets.radius,
            Machine::Breast(b) => b.radius,
            Machine::Impulse(i) => i.radius,
        }
    }

    /// The fall the wheel works under.
    pub fn head(&self) -> f64 {
        match self {
            Machine::Overshot(o) => o.head,
            Machine::Breast(b) => b.head,
            Machine::Impulse(i) => i.head,
        }
    }

    /// The same wheel under a different fall, as when the pond is drawn down or the tail
    /// rises; an error when the wheel no longer fits it.
    pub fn with_head(&self, head: f64) -> Result<Machine> {
        positive("a head", head)?;
        Ok(match *self {
            Machine::Overshot(o) => Machine::Overshot(Overshot { head, ..o }.checked()?),
            Machine::Breast(b) => Machine::Breast(Breast { head, ..b }.checked()?),
            Machine::Impulse(i) => Machine::Impulse(Impulse { head, ..i }.checked()?),
        })
    }

    /// The working point at flow `q` and speed `rpm`.
    pub fn perform(&self, q: f64, rpm: f64) -> Result<Performance> {
        match self {
            Machine::Overshot(o) => o.perform(q, rpm),
            Machine::Breast(b) => b.perform(q, rpm),
            Machine::Impulse(i) => i.perform(q, rpm),
        }
    }

    /// The speed that makes most power from `q`, and the working point there.
    pub fn best_speed(&self, q: f64) -> Result<Performance> {
        match self {
            Machine::Overshot(o) => o.best_speed(q, None),
            Machine::Impulse(i) => i.perform(q, i.best_rpm()),
            Machine::Breast(b) => {
                let to_rpm = |u: f64| u / b.radius * 60.0 / std::f64::consts::TAU;
                let (lo, hi) = (to_rpm(RIM_SPEEDS.0), to_rpm(RIM_SPEEDS.1));
                let power = |n: f64| b.perform(q, n).map(|p| p.shaft_power).unwrap_or(0.0);
                b.perform(q, crate::numeric::maximise(power, lo, hi, 24))
            }
        }
    }

    /// A line naming the wheel for reports.
    pub fn describe(&self) -> String {
        let d = 2.0 * self.radius();
        match self {
            Machine::Overshot(o) => {
                format!("overshot {d:.3} m across with {} buckets", o.buckets.count)
            }
            Machine::Breast(b) => format!(
                "{} {d:.3} m across with {} paddles, water in at {:.0} degrees",
                self.kind().name(),
                b.paddles,
                b.entry.to_degrees()
            ),
            Machine::Impulse(_) => format!("{} {d:.3} m across", self.kind().name()),
        }
    }
}

/// Refuse a kind the machine builder cannot make.
pub fn buildable(kind: Kind) -> Result<()> {
    if kind == Kind::Screw {
        return Err(Error::spec(
            "an Archimedes screw is not a wheel: use the screw command",
        ));
    }
    Ok(())
}
