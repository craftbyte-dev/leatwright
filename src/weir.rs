//! Weirs: the thin plates a mill stream is gauged with and the masonry weirs that hold the
//! river up at a leat's head.
//!
//! Thin plate weirs follow the Kindsvater and Carter method of ISO 1438, which adds small
//! corrections to the width and head for viscosity and surface tension. Heads are measured
//! well upstream of the crest, where the surface has not begun to draw down.

use crate::error::{positive, Error, Result};
use crate::numeric::{interpolate, root_above};
use crate::units::G;

/// A weir and the measurements its formula needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Weir {
    /// A thin rectangular plate `width` wide in an approach channel `channel` wide, its crest
    /// `height` above the approach bed. When the widths match the sides are suppressed.
    Rectangular {
        width: f64,
        channel: f64,
        height: f64,
    },
    /// A thin plate V notch with the given included angle in degrees.
    VNotch { angle: f64 },
    /// A broad crest long enough for the flow to pass critical depth on it, such as a dressed
    /// stone sill or a mill's head weir. `cd` is 0.85 for a square upstream edge and up to
    /// 0.95 for a rounded one.
    BroadCrested { width: f64, cd: f64 },
    /// A Crump weir: a triangular profile, 1 in 2 upstream and 1 in 5 down, built across a
    /// river to gauge it, after ISO 4360.
    Crump { width: f64 },
}

/// The tail over head a Crump weir stands before its flow is reduced.
pub const CRUMP_MODULAR_LIMIT: f64 = 0.75;

/// Kindsvater and Carter's coefficients for a contracted rectangular notch, by the ratio of
/// notch width to channel width: the constant and slope of Ce against h/P, and the width
/// correction kb in metres.
const KC_RATIO: [f64; 7] = [0.0, 0.2, 0.4, 0.6, 0.8, 0.9, 1.0];
const KC_CONST: [f64; 7] = [0.587, 0.589, 0.591, 0.593, 0.596, 0.598, 0.602];
const KC_SLOPE: [f64; 7] = [-0.0023, -0.0018, 0.0018, 0.0100, 0.0300, 0.0450, 0.0750];
const KC_WIDTH: [f64; 7] = [0.0024, 0.0024, 0.0027, 0.0036, 0.0042, 0.0031, -0.0009];

/// The tail water over head ratio a broad crest can stand before its flow is reduced.
pub const MODULAR_LIMIT: f64 = 2.0 / 3.0;

/// The head correction for thin plate weirs in metres.
const KC_HEAD: f64 = 0.001;

/// V notch coefficients by included angle: the discharge coefficient and the head correction.
const V_ANGLE: [f64; 5] = [20.0, 45.0, 60.0, 90.0, 100.0];
const V_CE: [f64; 5] = [0.593, 0.581, 0.577, 0.578, 0.580];
const V_KH: [f64; 5] = [0.0028, 0.0018, 0.0012, 0.000_85, 0.0008];

impl Weir {
    /// A rectangular thin plate weir, checking its measurements.
    pub fn rectangular(width: f64, channel: f64, height: f64) -> Result<Weir> {
        positive("a weir width", width)?;
        positive("an approach channel width", channel)?;
        positive("a crest height", height)?;
        if width > channel * (1.0 + 1e-9) {
            return Err(Error::range(
                "a notch cannot be wider than its approach channel",
            ));
        }
        Ok(Weir::Rectangular {
            width,
            channel,
            height,
        })
    }

    /// A V notch, checking the angle lies in the range the coefficients cover.
    pub fn v_notch(angle: f64) -> Result<Weir> {
        if !(20.0..=100.0).contains(&angle) {
            return Err(Error::range(format!(
                "a V notch of {angle} degrees is outside the 20 to 100 the coefficients cover"
            )));
        }
        Ok(Weir::VNotch { angle })
    }

    /// A broad crested weir, checking the coefficient is a sensible one.
    pub fn broad_crested(width: f64, cd: f64) -> Result<Weir> {
        positive("a weir width", width)?;
        if !(0.7..=1.05).contains(&cd) {
            return Err(Error::range(format!(
                "a broad crest coefficient of {cd} is outside 0.7 to 1.05"
            )));
        }
        Ok(Weir::BroadCrested { width, cd })
    }

    /// The flow in m3/s over the weir with a free fall downstream, for head `h` over the crest.
    pub fn flow(&self, h: f64) -> f64 {
        if h <= 0.0 {
            return 0.0;
        }
        match *self {
            Weir::Rectangular {
                width,
                channel,
                height,
            } => {
                let ratio = (width / channel).min(1.0);
                let ce = interpolate(&KC_RATIO, &KC_CONST, ratio)
                    + interpolate(&KC_RATIO, &KC_SLOPE, ratio) * h / height;
                let be = width + interpolate(&KC_RATIO, &KC_WIDTH, ratio);
                ce * (2.0 / 3.0) * (2.0 * G).sqrt() * be * (h + KC_HEAD).powf(1.5)
            }
            Weir::VNotch { angle } => {
                let ce = interpolate(&V_ANGLE, &V_CE, angle);
                let he = h + interpolate(&V_ANGLE, &V_KH, angle);
                ce * (8.0 / 15.0)
                    * (2.0 * G).sqrt()
                    * (angle.to_radians() / 2.0).tan()
                    * he.powf(2.5)
            }
            Weir::BroadCrested { width, cd } => {
                cd * (2.0_f64 / 3.0).powf(1.5) * G.sqrt() * width * h.powf(1.5)
            }
            Weir::Crump { width } => {
                // the discharge coefficient falls a little at small heads
                let cd = 1.163 * (1.0 - 0.0003 / h).max(0.0).powf(1.5);
                cd * (2.0_f64 / 3.0).powf(1.5) * G.sqrt() * width * h.powf(1.5)
            }
        }
    }

