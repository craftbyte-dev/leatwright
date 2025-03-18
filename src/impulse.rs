//! Undershot and Poncelet wheels, driven by the speed of the water rather than its weight.
//!
//! The water is let under a sluice and shoots along a close fitting race at the speed its head
//! gives it. Flat paddles take some of its momentum and the rest is wasted in splash; at best,
//! with the rim at half the jet's speed, they could take half its energy, and in practice
//! manage much less. Poncelet's curved blades let the water run up them and fall back, turning
//! its speed round, so they can take most of it. Water slipping under the blade tips past the
//! wheel does no work at all.

use crate::error::{fraction, not_negative, positive, Error, Result};
use crate::overshot::Performance;
use crate::units::{G, RHO};
use std::f64::consts::TAU;

/// The share of the ideal push flat paddles manage in a race, the rest lost to splash and to
/// water piling up behind them.
pub const FLAT_PADDLE: f64 = 0.8;

/// How fully a Poncelet blade turns the water's relative speed round.
pub const PONCELET_RETURN: f64 = 0.75;

/// An impulse wheel in its race.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Impulse {
    pub radius: f64,
    pub width: f64,
    /// Radial depth of the paddles or blades.
    pub depth: f64,
    /// Fall from the head water to the tail water, all of it turned into jet speed.
    pub head: f64,
    /// True for Poncelet's curved blades, false for flat paddles.
    pub curved: bool,
    /// Gap between the blade tips and the race floor.
    pub gap: f64,
    pub nozzle: f64,
    pub mechanical: f64,
}

impl Impulse {
    /// An undershot wheel with flat paddles.
    pub fn undershot(radius: f64, width: f64, depth: f64, head: f64) -> Result<Impulse> {
        Impulse {
            radius,
            width,
            depth,
            head,
            curved: false,
            gap: 0.02,
            nozzle: 0.9,
            mechanical: 0.97,
        }
        .checked()
    }

    /// A Poncelet wheel with curved blades.
    pub fn poncelet(radius: f64, width: f64, depth: f64, head: f64) -> Result<Impulse> {
        Impulse {
            radius,
            width,
            depth,
            head,
            curved: true,
            gap: 0.01,
            nozzle: 0.9,
            mechanical: 0.97,
        }
        .checked()
    }

    /// Check the measurements.
    pub fn checked(self) -> Result<Impulse> {
        positive("a wheel radius", self.radius)?;
        positive("a wheel width", self.width)?;
        positive("a blade depth", self.depth)?;
        positive("a head", self.head)?;
        not_negative("the gap under the blades", self.gap)?;
        fraction("a nozzle coefficient", self.nozzle)?;
        fraction("the mechanical efficiency", self.mechanical)?;
        if self.depth >= self.radius * 0.6 {
            return Err(Error::range("blades that deep leave no room for the arms"));
        }
        Ok(self)
    }

    /// The speed of the water in the race.
    pub fn jet_speed(&self) -> f64 {
        self.nozzle * (2.0 * G * self.head).sqrt()
    }

    /// The depth of the jet in the race for flow `q`.
    pub fn jet_depth(&self, q: f64) -> f64 {
        q / (self.width * self.jet_speed())
    }

    /// The speed in rpm that puts the rim at half the jet's speed, where an impulse wheel
    /// does best.
    pub fn best_rpm(&self) -> f64 {
        self.jet_speed() / 2.0 / self.radius * 60.0 / TAU
    }

    /// The wheel's working point at flow `q` and speed `rpm`.
    pub fn perform(&self, q: f64, rpm: f64) -> Result<Performance> {
        positive("a flow", q)?;
        positive("a turning speed", rpm)?;
        let omega = TAU * rpm / 60.0;
        let u = omega * self.radius;
        let v = self.jet_speed();
        let jet = self.jet_depth(q);
        if jet > self.depth {
            return Err(Error::range(format!(
                "a jet {jet:.3} m deep is deeper than the {:.3} m blades",
                self.depth
            )));
        }
        let slip = (self.gap / jet).min(1.0);
        let working = q * (1.0 - slip);
        let push = if self.curved {
            // the water runs up the blade as high as its relative speed carries it; a blade
            // too short for that spills it over the top and turns less of it back
            let run_up = (v - u).max(0.0).powi(2) / (2.0 * G);
            let held = if run_up > self.depth {
                self.depth / run_up
            } else {
                1.0
            };
            1.0 + PONCELET_RETURN * held
        } else {
            FLAT_PADDLE
        };
        let jet_power = RHO * working * u * (v - u) * push;
        let shaft_power = (jet_power * self.mechanical).max(0.0);
        Ok(Performance {
            rpm,
            flow: q,
            rim_speed: u,
            jet_speed: v,
            fill_ratio: jet / self.depth,
            overflow: slip,
            spill_start: None,
            weight_power: 0.0,
            jet_power,
            shaft_power,
            torque: shaft_power / omega,
            efficiency: shaft_power / (RHO * G * q * self.head),
        })
    }
}
