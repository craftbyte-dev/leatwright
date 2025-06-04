//! How an overshot wheel turns water into work.
//!
//! The water leaves the pentrough through the shuttle, falls to the buckets just past the top
//! and enters them at the jet's speed. Two things drive the wheel: the jet's push as the
//! buckets take it up to rim speed, and the weight of the water the buckets hold on the way
//! down, which spill some of it early as they tip. The rest of the fall, from where the water
//! leaves to the tail, is lost, and so is a little to the bearings.

use crate::bucket::{Buckets, Retention};
use crate::error::{fraction, not_negative, positive, Error, Result};
use crate::units::{G, RHO};
use std::f64::consts::TAU;

/// An overshot wheel set in its pit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Overshot {
    pub buckets: Buckets,
    /// Fall from the water in the pentrough to the tail water.
    pub head: f64,
    /// Height of the bottom of the wheel above the tail water.
    pub clearance: f64,
    /// Angle past the top at which the water meets the buckets, in radians.
    pub entry: f64,
    /// Angle between the jet and the rim's direction of travel, in radians.
    pub jet_angle: f64,
    /// Velocity coefficient of the shuttle opening.
    pub nozzle: f64,
    /// The share of shaft power the bearings and gudgeons let through.
    pub mechanical: f64,
    /// True for a pitchback wheel, fed just short of the top and turning back towards the
    /// pentrough, so its bottom moves with the tail water.
    pub pitchback: bool,
}

/// One working point of a wheel.
#[derive(Debug, Clone, PartialEq)]
pub struct Performance {
    pub rpm: f64,
    pub flow: f64,
    pub rim_speed: f64,
    pub jet_speed: f64,
    pub fill_ratio: f64,
    /// Share of the flow that would not fit in the buckets and spilled at entry.
    pub overflow: f64,
    /// Angle from the top where the buckets begin to spill.
    pub spill_start: Option<f64>,
    /// Power from the weight of held water, in watts.
    pub weight_power: f64,
    /// Power from the jet's push, in watts; negative when the rim outruns the jet.
    pub jet_power: f64,
    /// Power at the shaft after bearing losses, in watts.
    pub shaft_power: f64,
    pub torque: f64,
    /// Shaft power over the power in the water falling through the whole head.
    pub efficiency: f64,
}

impl Overshot {
    /// A wheel with the usual entry, jet and losses.
    pub fn new(buckets: Buckets, head: f64, clearance: f64) -> Result<Overshot> {
        Overshot {
            buckets,
            head,
            clearance,
            entry: 12f64.to_radians(),
            jet_angle: 20f64.to_radians(),
            nozzle: 0.95,
            mechanical: 0.97,
            pitchback: false,
        }
        .checked()
    }

    /// A pitchback wheel: the water dropped almost straight down onto the buckets just short
    /// of the top, so the jet pushes little, but the wheel's bottom turns with the tail water.
    pub fn pitchback(buckets: Buckets, head: f64, clearance: f64) -> Result<Overshot> {
        Overshot {
            entry: 5f64.to_radians(),
            jet_angle: 70f64.to_radians(),
            pitchback: true,
            ..Overshot::new(buckets, head, clearance)?
        }
        .checked()
    }

    /// Check the wheel fits its fall.
    pub fn checked(self) -> Result<Overshot> {
        positive("a head", self.head)?;
        not_negative("the clearance over the tail", self.clearance)?;
        fraction("a nozzle coefficient", self.nozzle)?;
        fraction("the mechanical efficiency", self.mechanical)?;
        if self.jet_head() < 0.0 {
            return Err(Error::range(format!(
                "a {:.2} m wheel {:.2} m above the tail stands above a {:.2} m head: it cannot be overshot",
                2.0 * self.buckets.radius,
                self.clearance,
                self.head
            )));
        }
        Ok(self)
    }

    /// The pentrough water level above the top of the wheel.
    pub fn jet_head(&self) -> f64 {
        self.head - self.clearance - 2.0 * self.buckets.radius
    }

