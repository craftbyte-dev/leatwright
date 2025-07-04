//! The wheel's inertia: how long it takes to come up to speed when the sluice is drawn, and
//! how long it runs on when it is shut.
//!
//! The rim, buckets and sole lie near the rim, the arms run from the axle to the sole like
//! rods; together they make a great flywheel, which is why a mill runs evenly but takes its
//! time to start.

use crate::bom;
use crate::bucket::Buckets;
use crate::error::{positive, Result};
use crate::overshot::Overshot;
use crate::shaft::Build;
use std::f64::consts::TAU;

/// The moment of inertia of a bucket wheel about its axle, in kg m2: the rim's parts at the
/// middle of the shrouds, the arms as rods from the axle.
pub fn wheel_inertia(b: &Buckets, build: Build) -> Result<f64> {
    let lines = bom::bill(b, build)?;
    let rim_radius = b.radius - b.depth / 2.0;
    let mut i = 0.0;
    for l in &lines {
        i += match l.part {
            "arms" => l.mass * b.sole() * b.sole() / 3.0,
            "bolts" => 0.0,
            _ => l.mass * rim_radius * rim_radius,
        };
    }
    Ok(i)
}

/// Seconds for a free wheel to come up from rest to `target` rpm at flow `q`, with the water
/// carried adding its own inertia, by stepping its speed up through the torque the water gives.
pub fn spin_up(w: &Overshot, q: f64, target: f64, inertia: f64) -> Result<f64> {
    positive("the speed to reach", target)?;
    positive("an inertia", inertia)?;
    let water = w.water_carried(q, target)?;
    let rc = w.buckets.radius - w.buckets.depth / 2.0;
    let total = inertia + water * rc * rc;
    let steps = 60;
    let mut t = 0.0;
    for k in 0..steps {
        // the torque at the middle of each step of speed
        let n = target * (k as f64 + 0.5) / steps as f64;
        let p = w.perform(q, n)?;
        let torque = p.shaft_power / (TAU * n / 60.0);
        if torque <= 0.0 {
            return Err(crate::error::Error::range(format!(
                "the wheel runs away no faster than {n:.1} rpm with that flow"
            )));
        }
        let dw = TAU * target / 60.0 / steps as f64;
        t += total * dw / torque;
    }
    Ok(t)
}

/// Seconds for a wheel at `rpm` to coast to rest against a steady friction torque.
pub fn coast_down(inertia: f64, rpm: f64, friction_torque: f64) -> Result<f64> {
    positive("a friction torque", friction_torque)?;
    Ok(inertia * TAU * rpm / 60.0 / friction_torque)
}
