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
