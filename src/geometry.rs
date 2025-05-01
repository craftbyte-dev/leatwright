//! Plane polygons for bucket sections: area, centroid, turning about the axle, and the part
//! of a polygon lying below a water level.

use crate::error::{Error, Result};

/// A point in the plane: x across, y up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// A point from its coordinates.
    pub fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    /// The point at radius `r` and angle `a` measured clockwise from straight up, which is
    /// how a wheel's position is reckoned.
    pub fn polar(r: f64, a: f64) -> Point {
        Point {
            x: r * a.sin(),
            y: r * a.cos(),
        }
    }

    /// This point turned clockwise by `a` about the origin.
    pub fn turned(self, a: f64) -> Point {
        let (s, c) = a.sin_cos();
        Point {
            x: self.x * c + self.y * s,
            y: -self.x * s + self.y * c,
        }
    }

    /// Distance from the origin.
    pub fn radius(self) -> f64 {
        self.x.hypot(self.y)
    }
}

/// A closed polygon given by its corners in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    pub points: Vec<Point>,
}

impl Polygon {
    /// A polygon; it needs three corners.
    pub fn new(points: Vec<Point>) -> Result<Polygon> {
        if points.len() < 3 {
            return Err(Error::range("a polygon needs at least three corners"));
        }
        if points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            return Err(Error::range("a polygon's corners must be numbers"));
        }
        Ok(Polygon { points })
    }

    /// Area by the shoelace formula, positive when the corners run anticlockwise.
    pub fn signed_area(&self) -> f64 {
        let n = self.points.len();
        (0..n)
            .map(|i| {
                let (a, b) = (self.points[i], self.points[(i + 1) % n]);
                a.x * b.y - b.x * a.y
            })
            .sum::<f64>()
            / 2.0
    }

    /// Area regardless of the direction the corners run.
    pub fn area(&self) -> f64 {
        self.signed_area().abs()
    }

    /// The centroid; a polygon of no area gives the mean of its corners.
    pub fn centroid(&self) -> Point {
        let a = self.signed_area();
        let n = self.points.len();
        if a.abs() < 1e-15 {
            let k = n as f64;
            return Point {
                x: self.points.iter().map(|p| p.x).sum::<f64>() / k,
                y: self.points.iter().map(|p| p.y).sum::<f64>() / k,
            };
        }
        let (mut cx, mut cy) = (0.0, 0.0);
        for i in 0..n {
            let (p, q) = (self.points[i], self.points[(i + 1) % n]);
            let cross = p.x * q.y - q.x * p.y;
            cx += (p.x + q.x) * cross;
            cy += (p.y + q.y) * cross;
        }
        Point {
            x: cx / (6.0 * a),
            y: cy / (6.0 * a),
        }
    }

    /// The polygon turned clockwise by `a` about the origin.
    pub fn turned(&self, a: f64) -> Polygon {
        Polygon {
            points: self.points.iter().map(|p| p.turned(a)).collect(),
        }
    }

    /// The lowest and highest y of any corner.
    pub fn y_range(&self) -> (f64, f64) {
        self.points
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.y), hi.max(p.y))
            })
    }

    /// The part of the polygon at or below `level`, as a polygon (empty corners when none
    /// lies below). Clipping against one line is exact for any polygon, convex or not, in
    /// area and centroid.
    pub fn below(&self, level: f64) -> Vec<Point> {
        let n = self.points.len();
        let mut out = Vec::with_capacity(n + 2);
        for i in 0..n {
            let (p, q) = (self.points[i], self.points[(i + 1) % n]);
            let (pin, qin) = (p.y <= level, q.y <= level);
            if pin {
                out.push(p);
            }
            if pin != qin {
                let t = (level - p.y) / (q.y - p.y);
                out.push(Point {
                    x: p.x + t * (q.x - p.x),
                    y: level,
                });
            }
        }
        out
    }

    /// The area of the polygon below `level`.
    pub fn area_below(&self, level: f64) -> f64 {
        let pts = self.below(level);
        if pts.len() < 3 {
            0.0
        } else {
            Polygon { points: pts }.area()
        }
    }

    /// The level at which the area below equals `area`, found by bisection; it must not be
    /// more than the polygon holds.
    pub fn level_for_area(&self, area: f64) -> Result<f64> {
        let total = self.area();
        if !(0.0..=total * (1.0 + 1e-12)).contains(&area) {
            return Err(Error::range(format!(
                "an area of {area} does not fit in a polygon of {total}"
            )));
        }
        let (mut lo, mut hi) = self.y_range();
        // halve until the level is known to a millionth of the polygon's height
        let tolerance = (hi - lo).max(f64::MIN_POSITIVE) * 1e-6;
        while hi - lo > tolerance {
            let mid = 0.5 * (lo + hi);
            if self.area_below(mid) < area {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Ok(0.5 * (lo + hi))
    }
}
