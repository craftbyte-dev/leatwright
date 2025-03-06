//! The buckets of a gravity wheel: their section, and how much water each holds as it turns.
//!
//! A bucket lies between two bucket boards across the shrouds. Each board rises straight out
//! from the sole for part of the shroud depth (the start), then leans back against the turn to
//! its lip on the rim, so the mouth faces up on the descending side and holds its water longer.
//! The wheel turns clockwise as drawn, with angles reckoned clockwise from the top, so the board
//! further round is the floor of the bucket behind it.

use crate::error::{fraction, positive, Error, Result};
use crate::geometry::{Point, Polygon};
use std::f64::consts::{PI, TAU};

/// Points along each arc of a bucket section.
const ARC_POINTS: usize = 24;

/// The bucket geometry of a wheel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Buckets {
    /// Outside radius of the shrouds.
    pub radius: f64,
    /// Radial depth of the shrouds from rim to sole.
    pub depth: f64,
    /// Number of buckets round the wheel.
    pub count: usize,
    /// Share of the shroud depth the board rises straight from the sole.
    pub start: f64,
    /// How far the lip trails the board's root, as a share of the angle between boards.
    pub lean: f64,
    /// Width between the shrouds.
    pub width: f64,
}

impl Buckets {
    /// A bucket layout, checking it can be built.
    pub fn new(radius: f64, depth: f64, count: usize, width: f64) -> Result<Buckets> {
        Buckets {
            radius,
            depth,
            count,
            start: 0.4,
            lean: 0.8,
            width,
        }
        .checked()
    }

    /// The same layout with a different start and lean.
    pub fn shaped(self, start: f64, lean: f64) -> Result<Buckets> {
        Buckets {
            start,
            lean,
            ..self
        }
        .checked()
    }

    fn checked(self) -> Result<Buckets> {
        positive("a wheel radius", self.radius)?;
        positive("a shroud depth", self.depth)?;
        positive("the width between shrouds", self.width)?;
        fraction("the start of a bucket board", self.start)?;
        if self.depth >= self.radius * 0.6 {
            return Err(Error::range("shrouds that deep leave no room for the arms"));
        }
        if !(8..=200).contains(&self.count) {
            return Err(Error::range(format!(
                "{} buckets is not a wheel: use 8 to 200",
                self.count
            )));
        }
        if !(0.0..0.98).contains(&self.lean) {
            return Err(Error::range(
                "a lip must trail its root by less than the angle between boards",
            ));
        }
        Ok(self)
    }

    /// The angle between one board and the next.
    pub fn pitch(&self) -> f64 {
        TAU / self.count as f64
    }

    /// The radius of the sole.
    pub fn sole(&self) -> f64 {
        self.radius - self.depth
    }

    /// The angle by which a lip trails its root.
    pub fn trail(&self) -> f64 {
        self.lean * self.pitch()
    }

    /// The section of the bucket whose floor board rises from the sole at the top of the
    /// wheel, corners anticlockwise.
    pub fn section(&self) -> Polygon {
        let (r, ri, p, d) = (self.radius, self.sole(), self.pitch(), self.trail());
        let elbow = ri + self.start * self.depth;
        let mut pts = vec![Point::polar(ri, 0.0)];
        if self.start > 0.0 {
            pts.push(Point::polar(elbow, 0.0));
        }
        // the mouth along the rim, from the floor's lip back to the back board's lip
        for i in 0..=ARC_POINTS {
            pts.push(Point::polar(r, -d - p * i as f64 / ARC_POINTS as f64));
        }
        if self.start > 0.0 {
            pts.push(Point::polar(elbow, -p));
        }
        pts.push(Point::polar(ri, -p));
        // the sole back to the floor board's root
        for i in 1..ARC_POINTS {
            pts.push(Point::polar(ri, -p + p * i as f64 / ARC_POINTS as f64));
        }
        let mut poly = Polygon::new(pts).expect("a bucket section has corners");
        if poly.signed_area() < 0.0 {
            poly.points.reverse();
        }
        poly
    }

    /// The area of one bucket's section.
    pub fn area(&self) -> f64 {
        self.section().area()
    }

    /// The lowest point of the mouth of a bucket whose floor board's root stands at angle
    /// `theta`: water rises no higher before it spills.
    pub fn spill_level(&self, theta: f64) -> f64 {
        let (a, b) = (theta - self.pitch() - self.trail(), theta - self.trail());
        // the rim's lowest point is at the bottom, angle pi, if the mouth spans it
        let spans = |c: f64| {
            let k = ((a - c) / TAU).ceil();
            c + k * TAU <= b
        };
        if spans(PI) {
            -self.radius
        } else {
            self.radius * a.cos().min(b.cos())
        }
    }

    /// The most water, as section area, a bucket at angle `theta` can hold.
    pub fn capacity(&self, theta: f64) -> f64 {
        self.section()
            .turned(theta)
            .area_below(self.spill_level(theta))
    }

    /// The water each bucket takes in, as section area, when `q` fills the wheel turning at
    /// `rpm`.
    pub fn fill_area(&self, q: f64, rpm: f64) -> Result<f64> {
        positive("a turning speed", rpm)?;
        Ok(q / (self.width * self.count as f64 * rpm / 60.0))
    }

    /// The share of a bucket's section that the water fills.
    pub fn fill_ratio(&self, q: f64, rpm: f64) -> Result<f64> {
        Ok(self.fill_area(q, rpm)? / self.area())
    }
}