    /// The jet's speed where it meets the buckets: it has fallen the jet head and the drop
    /// from the top of the rim to the entry point.
    pub fn jet_speed(&self) -> f64 {
        let drop = self.jet_head() + self.buckets.radius * (1.0 - self.entry.cos());
        self.nozzle * (2.0 * G * drop).sqrt()
    }

    /// How the buckets hold a flow at a speed.
    pub fn retention(&self, q: f64, rpm: f64) -> Result<Retention> {
        let fill = self.buckets.fill_area(q, rpm)?;
        self.buckets.retention(fill, self.entry, TAU * rpm / 60.0)
    }

    /// The wheel's working point at flow `q` and speed `rpm`.
    pub fn perform(&self, q: f64, rpm: f64) -> Result<Performance> {
        positive("a flow", q)?;
        positive("a turning speed", rpm)?;
        let b = &self.buckets;
        let omega = TAU * rpm / 60.0;
        let rim_speed = omega * b.radius;
        let jet_speed = self.jet_speed();
        let fill = b.fill_area(q, rpm)?;
        let ret = self.buckets.retention(fill, self.entry, omega)?;
        let per_second = b.count as f64 * rpm / 60.0;
        let weight_power = RHO * G * b.width * ret.work * per_second;
        let jet_power = RHO * q * rim_speed * (jet_speed * self.jet_angle.cos() - rim_speed);
        let shaft_power = ((weight_power + jet_power) * self.mechanical).max(0.0);
        Ok(Performance {
            rpm,
            flow: q,
            rim_speed,
            jet_speed,
            fill_ratio: fill / b.area(),
            overflow: ret.overflow / fill,
            spill_start: ret.spill_start,
            weight_power,
            jet_power,
            shaft_power,
            torque: shaft_power / omega,
            efficiency: shaft_power / (RHO * G * q * self.head),
        })
    }
}

/// The slowest and fastest rim speeds, in m/s, worth searching for an overshot wheel.
pub const RIM_SPEEDS: (f64, f64) = (0.4, 3.0);

/// The speed in rpm that gives a rim speed in m/s at a radius.
pub fn rpm_for_rim_speed(radius: f64, rim_speed: f64) -> f64 {
    rim_speed / radius * 60.0 / TAU
}

impl Overshot {
    /// The speed between `lo` and `hi` rpm that makes the most power from `q`, by golden
    /// section search, and the wheel's working point there. With no bounds given, the search
    /// spans rim speeds of 0.4 to 3 m/s.
    pub fn best_speed(&self, q: f64, bounds: Option<(f64, f64)>) -> Result<Performance> {
        let r = self.buckets.radius;
        let (lo, hi) = bounds.unwrap_or((
            rpm_for_rim_speed(r, RIM_SPEEDS.0),
            rpm_for_rim_speed(r, RIM_SPEEDS.1),
        ));
        positive("the slowest speed searched", lo)?;
        if hi <= lo {
            return Err(Error::range(
                "the fastest speed searched must be above the slowest",
            ));
        }
        let power = |n: f64| self.perform(q, n).map(|p| p.shaft_power).unwrap_or(0.0);
        self.perform(q, crate::numeric::maximise(power, lo, hi, 24))
    }

    /// The working points at a fixed speed for each of `flows`.
    pub fn curve(&self, rpm: f64, flows: &[f64]) -> Result<Vec<Performance>> {
        flows.iter().map(|&q| self.perform(q, rpm)).collect()
    }
}

impl Overshot {
    /// The mass of water the buckets carry at any moment at flow `q` and speed `rpm`, in kg:
    /// the held water summed over the buckets round the loaded side.
    pub fn water_carried(&self, q: f64, rpm: f64) -> Result<f64> {
        let ret = self.retention(q, rpm)?;
        let xs: Vec<f64> = ret.held.iter().map(|h| h.angle).collect();
        let areas: Vec<f64> = ret.held.iter().map(|h| h.area).collect();
        let b = &self.buckets;
        let mut area = 0.0;
        let mut theta = self.entry;
        while theta <= ret.empty {
            area += crate::numeric::interpolate(&xs, &areas, theta);
            theta += b.pitch();
        }
        Ok(area * b.width * RHO)
    }
}
