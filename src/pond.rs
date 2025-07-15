//! The millpond: water stored overnight to grind with by day when the stream alone is too
//! small.
//!
//! A pond is described by the area of its water surface at a few levels, from its floor up to
//! the crest of its bywash weir, over which it overflows when full. Storage between two levels
//! is the area integrated up the levels.

use crate::error::{positive, Error, Result};
use crate::numeric::{check_rising, interpolate};
use crate::weir::Weir;

/// A millpond.
#[derive(Debug, Clone, PartialEq)]
pub struct Pond {
    /// Levels of the surveyed contours, rising, from the floor.
    pub levels: Vec<f64>,
    /// Water surface area at each level.
    pub areas: Vec<f64>,
    /// The bywash weir the pond overflows by, its crest at the top level.
    pub bywash: Weir,
}

impl Pond {
    /// A pond from a table of levels and areas.
    pub fn new(levels: Vec<f64>, areas: Vec<f64>, bywash: Weir) -> Result<Pond> {
        check_rising("the pond's levels", &levels)?;
        if levels.len() < 2 || areas.len() != levels.len() {
            return Err(Error::spec(
                "a pond needs two or more levels, each with an area",
            ));
        }
        if areas.iter().any(|a| !(a.is_finite() && *a >= 0.0)) {
            return Err(Error::spec("a pond's areas must be zero or more"));
        }
        if areas.windows(2).any(|w| w[1] < w[0]) {
            return Err(Error::spec(
                "a pond's area cannot shrink as the water rises",
            ));
        }
        if *areas.last().unwrap() <= 0.0 {
            return Err(Error::spec("a pond needs some area at its top level"));
        }
        Ok(Pond {
            levels,
            areas,
            bywash,
        })
    }

    /// A pond with a level floor and banks sloping `side` horizontal to one vertical: the
    /// surface `area` at the crest, `depth` deep, squarish in plan.
    pub fn prismatic(floor: f64, depth: f64, area: f64, side: f64, bywash: Weir) -> Result<Pond> {
        positive("a pond's depth", depth)?;
        positive("a pond's area", area)?;
        crate::error::not_negative("a pond's bank slope", side)?;
        let top_side = area.sqrt();
        let bottom_side = top_side - 2.0 * side * depth;
        if bottom_side <= 0.0 {
            return Err(Error::range(
                "banks that flat meet before the floor: the pond would be a V",
            ));
        }
        let n = 6;
        let levels: Vec<f64> = (0..=n)
            .map(|i| floor + depth * i as f64 / n as f64)
            .collect();
        let areas: Vec<f64> = (0..=n)
            .map(|i| (bottom_side + 2.0 * side * depth * i as f64 / n as f64).powi(2))
            .collect();
        Pond::new(levels, areas, bywash)
    }

    /// The floor level.
    pub fn floor(&self) -> f64 {
        self.levels[0]
    }

    /// The crest of the bywash, the pond's top water level.
    pub fn crest(&self) -> f64 {
        *self.levels.last().unwrap()
    }

    /// The water surface area at `level`.
    pub fn area(&self, level: f64) -> f64 {
        interpolate(&self.levels, &self.areas, level)
    }

    /// Water stored below `level`, from the floor. Above the crest the top area carries on.
    pub fn storage(&self, level: f64) -> f64 {
        let mut v = 0.0;
        for i in 0..self.levels.len() - 1 {
            let (z0, z1) = (self.levels[i], self.levels[i + 1]);
            if level <= z0 {
                break;
            }
            let top = level.min(z1);
            v += 0.5 * (self.areas[i] + self.area(top)) * (top - z0);
        }
        if level > self.crest() {
            v += self.areas.last().unwrap() * (level - self.crest());
        }
        v
    }

    /// The level at which the pond holds `volume`.
    pub fn level_for(&self, volume: f64) -> Result<f64> {
        crate::error::not_negative("a volume", volume)?;
        if volume == 0.0 {
            return Ok(self.floor());
        }
        let full = self.storage(self.crest());
        if volume >= full {
            // above the crest the top area carries on, so the level follows exactly
            return Ok(
                self.crest() + (volume - full) / self.areas.last().expect("a pond has areas")
            );
        }
        crate::numeric::root(
            "the pond level",
            |z| self.storage(z) - volume,
            self.floor(),
            self.crest(),
        )
    }

    /// The flow over the bywash with the pond at `level`.
    pub fn spill(&self, level: f64) -> f64 {
        self.bywash.flow(level - self.crest())
    }

    /// The water between the crest and `level`: what a day's grinding may draw down to.
    pub fn usable(&self, level: f64) -> f64 {
        (self.storage(self.crest()) - self.storage(level)).max(0.0)
    }
}

impl Pond {
    /// The pond with `depth` of silt laid level over its floor: the floor rises, the contours
    /// below it are lost, and the area at the new floor is read off the old table. Silt to the
    /// crest leaves no pond at all.
    pub fn silted(&self, depth: f64) -> Result<Pond> {
        crate::error::not_negative("a depth of silt", depth)?;
        let floor = self.floor() + depth;
        if floor >= self.crest() {
            return Err(Error::range(
                "the silt stands as high as the crest: the pond is filled in",
            ));
        }
        let mut levels = vec![floor];
        let mut areas = vec![self.area(floor)];
        for (z, a) in self.levels.iter().zip(&self.areas) {
            if *z > floor {
                levels.push(*z);
                areas.push(*a);
            }
        }
        Pond::new(levels, areas, self.bywash)
    }

    /// Years until silt laid at `rate` metres a year takes half the pond's storage.
    pub fn years_to_half(&self, rate: f64) -> Result<f64> {
        positive("a silting rate", rate)?;
        let half = self.storage(self.crest()) / 2.0;
        // silt fills from the floor, so half the storage is lost at the level holding half
        let level = self.level_for(half)?;
        Ok((level - self.floor()) / rate)
    }
}
