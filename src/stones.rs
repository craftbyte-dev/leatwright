//! Millstones: a bedstone fixed below and a runner turning above it, the grain fed through the
//! runner's eye and ground as it works out to the skirt.
//!
//! Stones were run so their skirts moved at about eight metres a second, so a big stone turns
//! slower than a small one: a four foot pair near 125 rpm, a five foot pair near 100. A pair
//! can grind only so much for the face it has, and the power it takes is a small amount to
//! turn the runner empty plus the energy the grain needs to be broken.

use crate::error::{positive, Error, Result};
use std::f64::consts::PI;

/// The skirt speed stones are run at, in m/s, and the band either side millers kept within.
pub const RIM_SPEED: f64 = 8.0;
pub const RIM_SPEEDS: (f64, f64) = (6.5, 9.5);

/// Grain a pair can take per square metre of face at the usual skirt speed, in kg/h.
pub const FACE_RATE: f64 = 95.0;

/// The kinds of millstone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind {
    pub name: &'static str,
    /// Density of the built stone in kg/m3.
    pub density: f64,
    pub note: &'static str,
    /// Tonnes of grain ground between dressings.
    pub per_dressing: f64,
}

/// The depth a dressing takes off a runner's face, in metres.
pub const DRESSING_WEAR: f64 = 0.002;

/// The thinnest a runner may be worn before it is too light to grind and must be replaced.
pub const THINNEST_RUNNER: f64 = 0.15;

/// The stones found in mills, best for flour first.
pub const KINDS: [Kind; 4] = [
    Kind { name: "french-burr", density: 2350.0, note: "freshwater quartz from the Paris basin, built of pieces in plaster and hooped; the flour stone", per_dressing: 120.0 },
    Kind { name: "composition", density: 2300.0, note: "emery in cement, cast in the later nineteenth century", per_dressing: 90.0 },
    Kind { name: "peak", density: 2550.0, note: "Derbyshire millstone grit in one piece; for barley and oats", per_dressing: 40.0 },
    Kind { name: "cullin", density: 2700.0, note: "lava from the Rhine near Cologne; for meal", per_dressing: 60.0 },
];

/// A kind of stone by name.
pub fn kind(name: &str) -> Result<Kind> {
    let key = name.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    KINDS
        .iter()
        .find(|k| k.name == key || (key == "burr" && k.name == "french-burr"))
        .copied()
        .ok_or_else(|| {
            let names: Vec<_> = KINDS.iter().map(|k| k.name).collect();
            Error::range(format!(
                "no millstone called {name:?}; the kinds are {}",
                names.join(", ")
            ))
        })
}

/// A pair of stones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    pub kind: Kind,
    pub diameter: f64,
    /// Thickness of the runner, which wears thinner with every dressing.
    pub thickness: f64,
    /// Diameter of the eye.
    pub eye: f64,
}

impl Pair {
    /// A pair with an eye a quarter of the diameter.
    pub fn new(kind: Kind, diameter: f64, thickness: f64) -> Result<Pair> {
        positive("a stone's diameter", diameter)?;
        positive("a runner's thickness", thickness)?;
        if !(0.6..=2.2).contains(&diameter) {
            return Err(Error::range("millstones run from two to seven feet across"));
        }
        if thickness > 0.5 * diameter {
            return Err(Error::range("a runner that thick is a column, not a stone"));
        }
        Ok(Pair {
            kind,
            diameter,
            thickness,
            eye: diameter / 4.0,
        })
    }

    /// The grinding face, the eye left out.
    pub fn face(&self) -> f64 {
        PI / 4.0 * (self.diameter.powi(2) - self.eye.powi(2))
    }

    /// The runner's mass in kg.
    pub fn runner_mass(&self) -> f64 {
        self.face() * self.thickness * self.kind.density
    }

    /// The speed in rpm that runs the skirt at `rim_speed` m/s.
    pub fn speed_for(&self, rim_speed: f64) -> f64 {
        rim_speed * 60.0 / (PI * self.diameter)
    }

    /// Dressings a year for a pair grinding `tonnes` of grain a year.
    pub fn dressings(&self, tonnes: f64) -> f64 {
        tonnes.max(0.0) / self.kind.per_dressing
    }

    /// Years before the runner is worn down to the thinnest it can work at, grinding
    /// `tonnes` a year; `None` when it grinds nothing.
    pub fn runner_life(&self, tonnes: f64) -> Option<f64> {
        let a_year = self.dressings(tonnes) * DRESSING_WEAR;
        (a_year > 0.0).then(|| ((self.thickness - THINNEST_RUNNER).max(0.0)) / a_year)
    }

    /// The usual running speed.
    pub fn usual_speed(&self) -> f64 {
        self.speed_for(RIM_SPEED)
    }

    /// The skirt speed at `rpm`.
    pub fn rim_speed(&self, rpm: f64) -> f64 {
        PI * self.diameter * rpm / 60.0
    }

    /// The most grain the pair can take at `rpm`, in kg/h: more face and more speed grind
    /// more.
    pub fn capacity(&self, rpm: f64) -> f64 {
        FACE_RATE * self.face() * self.rim_speed(rpm) / RIM_SPEED
    }

    /// The power to turn the runner empty at `rpm`, in watts: bearing and air friction, which
    /// grow with the runner's size and speed.
    pub fn idle_power(&self, rpm: f64) -> f64 {
        350.0 * (self.diameter / 1.22).powi(2) * self.rim_speed(rpm) / RIM_SPEED
    }

    /// The power to grind `rate` kg/h of grain needing `energy` kWh a tonne, in watts.
    pub fn power_at(&self, rpm: f64, rate: f64, energy: f64) -> f64 {
        self.idle_power(rpm) + energy * rate
    }

    /// The rate in kg/h the pair grinds with `power` watts at `rpm`: what the power allows,
    /// up to what the face can take.
    pub fn rate_at(&self, rpm: f64, power: f64, energy: f64) -> Result<f64> {
        positive("the energy grain needs", energy)?;
        let spare = power - self.idle_power(rpm);
        if spare <= 0.0 {
            return Ok(0.0);
        }
        Ok((spare / energy).min(self.capacity(rpm)))
    }
}
