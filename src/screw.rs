//! Archimedes screws run as turbines on low falls.
//!
//! Water fills the buckets formed between neighbouring blades, the inner core and the trough,
//! and its weight turns the screw as the buckets slide down. A bucket holds water up to the
//! level at which it would spill over the top of the core into the bucket below, which is the
//! condition Rorres used to find the best proportions. Each bucket's volume is found here by
//! integrating over the space between two blades in coordinates that follow the helix.

use crate::error::{positive, Error, Result};
use crate::overshot::Performance;
use crate::units::{G, RHO};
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

/// The share of the water's power a well made screw keeps at its design flow, before the
/// losses that do not shrink with the flow.
pub const HYDRAULIC: f64 = 0.88;

/// Friction in the bearings, gearbox and water churning the trough, as a share of the power
/// at design flow; it stays the same as the flow falls, which is why a screw run slowly at
/// fixed speed loses efficiency.
pub const FIXED_LOSS: f64 = 0.06;

/// The fastest a screw of outside diameter `d` metres should turn, by Muysken's rule
/// n = 50 / d^(2/3) rpm: any faster and the water is flung up the trough.
pub fn top_speed(d: f64) -> f64 {
    50.0 / d.powf(2.0 / 3.0)
}

/// A screw set under a fall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrewSite {
    pub screw: Screw,
    pub head: f64,
    /// Gap between the blade tips and the trough.
    pub gap: f64,
}

impl ScrewSite {
    /// A screw under a fall with a trough gap.
    pub fn new(screw: Screw, head: f64, gap: f64) -> Result<ScrewSite> {
        positive("a head", head)?;
        crate::error::not_negative("a trough gap", gap)?;
        if gap >= 0.05 * screw.outer {
            return Err(Error::range(
                "a trough gap that wide is not a screw but a sieve",
            ));
        }
        Ok(ScrewSite { screw, head, gap })
    }

    /// The length of screw needed to climb the fall.
    pub fn length(&self) -> f64 {
        self.head / self.screw.incline.sin()
    }

    /// Turns of blade over that length.
    pub fn turns(&self) -> f64 {
        self.length() / self.screw.pitch
    }

    /// The flow the buckets carry full at `rpm`.
    pub fn capacity(&self, rpm: f64) -> f64 {
        self.screw.volume_per_turn() * rpm / 60.0
    }

    /// Water slipping past the blade tips, by Muysken's estimate 2.5 G D^1.5 m3/s for a gap of
    /// G metres in a screw of diameter D metres.
    pub fn leakage(&self) -> f64 {
        2.5 * self.gap * (2.0 * self.screw.outer).powf(1.5)
    }

    /// The speed at which the buckets just carry `q` with the leakage: what a variable speed
    /// screw is run at.
    pub fn matched_speed(&self, q: f64) -> f64 {
        ((q - self.leakage()).max(0.0)) * 60.0 / self.screw.volume_per_turn()
    }

    /// The working point at flow `q` and speed `rpm`. Water beyond what the buckets carry
    /// spills down over the core and does no work.
    pub fn perform(&self, q: f64, rpm: f64) -> Result<Performance> {
        positive("a flow", q)?;
        positive("a turning speed", rpm)?;
        let cap = self.capacity(rpm);
        let leak = self.leakage().min(q);
        let carried = (q - leak).min(cap);
        let design = self.capacity(top_speed(2.0 * self.screw.outer));
        let weight_power = RHO * G * self.head * carried * HYDRAULIC;
        let loss =
            FIXED_LOSS * RHO * G * self.head * design * (rpm / top_speed(2.0 * self.screw.outer));
        let shaft_power = (weight_power - loss).max(0.0);
        let omega = TAU * rpm / 60.0;
        Ok(Performance {
            rpm,
            flow: q,
            rim_speed: omega * self.screw.outer,
            jet_speed: 0.0,
            fill_ratio: (q - leak) / cap,
            overflow: (q - leak - carried) / q,
            spill_start: None,
            weight_power,
            jet_power: 0.0,
            shaft_power,
            torque: shaft_power / omega,
            efficiency: shaft_power / (RHO * G * q * self.head),
        })
    }
}
