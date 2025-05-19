//! Gauging a stream by velocity and area: the mid-section method.
//!
//! A tape is stretched across the stream and at each vertical the depth is sounded and the
//! velocity read with a current meter at six tenths of the depth, or as the mean of readings at
//! two and eight tenths. Each vertical stands for the strip reaching halfway to its
//! neighbours, the banks having no depth, and the flow is the sum of velocity times depth times
//! width over the strips. Floats give the surface velocity, faster than the mean, which is taken
//! as 0.85 of it.

use crate::error::{Error, Result};
use crate::units::{self, Dimension};

/// Mean velocity in the vertical over the surface velocity a float shows.
pub const FLOAT_FACTOR: f64 = 0.85;

/// One vertical across the stream.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertical {
    /// Distance from the starting bank.
    pub distance: f64,
    pub depth: f64,
    /// Mean velocity in the vertical.
    pub velocity: f64,
}

/// One strip of the section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strip {
    pub vertical: Vertical,
    pub width: f64,
    pub area: f64,
    pub flow: f64,
}

/// A gauging worked out.
#[derive(Debug, Clone, PartialEq)]
pub struct Gauged {
    pub strips: Vec<Strip>,
    pub flow: f64,
    pub area: f64,
    pub width: f64,
}

impl Gauged {
    /// The mean velocity over the section.
    pub fn mean_velocity(&self) -> f64 {
        if self.area > 0.0 {
            self.flow / self.area
        } else {
            0.0
        }
    }

    /// The largest share of the flow in one strip: over a tenth means too few verticals.
    pub fn largest_share(&self) -> f64 {
        self.strips
            .iter()
            .map(|s| s.flow / self.flow)
            .fold(0.0, f64::max)
    }
}

/// Read verticals from CSV text. The heading names each column with its unit:
/// `distance m,depth m,velocity m/s` for a velocity at six tenths, `distance m,depth m,v02 m/s,
/// v08 m/s` for two readings, or `distance m,depth m,surface m/s` for floats.
pub fn read(source: &str, text: &str) -> Result<Vec<Vertical>> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let head = lines
        .next()
        .ok_or_else(|| Error::spec(format!("{source}: the file is empty")))?;
    let cols: Vec<(String, String)> = head
        .split(',')
        .map(|c| {
            let c = c.trim();
            let (name, unit) = c.split_once(' ').unwrap_or((c, ""));
            (name.to_ascii_lowercase(), unit.trim().to_string())
        })
        .collect();
    let names: Vec<&str> = cols.iter().map(|c| c.0.as_str()).collect();
    let factor = |i: usize, d: Dimension| {
        units::factor(d, &cols[i].1).ok_or_else(|| Error::Unit {
            what: d.noun(),
            unit: cols[i].1.clone(),
        })
    };
    let kind = match names.as_slice() {
        ["distance", "depth", "velocity"] => 1,
        ["distance", "depth", "v02", "v08"] => 2,
        ["distance", "depth", "surface"] => 3,
        _ => {
            return Err(Error::spec(format!(
                "{source}: the heading should read distance m,depth m,velocity m/s (or v02 and v08, or surface)"
            )))
        }
    };
    let (fd, fh) = (factor(0, Dimension::Length)?, factor(1, Dimension::Length)?);
    let fv = factor(2, Dimension::Speed)?;
    let mut out: Vec<Vertical> = Vec::new();
    for (n, line) in lines.enumerate() {
        let cells: Vec<f64> = line
            .split(',')
            .map(|c| c.trim().parse::<f64>())
            .collect::<std::result::Result<_, _>>()
            .map_err(|_| Error::spec(format!("{source}: vertical {} is not all numbers", n + 1)))?;
        if cells.len() != names.len() || cells.iter().any(|v| !v.is_finite()) {
            return Err(Error::spec(format!(
                "{source}: vertical {} has the wrong number of readings",
                n + 1
            )));
        }
        let velocity = match kind {
            1 => cells[2] * fv,
            2 => 0.5 * (cells[2] + cells[3]) * fv,
            _ => FLOAT_FACTOR * cells[2] * fv,
        };
        let v = Vertical {
            distance: cells[0] * fd,
            depth: cells[1] * fh,
            velocity,
        };
        if v.depth < 0.0 {
            return Err(Error::spec(format!(
                "{source}: vertical {} has a negative depth",
                n + 1
            )));
        }
        if out.last().is_some_and(|l| v.distance <= l.distance) {
            return Err(Error::spec(format!(
                "{source}: vertical {} is not further across than the one before",
                n + 1
            )));
        }
        out.push(v);
    }
    Ok(out)
}

/// Work out the flow by the mid-section method; the first and last verticals are the banks.
pub fn mid_section(verticals: &[Vertical]) -> Result<Gauged> {
    if verticals.len() < 3 {
        return Err(Error::spec(
            "a gauging needs the two banks and at least one vertical between",
        ));
    }
    let n = verticals.len();
    let mut strips = Vec::with_capacity(n);
    for i in 0..n {
        let left = if i == 0 {
            verticals[0].distance
        } else {
            verticals[i - 1].distance
        };
        let right = if i == n - 1 {
            verticals[n - 1].distance
        } else {
            verticals[i + 1].distance
        };
        let width = (right - left) / 2.0;
        let v = verticals[i];
        let area = v.depth * width;
        strips.push(Strip {
            vertical: v,
            width,
            area,
            flow: area * v.velocity,
        });
    }
    let flow = strips.iter().map(|s| s.flow).sum::<f64>();
    if flow <= 0.0 {
        return Err(Error::range("the gauging shows no flow"));
    }
    Ok(Gauged {
        flow,
        area: strips.iter().map(|s| s.area).sum(),
        width: verticals[n - 1].distance - verticals[0].distance,
        strips,
    })
}
