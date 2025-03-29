//! Mill gearing: the pit wheel on the wheelshaft, the wallower and great spur wheel on the
//! upright shaft, and a stone nut for each pair of stones.
//!
//! Gears are reckoned by their circular pitch, the distance from tooth to tooth along the
//! pitch circle, as millwrights mark them out. Two gears mesh only at the same pitch. A pair
//! "hunts" when its tooth counts share no factor, so every cog meets every tooth of the other
//! in turn and wear spreads evenly; old millwrights always added or took off a cog to make it so.

use crate::error::{positive, Error, Result};
use crate::numeric::gcd;
use std::f64::consts::PI;

/// A toothed wheel.
#[derive(Debug, Clone, PartialEq)]
pub struct Gear {
    pub name: String,
    pub teeth: u32,
    /// Circular pitch.
    pub pitch: f64,
}

impl Gear {
    /// A gear, checking its teeth and pitch.
    pub fn new(name: &str, teeth: u32, pitch: f64) -> Result<Gear> {
        positive("a gear's pitch", pitch)?;
        if !(6..=400).contains(&teeth) {
            return Err(Error::range(format!(
                "{name} cannot have {teeth} teeth: use 6 to 400"
            )));
        }
        Ok(Gear {
            name: name.to_string(),
            teeth,
            pitch,
        })
    }

    /// The pitch circle's diameter.
    pub fn pitch_diameter(&self) -> f64 {
        self.teeth as f64 * self.pitch / PI
    }
}

/// One gear driving another.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub driver: Gear,
    pub driven: Gear,
}

impl Mesh {
    /// A mesh; the two must share a pitch.
    pub fn new(driver: Gear, driven: Gear) -> Result<Mesh> {
        if (driver.pitch - driven.pitch).abs() > 1e-6 * driver.pitch {
            return Err(Error::spec(format!(
                "{} and {} have different pitches and cannot mesh",
                driver.name, driven.name
            )));
        }
        Ok(Mesh { driver, driven })
    }

    /// How many times faster the driven gear turns than the driver.
    pub fn step_up(&self) -> f64 {
        self.driver.teeth as f64 / self.driven.teeth as f64
    }

    /// True when the tooth counts share no factor.
    pub fn hunts(&self) -> bool {
        gcd(self.driver.teeth as u64, self.driven.teeth as u64) == 1
    }

    /// Turns of the driver before the same pair of teeth meet again.
    pub fn turns_to_repeat(&self) -> u64 {
        let (a, b) = (self.driver.teeth as u64, self.driven.teeth as u64);
        b / gcd(a, b)
    }

    /// Distance between the shafts' centres.
    pub fn centres(&self) -> f64 {
        (self.driver.pitch_diameter() + self.driven.pitch_diameter()) / 2.0
    }

    /// Speed of the teeth along the pitch circle with the driver at `rpm`, in m/s.
    pub fn pitch_line_speed(&self, rpm: f64) -> f64 {
        PI * self.driver.pitch_diameter() * rpm / 60.0
    }
}

/// Gears in series from the wheelshaft to a stone spindle.
#[derive(Debug, Clone, PartialEq)]
pub struct Train {
    pub meshes: Vec<Mesh>,
}

/// One shaft in a train.
#[derive(Debug, Clone, PartialEq)]
pub struct Shaft {
    pub gear: String,
    pub rpm: f64,
}

impl Train {
    /// A train; it needs a mesh.
    pub fn new(meshes: Vec<Mesh>) -> Result<Train> {
        if meshes.is_empty() {
            return Err(Error::spec("a train needs at least one pair of gears"));
        }
        Ok(Train { meshes })
    }

    /// The usual corn mill train: pit wheel to wallower, great spur wheel to stone nut.
    pub fn corn_mill(
        pit: u32,
        wallower: u32,
        spur: u32,
        nut: u32,
        pitch: f64,
        spur_pitch: f64,
    ) -> Result<Train> {
        Train::new(vec![
            Mesh::new(
                Gear::new("pit wheel", pit, pitch)?,
                Gear::new("wallower", wallower, pitch)?,
            )?,
            Mesh::new(
                Gear::new("great spur wheel", spur, spur_pitch)?,
                Gear::new("stone nut", nut, spur_pitch)?,
            )?,
        ])
    }

    /// How many times faster the last shaft turns than the first.
    pub fn step_up(&self) -> f64 {
        self.meshes.iter().map(Mesh::step_up).product()
    }

    /// The speed of each driven gear's shaft with the first driver at `rpm`.
    pub fn speeds(&self, rpm: f64) -> Vec<Shaft> {
        let mut n = rpm;
        let mut out = vec![Shaft {
            gear: self.meshes[0].driver.name.clone(),
            rpm,
        }];
        for m in &self.meshes {
            n *= m.step_up();
            out.push(Shaft {
                gear: m.driven.name.clone(),
                rpm: n,
            });
        }
        out
    }

    /// The meshes that do not hunt.
    pub fn not_hunting(&self) -> Vec<&Mesh> {
        self.meshes.iter().filter(|m| !m.hunts()).collect()
    }
}
