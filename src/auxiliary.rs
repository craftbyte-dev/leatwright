//! The mill's other machines, driven from the same wheel: the sack hoist, flour dressers,
//! crushers and the rest, each taking power the stones might have had.

use crate::error::{positive, Error, Result};
use crate::units::G;

/// The share of a sack hoist's power that reaches the sack, through the slack belt, the
/// chain barrel and its bearings.
pub const HOIST_EFFICIENCY: f64 = 0.6;

/// A machine with the power it takes when running.
#[derive(Debug, Clone, PartialEq)]
pub struct Auxiliary {
    pub name: String,
    /// Power taken, in watts.
    pub power: f64,
}

/// Machines found in corn mills and the power each takes, in watts.
pub const PRESETS: [(&str, f64); 6] = [
    ("flour-dresser", 750.0),
    ("bolter", 400.0),
    ("smutter", 500.0),
    ("oat-crusher", 1500.0),
    ("jog-scry", 300.0),
    ("saw-bench", 3000.0),
];

/// The power to lift `load` kg at `speed` m/s with a sack hoist.
pub fn hoist_power(load: f64, speed: f64) -> Result<f64> {
    positive("a sack hoist's load", load)?;
    positive("a sack hoist's lifting speed", speed)?;
    Ok(load * G * speed / HOIST_EFFICIENCY)
}

impl Auxiliary {
    /// A machine from the presets by name.
    pub fn preset(name: &str) -> Result<Auxiliary> {
        let key = name.trim().to_ascii_lowercase().replace(' ', "-");
        PRESETS
            .iter()
            .find(|(n, _)| *n == key)
            .map(|&(n, p)| Auxiliary {
                name: n.to_string(),
                power: p,
            })
            .ok_or_else(|| {
                let names: Vec<_> = PRESETS.iter().map(|p| p.0).collect();
                Error::range(format!(
                    "no machine called {name:?}; give its power, or use sack-hoist or one of {}",
                    names.join(", ")
                ))
            })
    }
}

/// How the wheel's power is shared out.
#[derive(Debug, Clone, PartialEq)]
pub struct Budget {
    pub shaft: f64,
    pub gearing: f64,
    pub machines: f64,
    /// What is left for the stones.
    pub stones: f64,
}

/// Share `shaft` watts: the gearing loses `gear_loss` of it, the machines take theirs, and
/// what remains goes to the stones.
pub fn budget(shaft: f64, gear_loss: f64, machines: &[Auxiliary]) -> Budget {
    let gearing = shaft * gear_loss;
    let taken: f64 = machines.iter().map(|m| m.power).sum();
    Budget {
        shaft,
        gearing,
        machines: taken,
        stones: (shaft - gearing - taken).max(0.0),
    }
}