    /// A Crump weir, checking its width.
    pub fn crump(width: f64) -> Result<Weir> {
        positive("a weir width", width)?;
        Ok(Weir::Crump { width })
    }

    /// The head over the crest that passes `q` with a free fall.
    pub fn head(&self, q: f64) -> Result<f64> {
        if q == 0.0 {
            return Ok(0.0);
        }
        positive("a flow", q)?;
        root_above("the head over the weir", |h| self.flow(h) - q, 0.0, 0.1)
    }

    /// The exponent of head in the free flow formula, which Villemonte's drowning rule uses.
    pub fn exponent(&self) -> f64 {
        match self {
            Weir::VNotch { .. } => 2.5,
            _ => 1.5,
        }
    }

    /// The flow with the tail water standing `tail` above the crest, by Villemonte's rule
    /// Qs = Q (1 - (h2/h1)^n)^0.385 for thin plates. A broad crest passes its free flow until
    /// the tail reaches its modular limit of two thirds of the head, then follows the same
    /// curve over what is left.
    pub fn drowned_flow(&self, h: f64, tail: f64) -> f64 {
        let free = self.flow(h);
        if tail <= 0.0 || free == 0.0 {
            return free;
        }
        let r = (tail / h).min(1.0);
        if let Weir::Crump { .. } = self {
            // the drowned flow factor of BS 3680 past the modular limit
            if r <= CRUMP_MODULAR_LIMIT {
                return free;
            }
            let f = 1.035 * (0.817 - r.powf(4.45)).max(0.0).powf(0.0647);
            return free * f.min(1.0);
        }
        let r = match self {
            Weir::BroadCrested { .. } => {
                if r <= MODULAR_LIMIT {
                    return free;
                }
                (r - MODULAR_LIMIT) / (1.0 - MODULAR_LIMIT)
            }
            _ => r,
        };
        free * (1.0 - r.powf(self.exponent())).max(0.0).powf(0.385)
    }

    /// The head over the crest that passes `q` with the tail `tail` above the crest.
    pub fn drowned_head(&self, q: f64, tail: f64) -> Result<f64> {
        if tail <= 0.0 {
            return self.head(q);
        }
        positive("a flow", q)?;
        let lo = tail * (1.0 + 1e-12);
        crate::numeric::root_above(
            "the drowned head over the weir",
            |h| self.drowned_flow(h, tail) - q,
            lo,
            tail + 0.1,
        )
    }

    /// The range of heads the formula was fitted over, and a note when `h` lies outside it.
    pub fn limits(&self, h: f64) -> Option<String> {
        match *self {
            Weir::Rectangular { height, .. } => {
                if h < 0.03 {
                    Some(format!(
                        "a head of {h:.3} m is under the 0.03 m a thin plate needs to spring clear"
                    ))
                } else if h / height > 2.5 {
                    Some(format!(
                        "head over crest height is {:.2}, over the 2.5 the method allows",
                        h / height
                    ))
                } else {
                    None
                }
            }
            Weir::VNotch { .. } => {
                if !(0.05..=0.6).contains(&h) {
                    Some(format!("a head of {h:.3} m is outside the 0.05 to 0.6 m a V notch is calibrated for"))
                } else {
                    None
                }
            }
            Weir::Crump { .. } => {
                if h < 0.03 {
                    Some(format!(
                        "a head of {h:.3} m is under the 0.03 m a Crump weir is rated for"
                    ))
                } else {
                    None
                }
            }
            Weir::BroadCrested { .. } => {
                if h < 0.06 {
                    Some(format!(
                        "a head of {h:.3} m is too low for a broad crest to read reliably"
                    ))
                } else {
                    None
                }
            }
        }
    }

    /// A short description for tables.
    pub fn describe(&self) -> String {
        match *self {
            Weir::Rectangular {
                width,
                channel,
                height,
            } => {
                if width >= channel * (1.0 - 1e-9) {
                    format!("full width thin plate {width:.3} m, crest {height:.3} m up")
                } else {
                    format!("rectangular notch {width:.3} m in a {channel:.3} m channel, crest {height:.3} m up")
                }
            }
            Weir::VNotch { angle } => format!("{angle} degree V notch"),
            Weir::BroadCrested { width, cd } => format!("broad crest {width:.3} m, Cd {cd}"),
            Weir::Crump { width } => format!("Crump weir {width:.3} m"),
        }
    }
}
