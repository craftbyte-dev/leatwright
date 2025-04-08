//! What goes into the hopper and what comes out of the sacks.
//!
//! Each product is a grain ground to a fineness: wholemeal keeps all the wheat, white flour
//! only the part that passes the dressing machine, and oatmeal is what is left of the oat once
//! the husk is shelled off. The energy is what the stones need per tonne of grain fed to them,
//! finer work taking more.

use crate::error::{positive, Error, Result};
use crate::units::POUND;

/// A product the stones can make.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Product {
    pub name: &'static str,
    pub grain: &'static str,
    /// Weight of a bushel of the clean grain, in pounds.
    pub bushel_lb: f64,
    /// Share of the grain's weight that ends up as the product.
    pub extraction: f64,
    /// Energy to grind a tonne of grain, in kWh.
    pub energy: f64,
    /// What the rest becomes.
    pub offal: &'static str,
}

/// The products, flour first.
pub const PRODUCTS: [Product; 8] = [
    Product {
        name: "wholemeal",
        grain: "wheat",
        bushel_lb: 62.0,
        extraction: 1.0,
        energy: 20.0,
        offal: "none",
    },
    Product {
        name: "brown-flour",
        grain: "wheat",
        bushel_lb: 62.0,
        extraction: 0.85,
        energy: 23.0,
        offal: "bran",
    },
    Product {
        name: "white-flour",
        grain: "wheat",
        bushel_lb: 62.0,
        extraction: 0.72,
        energy: 27.0,
        offal: "bran and sharps",
    },
    Product {
        name: "rye-meal",
        grain: "rye",
        bushel_lb: 58.0,
        extraction: 0.95,
        energy: 22.0,
        offal: "bran",
    },
    Product {
        name: "barley-meal",
        grain: "barley",
        bushel_lb: 52.0,
        extraction: 0.97,
        energy: 12.0,
        offal: "dust",
    },
    Product {
        name: "oatmeal",
        grain: "oats",
        bushel_lb: 40.0,
        extraction: 0.55,
        energy: 14.0,
        offal: "husk",
    },
    Product {
        name: "maize-meal",
        grain: "maize",
        bushel_lb: 60.0,
        extraction: 0.95,
        energy: 15.0,
        offal: "dust",
    },
    Product {
        name: "bean-meal",
        grain: "beans",
        bushel_lb: 64.0,
        extraction: 0.92,
        energy: 18.0,
        offal: "hulls",
    },
];

/// A product by name, or the first product of a grain named instead.
pub fn product(name: &str) -> Result<Product> {
    let key = name.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    PRODUCTS
        .iter()
        .find(|p| p.name == key)
        .or_else(|| PRODUCTS.iter().find(|p| p.grain == key))
        .copied()
        .ok_or_else(|| {
            let names: Vec<_> = PRODUCTS.iter().map(|p| p.name).collect();
            Error::range(format!(
                "no product called {name:?}; the products are {}",
                names.join(", ")
            ))
        })
}

/// A sack of 280 pounds, the miller's sack of flour.
pub const SACK: f64 = 280.0 * POUND;

/// What a pair of stones makes in a spell of work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    /// Grain ground, in kg.
    pub grain: f64,
    /// Bushels of it.
    pub bushels: f64,
    /// Product made, in kg.
    pub product: f64,
    /// Offal left over, in kg.
    pub offal: f64,
    /// Sacks of product.
    pub sacks: f64,
}

impl Product {
    /// The mass of a bushel of the grain in kg.
    pub fn bushel(&self) -> f64 {
        self.bushel_lb * POUND
    }

    /// What `hours` at `rate` kg of grain an hour make, sacked in sacks of `sack` kg.
    pub fn output(&self, rate: f64, hours: f64, sack: f64) -> Result<Output> {
        crate::error::not_negative("a grinding rate", rate)?;
        crate::error::not_negative("hours of work", hours)?;
        positive("a sack", sack)?;
        let grain = rate * hours;
        let product = grain * self.extraction;
        Ok(Output {
            grain,
            bushels: grain / self.bushel(),
            product,
            offal: grain - product,
            sacks: product / sack,
        })
    }
}
