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
            Machine::Overshot(o) if o.pitchback => Kind::Pitchback,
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
                format!(
                    "{} {d:.3} m across with {} buckets",
                    self.kind().name(),
                    o.buckets.count
                )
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

/// Everything needed to build a wheel of any kind, in SI units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelBuild {
    pub kind: Kind,
    pub radius: f64,
    pub width: f64,
    /// Shroud or paddle depth.
    pub depth: f64,
    /// Buckets or paddles.
    pub count: usize,
    pub head: f64,
    pub clearance: f64,
    /// Entry angle from the top in degrees, for breast wheels.
    pub entry: Option<f64>,
    /// Gap round the paddles, for breast and impulse wheels.
    pub gap: Option<f64>,
    /// Bucket board start and lean, for overshot wheels.
    pub start: f64,
    pub lean: f64,
}

impl WheelBuild {
    /// A build with the usual board shape and no entry or gap given.
    pub fn new(kind: Kind, radius: f64, width: f64, head: f64) -> WheelBuild {
        WheelBuild {
            kind,
            radius,
            width,
            depth: 0.3,
            count: 40,
            head,
            clearance: 0.1,
            entry: None,
            gap: None,
            start: 0.4,
            lean: 0.8,
        }
    }

    /// The wheel this build describes.
    pub fn build(&self) -> Result<Machine> {
        buildable(self.kind)?;
        Ok(match self.kind {
            Kind::Overshot | Kind::Pitchback => {
                let b =
                    crate::bucket::Buckets::new(self.radius, self.depth, self.count, self.width)?
                        .shaped(self.start, self.lean)?;
                if self.kind == Kind::Pitchback {
                    Machine::Overshot(Overshot::pitchback(b, self.head, self.clearance)?)
                } else {
                    Machine::Overshot(Overshot::new(b, self.head, self.clearance)?)
                }
            }
            Kind::HighBreast | Kind::LowBreast => {
                let deg = self.entry.unwrap_or(if self.kind == Kind::HighBreast {
                    60.0
                } else {
                    110.0
                });
                let mut b = Breast::new(
                    self.radius,
                    self.depth,
                    self.width,
                    self.count,
                    self.head,
                    deg.to_radians(),
                )?;
                b.clearance = self.clearance;
                if let Some(g) = self.gap {
                    b.gap = g;
                }
                Machine::Breast(b.checked()?)
            }
            _ => {
                let mut i = if self.kind == Kind::Poncelet {
                    Impulse::poncelet(self.radius, self.width, self.depth, self.head)?
                } else {
                    Impulse::undershot(self.radius, self.width, self.depth, self.head)?
                };
                if let Some(g) = self.gap {
                    i.gap = g;
                }
                Machine::Impulse(i.checked()?)
            }
        })
    }
}
