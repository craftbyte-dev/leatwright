//! Trash racks and fish screens across a leat or at the pentrough.
//!
//! Head lost through clean bars follows Kirschmer: h = beta (t/b)^(4/3) v^2/2g sin(alpha),
//! with t the bar thickness, b the clear gap and v the approach velocity. A screen that is
//! partly blinded by leaves loses more, roughly as if the approach velocity rose by the
//! blocked share. The protection classes give the bar gap and approach velocity a screen
//! should keep to for what it is meant to stop; regulators set their own figures and these
//! are a starting point for talks with them.

use crate::error::{fraction, positive, Error, Result};
use crate::units::G;

/// Bar shapes and Kirschmer's coefficient for each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bar {
    /// Flat bar with square ends, as most old racks are.
    Flat,
    /// Flat bar with a rounded upstream face.
    Rounded,
    /// Round bar.
    Round,
    /// Bar with a streamlined section.
    Streamlined,
}

impl Bar {
    /// Kirschmer's shape coefficient.
    pub fn beta(self) -> f64 {
        match self {
            Bar::Flat => 2.42,
            Bar::Rounded => 1.83,
            Bar::Round => 1.79,
            Bar::Streamlined => 0.76,
        }
    }

    /// Read a bar shape by name.
    pub fn parse(text: &str) -> Result<Bar> {
        match text.trim().to_ascii_lowercase().as_str() {
            "flat" => Ok(Bar::Flat),
            "rounded" => Ok(Bar::Rounded),
            "round" => Ok(Bar::Round),
            "streamlined" | "foil" => Ok(Bar::Streamlined),
            _ => Err(Error::Parse {
                what: "a bar shape (flat, rounded, round or streamlined)",
                text: text.to_string(),
            }),
        }
    }
}

/// What a screen is meant to keep out of the leat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Protection {
    pub name: &'static str,
    /// The widest clear gap between bars, in metres.
    pub max_gap: f64,
    /// The fastest approach velocity, in m/s.
    pub max_approach: f64,
    pub note: &'static str,
}

/// The protection classes, coarsest first.
pub const PROTECTION: [Protection; 4] = [
    Protection {
        name: "trash",
        max_gap: 0.050,
        max_approach: 1.0,
        note: "debris only, no fish protection",
    },
    Protection {
        name: "adult-fish",
        max_gap: 0.025,
        max_approach: 0.6,
        note: "adult trout and coarse fish",
    },
    Protection {
        name: "eels-and-smolts",
        max_gap: 0.0125,
        max_approach: 0.5,
        note: "migrating eels and salmon smolts",
    },
    Protection {
        name: "fry",
        max_gap: 0.003,
        max_approach: 0.15,
        note: "fry and elvers; a mesh rather than bars",
    },
];

/// A protection class by name.
pub fn protection(name: &str) -> Result<Protection> {
    let key = name.trim().to_ascii_lowercase();
    PROTECTION
        .iter()
        .find(|p| p.name == key)
        .copied()
        .ok_or_else(|| {
            let names: Vec<_> = PROTECTION.iter().map(|p| p.name).collect();
            Error::range(format!(
                "no protection class {name:?}; the classes are {}",
                names.join(", ")
            ))
        })
}

/// A screen of bars across a channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// Width across the channel.
    pub width: f64,
    /// Depth of water at the screen.
    pub depth: f64,
    pub bar: Bar,
    pub thickness: f64,
    /// Clear gap between bars.
    pub gap: f64,
    /// Angle of the bars to the horizontal, in degrees; 90 is upright.
    pub angle: f64,
}

impl Screen {
    /// A screen, checking its measurements.
    pub fn new(
        width: f64,
        depth: f64,
        bar: Bar,
        thickness: f64,
        gap: f64,
        angle: f64,
    ) -> Result<Screen> {
        positive("a screen width", width)?;
        positive("the depth at a screen", depth)?;
        positive("a bar thickness", thickness)?;
        positive("a gap between bars", gap)?;
        if !(15.0..=90.0).contains(&angle) {
            return Err(Error::range(
                "a screen's bars lie between 15 and 90 degrees to the horizontal",
            ));
        }
        Ok(Screen {
            width,
            depth,
            bar,
            thickness,
            gap,
            angle,
        })
    }

    /// The velocity of the water arriving at the screen.
    pub fn approach_velocity(&self, q: f64) -> f64 {
        q / (self.width * self.depth)
    }

    /// The share of the screen face that is open water.
    pub fn open_fraction(&self) -> f64 {
        self.gap / (self.gap + self.thickness)
    }

    /// The area of bars the water passes through: the face of an inclined screen is longer
    /// than the depth.
    pub fn face_area(&self) -> f64 {
        self.width * self.depth / self.angle.to_radians().sin()
    }

    /// The number of bars across the width.
    pub fn bars(&self) -> usize {
        (self.width / (self.gap + self.thickness)).ceil() as usize
    }

    /// The head lost through the screen at flow `q` with `blocked` of it blinded.
    pub fn head_loss(&self, q: f64, blocked: f64) -> Result<f64> {
        fraction("the blocked share of a screen", blocked)?;
        if blocked >= 0.95 {
            return Err(Error::range("a screen that blocked passes no water"));
        }
        let v = self.approach_velocity(q) / (1.0 - blocked);
        Ok(
            self.bar.beta() * (self.thickness / self.gap).powf(4.0 / 3.0) * v * v / (2.0 * G)
                * self.angle.to_radians().sin(),
        )
    }

    /// The narrowest screen of these bars that keeps `q` within the approach velocity a
    /// protection class allows, with its gap set to the class's widest.
    pub fn sized_for(
        q: f64,
        depth: f64,
        p: &Protection,
        bar: Bar,
        thickness: f64,
        angle: f64,
    ) -> Result<Screen> {
        positive("a flow", q)?;
        positive("the depth at a screen", depth)?;
        let width = q / (p.max_approach * depth);
        Screen::new(width, depth, bar, thickness, p.max_gap, angle)
    }

    /// The ways this screen falls short of a protection class.
    pub fn shortfalls(&self, q: f64, p: &Protection) -> Vec<String> {
        let mut out = Vec::new();
        if self.gap > p.max_gap * (1.0 + 1e-9) {
            out.push(format!(
                "the {:.1} mm gap is wider than the {:.1} mm {} needs",
                self.gap * 1e3,
                p.max_gap * 1e3,
                p.name
            ));
        }
        let v = self.approach_velocity(q);
        if v > p.max_approach * (1.0 + 1e-9) {
            out.push(format!(
                "water arrives at {v:.2} m/s, over the {:.2} m/s {} allows",
                p.max_approach, p.name
            ));
        }
        out
    }
}
