//! Archimedes screws run as turbines on low falls.
//!
//! Water fills the buckets formed between neighbouring blades, the inner core and the trough,
//! and its weight turns the screw as the buckets slide down. A bucket holds water up to the
//! level at which it would spill over the top of the core into the bucket below, which is the
//! condition Rorres used to find the best proportions. Each bucket's volume is found here by
//! integrating over the space between two blades in coordinates that follow the helix.

use crate::error::{positive, Error, Result};
use std::f64::consts::{PI, TAU};

/// A screw's proportions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screw {
    /// Outside radius of the blades.
    pub outer: f64,
    /// Radius of the core.
    pub inner: f64,
    /// Axial length of one turn of a blade.
    pub pitch: f64,
    /// Number of blades.
    pub blades: usize,
    /// Angle of the axis to the horizontal, in radians.
    pub incline: f64,
}

/// Cells across the radius, round the turn and between the blades for the integration.
const CELLS: (usize, usize, usize) = (40, 240, 24);

impl Screw {
    /// A screw, checking its proportions.
    pub fn new(outer: f64, inner: f64, pitch: f64, blades: usize, incline: f64) -> Result<Screw> {
        positive("a screw's outer radius", outer)?;
        positive("a screw's core radius", inner)?;
        positive("a screw's pitch", pitch)?;
        if inner >= outer {
            return Err(Error::range(
                "a screw's core must be smaller than its blades",
            ));
        }
        if !(1..=6).contains(&blades) {
            return Err(Error::range("a screw has 1 to 6 blades"));
        }
        if !(0.0..=40f64.to_radians()).contains(&incline) {
            return Err(Error::range("a screw lies at up to 40 degrees"));
        }
        let s = Screw {
            outer,
            inner,
            pitch,
            blades,
            incline,
        };
        if s.lean() >= inner {
            return Err(Error::range(
                "the pitch is too coarse for that slope: the buckets cannot close over the core",
            ));
        }
        Ok(s)
    }

    /// Proportions after the usual practice: a core half the diameter and a pitch of 1.2
    /// diameters for three blades at 22 degrees.
    pub fn usual(diameter: f64) -> Result<Screw> {
        Screw::new(
            diameter / 2.0,
            diameter / 4.0,
            1.2 * diameter,
            3,
            22f64.to_radians(),
        )
    }

    /// The radius at which a blade's rise round the turn matches the axis's slope:
    /// pitch tan(incline) over 2 pi. A bucket only closes where the core is wider than this.
    pub fn lean(&self) -> f64 {
        self.pitch * self.incline.tan() / TAU
    }

    /// Height above the axis at the bottom of the trough of a point at radius `r`, angle
    /// `phi` round from the bottom and `t` along the bucket from its lower blade.
    fn height(&self, r: f64, phi: f64, t: f64) -> f64 {
        (self.pitch * phi / TAU + t) * self.incline.sin() - r * phi.cos() * self.incline.cos()
    }

    /// The angle round from the bottom of the crest over the core on a bucket's lower side.
    fn crest(&self) -> f64 {
        -PI + (self.lean() / self.inner).asin()
    }

    /// The level a bucket fills to: the crest of the core on its lower side.
    pub fn spill_level(&self) -> f64 {
        self.height(self.inner, self.crest(), 0.0)
    }

    /// The volume of water one bucket holds when filled to the spill level, by integration
    /// over one turn of the space between two neighbouring blades.
    pub fn bucket_volume(&self) -> f64 {
        let (nr, nphi, nt) = CELLS;
        let gap = self.pitch / self.blades as f64;
        let level = self.spill_level();
        let start = self.crest();
        let (dr, dphi, dt) = (
            (self.outer - self.inner) / nr as f64,
            TAU / nphi as f64,
            gap / nt as f64,
        );
        let mut v = 0.0;
        for i in 0..nr {
            let r = self.inner + (i as f64 + 0.5) * dr;
            for j in 0..nphi {
                let phi = start + (j as f64 + 0.5) * dphi;
                for k in 0..nt {
                    let t = (k as f64 + 0.5) * dt;
                    if self.height(r, phi, t) <= level {
                        v += r * dr * dphi * dt;
                    }
                }
            }
        }
        v
    }

    /// The water carried in one turn: a bucket from each blade.
    pub fn volume_per_turn(&self) -> f64 {
        self.blades as f64 * self.bucket_volume()
    }
}
