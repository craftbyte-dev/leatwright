//! Dressing a millstone: the pattern of furrows cut in its face.
//!
//! The face is divided into harps. Each harp has a master furrow, running from the eye to the
//! skirt tangent to a small circle round the centre (the draft circle), and shorter journeyman
//! furrows parallel to it, each ending where it meets the next harp's master. Between the
//! furrows are the lands, which do the grinding; the furrows carry the meal out to the skirt.
//! The runner is dressed to the same pattern, and turned face down over the bedstone its
//! furrows cross the bedstone's like the blades of scissors at an angle set by the draft.

use crate::error::{positive, Error, Result};
use std::f64::consts::{PI, TAU};

/// A dress pattern on a stone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dress {
    /// Radius of the stone.
    pub radius: f64,
    /// Radius of the eye.
    pub eye: f64,
    /// Number of harps.
    pub harps: usize,
    /// Furrows in each harp, the master included.
    pub furrows: usize,
    /// Radius of the draft circle the master furrows are tangent to.
    pub draft: f64,
    /// Width of a furrow.
    pub furrow_width: f64,
    /// Width of the land between parallel furrows.
    pub land_width: f64,
}

/// One furrow: its distance from the centre, and where along it the furrow starts and ends,
/// measured from the point nearest the centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Furrow {
    pub harp: usize,
    /// 0 for the master, then the journeymen outward.
    pub rank: usize,
    /// Perpendicular distance of the furrow's centre line from the stone's centre.
    pub offset: f64,
    pub start: f64,
    pub end: f64,
}

impl Furrow {
    /// The furrow's length.
    pub fn length(&self) -> f64 {
        self.end - self.start
    }
}

impl Dress {
    /// A dress after the usual rules for a stone of `diameter`: an eye a quarter of it, a
    /// harp to every five inches of diameter, a draft of an inch to the foot, inch and a half
    /// furrows and lands half again as wide.
    pub fn usual(diameter: f64) -> Result<Dress> {
        let harps = ((diameter / 0.127).round() as usize).clamp(6, 16);
        Dress {
            radius: diameter / 2.0,
            eye: diameter / 8.0,
            harps,
            furrows: 4,
            draft: diameter / 12.0,
            furrow_width: 0.038,
            land_width: 0.057,
        }
        .checked()
    }

    /// Check the pattern can be cut.
    pub fn checked(self) -> Result<Dress> {
        positive("a stone's radius", self.radius)?;
        positive("a furrow's width", self.furrow_width)?;
        crate::error::not_negative("a land's width", self.land_width)?;
        crate::error::not_negative("the draft", self.draft)?;
        if !(3..=24).contains(&self.harps) {
            return Err(Error::range("a dress has 3 to 24 harps"));
        }
        if !(1..=8).contains(&self.furrows) {
            return Err(Error::range("a harp has 1 to 8 furrows"));
        }
        if self.eye >= self.radius * 0.5 || self.eye <= 0.0 {
            return Err(Error::range(
                "the eye must be under half the stone's radius",
            ));
        }
        if self.draft >= self.radius * 0.5 {
            return Err(Error::range(
                "a draft that wide leaves the furrows running round the stone",
            ));
        }
        Ok(self)
    }

    /// The distance between neighbouring parallel furrows' centre lines.
    pub fn spacing(&self) -> f64 {
        self.furrow_width + self.land_width
    }

    /// Every furrow on the stone. Journeymen too short to cut are left out.
    pub fn furrows(&self) -> Vec<Furrow> {
        let turn = TAU / self.harps as f64;
        let (s, c) = turn.sin_cos();
        let mut out = Vec::new();
        for harp in 0..self.harps {
            for rank in 0..self.furrows {
                let d = self.draft + rank as f64 * self.spacing();
                if d >= self.radius {
                    break;
                }
                let end = (self.radius * self.radius - d * d).sqrt();
                // the master starts at the eye; a journeyman where the next master crosses it
                let from_eye = if self.eye > d {
                    (self.eye * self.eye - d * d).sqrt()
                } else {
                    0.0
                };
                let start = if rank == 0 {
                    from_eye
                } else {
                    ((d * c - self.draft) / s).max(from_eye)
                };
                if end - start > self.spacing() {
                    out.push(Furrow {
                        harp,
                        rank,
                        offset: d,
                        start,
                        end,
                    });
                }
            }
        }
        out
    }

    /// The area of the face, eye left out.
    pub fn face(&self) -> f64 {
        PI * (self.radius.powi(2) - self.eye.powi(2))
    }

    /// The share of the face cut away in furrows.
    pub fn furrow_share(&self) -> f64 {
        let area: f64 = self
            .furrows()
            .iter()
            .map(|f| f.length() * self.furrow_width)
            .sum();
        (area / self.face()).min(1.0)
    }

    /// The angle at which runner and bed master furrows cross at radius `r`, in radians: each
    /// leans off the radius by asin(draft / r), and turned face down the runner's leans the
    /// other way.
    pub fn scissor(&self, r: f64) -> Result<f64> {
        if r < self.draft || r > self.radius {
            return Err(Error::range(
                "the scissor angle is taken between the draft circle and the skirt",
            ));
        }
        Ok(2.0 * (self.draft / r).asin())
    }

    /// How many times a runner furrow passes over a bedstone furrow in one turn.
    pub fn crossings_per_turn(&self) -> usize {
        let n = self.furrows().len();
        n * n
    }
}
