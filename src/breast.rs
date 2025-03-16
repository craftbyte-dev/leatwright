//! Breast wheels: paddles turning in a close fitting curved breast of masonry or iron, the
//! water let in over a sill above (high breast) or below (low breast) the axle.
//!
//! The water's weight does the work between the entry and the bottom of the breast, the jet
//! over the sill adds a little push, and some water escapes through the gap between the paddle
//! tips and the breast, falling past the wheel without working. A gap of a centimetre or two
//! costs a few per cent; a worn breast with five centimetres costs a great deal.

use crate::error::{fraction, not_negative, positive, Error, Result};
use crate::overshot::Performance;
use crate::units::{G, RHO};
use std::f64::consts::{PI, TAU};

/// The discharge coefficient of the gap round a paddle.
pub const GAP_COEFFICIENT: f64 = 0.6;

/// A breast wheel set in its breast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Breast {
    pub radius: f64,
    /// Radial depth of the paddles.
    pub depth: f64,
    pub width: f64,
    pub paddles: usize,
    /// Fall from the head water to the tail water.
    pub head: f64,
    /// Angle from the top at which water enters, in radians: under a right angle for a high
    /// breast, over one for a low breast.
    pub entry: f64,
    /// Height of the bottom of the paddles above the tail water.
    pub clearance: f64,
    /// Gap between paddle tips and the breast.
    pub gap: f64,
    pub nozzle: f64,
    pub mechanical: f64,
}

impl Breast {
    /// A breast wheel with the usual sill, gap and losses.
    pub fn new(
        radius: f64,
        depth: f64,
        width: f64,
        paddles: usize,
        head: f64,
        entry: f64,
    ) -> Result<Breast> {
        Breast {
            radius,
            depth,
            width,
            paddles,
            head,
            entry,
            clearance: 0.05,
            gap: 0.015,
            nozzle: 0.95,
            mechanical: 0.97,
        }
        .checked()
    }

    /// Check the wheel fits its fall.
    pub fn checked(self) -> Result<Breast> {
        positive("a wheel radius", self.radius)?;
        positive("a paddle depth", self.depth)?;
        positive("a wheel width", self.width)?;
        positive("a head", self.head)?;
        not_negative("the gap round the paddles", self.gap)?;
        not_negative("the clearance over the tail", self.clearance)?;
        fraction("a nozzle coefficient", self.nozzle)?;
        fraction("the mechanical efficiency", self.mechanical)?;
        if !(8..=120).contains(&self.paddles) {
            return Err(Error::range("a breast wheel has 8 to 120 paddles"));
        }
        if !(0.2..PI * 0.85).contains(&self.entry) {
            return Err(Error::range(
                "water enters a breast wheel between 11 and 153 degrees from the top",
            ));
        }
        if self.depth >= self.radius * 0.6 {
            return Err(Error::range("paddles that deep leave no room for the arms"));
        }
        if self.sill_head() <= 0.0 {
            return Err(Error::range(format!(
                "the entry stands {:.2} m above the tail, over the {:.2} m head",
                self.entry_height() + self.clearance,
                self.head
            )));
        }
        Ok(self)
    }

    /// Height of the entry point above the bottom of the wheel.
    pub fn entry_height(&self) -> f64 {
        self.radius * (1.0 + self.entry.cos())
    }

    /// The head water above the entry point, which drives the water over the sill.
    pub fn sill_head(&self) -> f64 {
        self.head - self.clearance - self.entry_height()
    }

    /// True when the water enters above the axle.
    pub fn is_high(&self) -> bool {
        self.entry < PI / 2.0
    }

    /// The section of one cell between paddles and breast.
    pub fn cell_area(&self) -> f64 {
        PI * (self.radius.powi(2) - (self.radius - self.depth).powi(2)) / self.paddles as f64
    }

    /// The flow escaping round the paddles: each gap passes water under the difference in
    /// level between neighbouring cells, the fall of the breast over one paddle's spacing.
    pub fn leakage(&self) -> f64 {
        let cells = ((PI - self.entry) / (TAU / self.paddles as f64)).max(1.0);
        let step = self.entry_height() / cells;
        let perimeter = self.width + 2.0 * self.depth;
        GAP_COEFFICIENT * self.gap * perimeter * (2.0 * G * step).sqrt()
    }

    /// The wheel's working point at flow `q` and speed `rpm`.
    pub fn perform(&self, q: f64, rpm: f64) -> Result<Performance> {
        positive("a flow", q)?;
        positive("a turning speed", rpm)?;
        let omega = TAU * rpm / 60.0;
        let rim_speed = omega * self.radius;
        let jet_speed = self.nozzle * (2.0 * G * self.sill_head()).sqrt();
        let fill = q / (self.width * self.paddles as f64 * rpm / 60.0);
        let fill_ratio = fill / self.cell_area();
        let leak = self.leakage().min(q);
        // water over the paddle tops runs straight down the breast too
        let over = if fill_ratio > 1.0 {
            q * (1.0 - 1.0 / fill_ratio)
        } else {
            0.0
        };
        let held = (q - leak - over).max(0.0);
        // the water's centre stands half its depth in the cell above the breast
        let water_depth = self.depth * fill_ratio.min(1.0);
        let fall = (self.entry_height() - water_depth / 2.0).max(0.0);
        let weight_power = RHO * G * held * fall;
        let jet_power = RHO * q * rim_speed * (jet_speed - rim_speed);
        let shaft_power = ((weight_power + jet_power) * self.mechanical).max(0.0);
        Ok(Performance {
            rpm,
            flow: q,
            rim_speed,
            jet_speed,
            fill_ratio,
            overflow: (leak + over) / q,
            spill_start: None,
            weight_power,
            jet_power,
            shaft_power,
            torque: shaft_power / omega,
            efficiency: shaft_power / (RHO * G * q * self.head),
        })
    }
}
