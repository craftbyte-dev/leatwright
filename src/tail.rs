//! The tail water: the river below the wheel, which rises in flood and backs up into the
//! wheel pit.
//!
//! The river's level follows a rating, Q = a (h - h0)^b, with h0 the level at which it stops
//! flowing past the gauge. When the tail rises over the bottom of the wheel the fall is cut
//! by as much, and the buckets or paddles must also push their way through the water standing
//! in the pit, which drags at the rim. In a big flood the wheel stops altogether: "tail water"
//! has stopped more mills than drought.

use crate::error::{positive, Error, Result};
use crate::machine::Machine;
use crate::overshot::Performance;
use crate::units::RHO;

/// The drag coefficient of buckets and paddles moving through standing water.
pub const DRAG: f64 = 1.2;

/// The share of that drag a pitchback wheel suffers, its bottom turning with the tail flow.
pub const PITCHBACK_DRAG: f64 = 0.35;

/// A river's stage and discharge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rating {
    pub a: f64,
    pub b: f64,
    /// Level of zero flow.
    pub zero: f64,
}

impl Rating {
    /// A rating, checking its terms.
    pub fn new(a: f64, b: f64, zero: f64) -> Result<Rating> {
        positive("a rating's coefficient", a)?;
        if !(1.0..=3.5).contains(&b) {
            return Err(Error::range(format!(
                "a rating exponent of {b} is outside the 1 to 3.5 rivers show"
            )));
        }
        if !zero.is_finite() {
            return Err(Error::range("the level of zero flow must be a number"));
        }
        Ok(Rating { a, b, zero })
    }

    /// The level at flow `q`.
    pub fn level(&self, q: f64) -> f64 {
        self.zero + (q.max(0.0) / self.a).powf(1.0 / self.b)
    }

    /// The flow at level `h`.
    pub fn flow(&self, h: f64) -> f64 {
        if h <= self.zero {
            0.0
        } else {
            self.a * (h - self.zero).powf(self.b)
        }
    }
}

/// A wheel's working point with the tail standing `tail` high and the wheel's bottom at
/// `bottom`, the head water at `head_level`. The fall is cut to the head water less the tail
/// (or the wheel bottom, when the tail is below it), and the part of the wheel standing in the
/// tail drags at the rim. Returns zero power when the wheel no longer fits its fall.
pub fn working_in_tail(
    wheel: &Machine,
    q: f64,
    rpm: f64,
    head_level: f64,
    bottom: f64,
    width: f64,
    tail: f64,
) -> Result<Performance> {
    let submerged = (tail - bottom).max(0.0);
    // the tail cuts the clearance under the wheel first; once over the bottom the fall the
    // wheel can use ends at its bottom and the rest is lost
    let clearance = (bottom - tail).max(0.0);
    let fall = head_level - tail.max(bottom);
    let refit = match *wheel {
        Machine::Overshot(o) => crate::overshot::Overshot {
            head: fall + clearance,
            clearance,
            ..o
        }
        .checked()
        .map(Machine::Overshot),
        Machine::Breast(b) => crate::breast::Breast {
            head: fall + clearance,
            clearance,
            ..b
        }
        .checked()
        .map(Machine::Breast),
        Machine::Impulse(i) => crate::impulse::Impulse {
            head: (head_level - tail).max(1e-6),
            ..i
        }
        .checked()
        .map(Machine::Impulse),
    };
    let base = refit.and_then(|w| w.perform(q, rpm));
    let mut p = match base {
        Ok(p) => p,
        Err(_) => {
            let mut p = wheel.perform(q, rpm)?;
            p.weight_power = 0.0;
            p.jet_power = 0.0;
            p.shaft_power = 0.0;
            p.torque = 0.0;
            p.efficiency = 0.0;
            return Ok(p);
        }
    };
    if submerged > 0.0 {
        let u = p.rim_speed;
        let depth = submerged.min(wheel.radius());
        let share = match wheel {
            Machine::Overshot(o) if o.pitchback => PITCHBACK_DRAG,
            _ => 1.0,
        };
        let drag = 0.5 * RHO * DRAG * share * width * depth * u * u * u;
        p.shaft_power = (p.shaft_power - drag).max(0.0);
        p.torque = p.shaft_power / (std::f64::consts::TAU * rpm / 60.0);
        p.efficiency = p.shaft_power
            / (crate::units::RHO * crate::units::G * q * (head_level - tail.min(bottom)));
    }
    Ok(p)
}
