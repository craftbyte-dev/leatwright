//! The buckets of a gravity wheel: their section, and how much water each holds as it turns.
//!
//! A bucket lies between two bucket boards across the shrouds. Each board rises straight out
//! from the sole for part of the shroud depth (the start), then leans back against the turn to
//! its lip on the rim, so the mouth faces up on the descending side and holds its water longer.
//! The wheel turns clockwise as drawn, with angles reckoned clockwise from the top, so the board
//! further round is the floor of the bucket behind it.

use crate::error::{fraction, positive, Error, Result};
use crate::geometry::{Point, Polygon};
use crate::units::G;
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
        self.capacity_of(&self.section(), theta)
    }

    /// The same for a section already built, so a long run of angles builds it only once.
    pub fn capacity_of(&self, section: &Polygon, theta: f64) -> f64 {
        section.turned(theta).area_below(self.spill_level(theta))
    }

    /// How far the water in a bucket at angle `theta` is tipped by the wheel's turning at
    /// `omega` rad/s: in the turning wheel the water feels gravity and the centrifugal pull
    /// out from the axle, and its surface lies square to the two together. Since the mouth is
    /// an arc of the rim, tipping the water by an angle is the same as turning the bucket on
    /// by it.
    pub fn tilt(&self, theta: f64, omega: f64) -> f64 {
        let rc = self.radius - self.depth / 2.0;
        let mid = theta - (self.pitch() + self.trail()) / 2.0;
        let pull = omega * omega * rc;
        (pull * mid.sin()).atan2(G - pull * mid.cos())
    }

    /// The most water a bucket at angle `theta` can hold on a wheel turning at `omega`.
    pub fn capacity_spinning(&self, theta: f64, omega: f64) -> f64 {
        self.capacity(theta + self.tilt(theta, omega))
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

/// Steps the descent of a bucket is divided into.
pub const RETENTION_STEPS: usize = 360;

/// The water a bucket holds at one angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held {
    pub angle: f64,
    /// Section area of the water held.
    pub area: f64,
    /// The water's centroid, across and up from the axle.
    pub centroid: Point,
}

/// How a bucket loses its water on the way down.
#[derive(Debug, Clone, PartialEq)]
pub struct Retention {
    /// The water held at each step from entry to the bottom.
    pub held: Vec<Held>,
    /// Section area that would not fit at entry and spilled at once.
    pub overflow: f64,
    /// The angle at which the bucket begins to spill, if it does before the bottom.
    pub spill_start: Option<f64>,
    /// The angle by which the bucket is empty.
    pub empty: f64,
    /// The work the held water does on the wheel per bucket per unit width, its weight
    /// aside: the integral of area times centroid offset over the angle, in m3.
    pub work: f64,
}

impl Retention {
    /// The mean height, above the axle, at which water leaves the buckets: each share that
    /// spills between two steps is taken to leave from the bucket's mouth at the rim, and
    /// whatever is still held at the bottom leaves there. Below this the fall is wasted.
    pub fn exit_height(&self, radius: f64) -> f64 {
        let first = match self.held.first() {
            Some(h) if h.area > 0.0 => h.area,
            _ => return -radius,
        };
        let mut sum = 0.0;
        for w in self.held.windows(2) {
            let lost = (w[0].area - w[1].area).max(0.0);
            let mid = 0.5 * (w[0].angle + w[1].angle);
            sum += lost * radius * mid.cos().max(-1.0);
        }
        let last = self.held.last().map_or(0.0, |h| h.area);
        sum += last * -radius;
        sum / first
    }

    /// The share of the water a bucket took in that is still held at angle `theta`.
    pub fn share_at(&self, theta: f64, fill: f64) -> f64 {
        let xs: Vec<f64> = self.held.iter().map(|h| h.angle).collect();
        let ys: Vec<f64> = self.held.iter().map(|h| h.area).collect();
        crate::numeric::interpolate(&xs, &ys, theta) / fill
    }
}

impl Buckets {
    /// The water held from entry at angle `entry` (the floor board's root, from the top) to
    /// the bottom, for a bucket filled with section area `fill` on a wheel turning at `omega`
    /// rad/s. Water once spilled is gone, so the held area is the least capacity met so far.
    /// The centrifugal pull tips the water and spills it sooner, but being radial it turns
    /// nothing: the work comes from the water's weight at its true centroid.
    pub fn retention(&self, fill: f64, entry: f64, omega: f64) -> Result<Retention> {
        positive("the water a bucket takes in", fill)?;
        if !(-0.5..1.5).contains(&entry) {
            return Err(Error::range("buckets are filled near the top of the wheel"));
        }
        let section = self.section();
        let end = PI + self.pitch() + self.trail();
        let first = self.capacity_of(&section, entry + self.tilt(entry, omega));
        let overflow = (fill - first).max(0.0);
        let mut area = fill.min(first);
        let mut held = Vec::with_capacity(RETENTION_STEPS + 1);
        let mut spill_start = None;
        let mut empty = end;
        for i in 0..=RETENTION_STEPS {
            let theta = entry + (end - entry) * i as f64 / RETENTION_STEPS as f64;
            // in the turning wheel the water lies square to gravity and the centrifugal pull
            // together, which is the bucket turned on by the tilt
            let tilt = self.tilt(theta, omega);
            let turned = section.turned(theta + tilt);
            let cap = turned.area_below(self.spill_level(theta + tilt));
            if cap < area {
                if spill_start.is_none() && overflow == 0.0 {
                    spill_start = Some(theta);
                }
                area = cap;
            }
            let centroid = if area > 1e-12 {
                let level = turned.level_for_area(area)?;
                Polygon::new(turned.below(level))
                    .map(|p| p.centroid().turned(-tilt))
                    .unwrap_or(Point::new(0.0, 0.0))
            } else {
                Point::new(0.0, 0.0)
            };
            if area <= 1e-12 && empty == end {
                empty = theta;
            }
            held.push(Held {
                angle: theta,
                area,
                centroid,
            });
        }
        let work = held
            .windows(2)
            .map(|w| {
                0.5 * (w[0].area * w[0].centroid.x + w[1].area * w[1].centroid.x)
                    * (w[1].angle - w[0].angle)
            })
            .sum();
        Ok(Retention {
            held,
            overflow,
            spill_start,
            empty,
            work,
        })
    }
}
