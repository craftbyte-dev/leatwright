//! The wheelshaft: the great timber or iron axle that carries the wheel and the pit wheel on
//! its gudgeons and takes the wheel's torque to the gearing.
//!
//! It is sized for bending under the weight of the wheel, its water and the pit wheel,
//! together with the torque it carries, by the two classical rules: greatest shear and
//! greatest normal stress, taking whichever needs the thicker shaft.

use crate::error::{positive, Error, Result};
use crate::units::G;
use std::f64::consts::PI;

/// A material a shaft is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShaftMaterial {
    pub name: &'static str,
    /// Working bending stress in pascals.
    pub bending: f64,
    /// Working shear stress in pascals.
    pub shear: f64,
    /// Young's modulus in pascals.
    pub modulus: f64,
    pub density: f64,
}

/// The shaft materials, oldest first.
pub const SHAFT_MATERIALS: [ShaftMaterial; 4] = [
    ShaftMaterial {
        name: "oak",
        bending: 8.0e6,
        shear: 1.2e6,
        modulus: 10.0e9,
        density: 720.0,
    },
    ShaftMaterial {
        name: "cast-iron",
        bending: 20.0e6,
        shear: 15.0e6,
        modulus: 100.0e9,
        density: 7200.0,
    },
    ShaftMaterial {
        name: "wrought-iron",
        bending: 60.0e6,
        shear: 45.0e6,
        modulus: 190.0e9,
        density: 7700.0,
    },
    ShaftMaterial {
        name: "steel",
        bending: 80.0e6,
        shear: 55.0e6,
        modulus: 205.0e9,
        density: 7850.0,
    },
];

/// A shaft material by name.
pub fn shaft_material(name: &str) -> Result<ShaftMaterial> {
    let key = name.trim().to_ascii_lowercase().replace(' ', "-");
    SHAFT_MATERIALS
        .iter()
        .find(|m| m.name == key)
        .copied()
        .ok_or_else(|| {
            let names: Vec<_> = SHAFT_MATERIALS.iter().map(|m| m.name).collect();
            Error::range(format!(
                "no shaft material {name:?}; the materials are {}",
                names.join(", ")
            ))
        })
}

/// What the shaft carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loading {
    /// Distance between the gudgeons.
    pub span: f64,
    /// Distance from the nearer gudgeon to the wheel's middle.
    pub offset: f64,
    /// Mass hung on the shaft: wheel, water and pit wheel, in kg.
    pub mass: f64,
    /// Torque carried, in N m.
    pub torque: f64,
}

/// A shaft sized for a loading.
#[derive(Debug, Clone, PartialEq)]
pub struct Sizing {
    pub bending_moment: f64,
    pub torque: f64,
    /// Diameter by the greatest shear stress rule.
    pub by_shear: f64,
    /// Diameter by the greatest normal stress rule.
    pub by_normal: f64,
    /// The diameter to use: the larger of the two.
    pub diameter: f64,
    /// Sag under the wheel at that diameter.
    pub deflection: f64,
    /// Load on each gudgeon, in newtons: nearer and further.
    pub reactions: (f64, f64),
}

impl Loading {
    /// A loading, checking it.
    pub fn new(span: f64, offset: f64, mass: f64, torque: f64) -> Result<Loading> {
        positive("the span between gudgeons", span)?;
        crate::error::not_negative("the mass on the shaft", mass)?;
        crate::error::not_negative("the torque", torque)?;
        if !(0.0..=span).contains(&offset) {
            return Err(Error::range("the wheel must hang between the gudgeons"));
        }
        Ok(Loading {
            span,
            offset,
            mass,
            torque,
        })
    }

    /// The greatest bending moment, under the wheel.
    pub fn bending_moment(&self) -> f64 {
        let w = self.mass * G;
        w * self.offset * (self.span - self.offset) / self.span
    }

    /// The shaft of `m` this loading needs.
    pub fn size(&self, m: &ShaftMaterial) -> Sizing {
        let bm = self.bending_moment();
        let t = self.torque;
        let equivalent = (bm * bm + t * t).sqrt();
        let by_shear = (16.0 / (PI * m.shear) * equivalent).cbrt();
        let by_normal = (16.0 / (PI * m.bending) * (bm + equivalent)).cbrt();
        let diameter = by_shear.max(by_normal);
        let i = PI * diameter.powi(4) / 64.0;
        let w = self.mass * G;
        let (a, b, l) = (self.offset, self.span - self.offset, self.span);
        let deflection = w * a * a * b * b / (3.0 * m.modulus * i * l);
        Sizing {
            bending_moment: bm,
            torque: t,
            by_shear,
            by_normal,
            diameter,
            deflection,
            reactions: (w * b / l, w * a / l),
        }
    }
}

/// How a wheel is built, for its weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    /// Oak arms and shrouds, elm or deal bucket boards.
    Timber,
    /// Cast iron shrouds and arms with plate buckets, as wheels were built after about 1800.
    Iron,
}

impl Build {
    /// Read a build by name.
    pub fn parse(text: &str) -> Result<Build> {
        match text.trim().to_ascii_lowercase().as_str() {
            "timber" | "wood" | "oak" => Ok(Build::Timber),
            "iron" | "cast-iron" => Ok(Build::Iron),
            _ => Err(Error::Parse {
                what: "a build (timber or iron)",
                text: text.to_string(),
            }),
        }
    }
}

/// An estimate of a bucket wheel's own mass in kg from its size and build: two shrouds, the
/// sole, the bucket boards and two sets of arms.
pub fn wheel_mass(b: &crate::bucket::Buckets, build: Build) -> f64 {
    let ring = PI * (b.radius.powi(2) - b.sole().powi(2));
    let board = b.depth * (1.0 + b.lean);
    let arms = ((b.radius * 4.0).round() as usize).max(6) as f64;
    let (shroud_t, plate_t, arm_area, frame_density, plate_density) = match build {
        Build::Timber => (0.075, 0.038, 0.2 * 0.15, 720.0, 600.0),
        Build::Iron => (0.016, 0.005, 0.004, 7200.0, 7850.0),
    };
    let shrouds = 2.0 * ring * shroud_t * frame_density;
    let sole = 2.0 * PI * b.sole() * b.width * plate_t * plate_density;
    let boards = b.count as f64 * board * b.width * plate_t * plate_density;
    let arm_mass = 2.0 * arms * b.sole() * arm_area * frame_density;
    shrouds + sole + boards + arm_mass
}

/// The bearing pressure on a gudgeon of `diameter` and `length` carrying `load` newtons, in
/// pascals: the load over the projected area.
pub fn gudgeon_pressure(load: f64, diameter: f64, length: f64) -> f64 {
    load / (diameter * length)
}

/// The most a slow iron gudgeon in a greased brass should be asked to carry, in pascals.
pub const GUDGEON_PRESSURE: f64 = 3.0e6;

/// Power lost to friction in the gudgeons, in watts: the weight they carry times the
/// coefficient of friction acting at the gudgeons' radius.
pub fn gudgeon_loss(weight: f64, radius: f64, rpm: f64, friction: f64) -> f64 {
    friction * weight * radius * std::f64::consts::TAU * rpm / 60.0
}
