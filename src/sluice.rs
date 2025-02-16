//! Sluice gates: the hatches that let water into a leat, draw it off down a bywash and feed
//! the wheel from the pentrough. Water passes under the gate.
//!
//! The jet leaving a sharp edged gate contracts to 0.61 of the opening. When the tail water
//! is low the jet runs free and the flow follows from energy alone; when it stands higher than
//! the depth a hydraulic jump from the jet could reach, the gate is drowned and the flow is
//! found from energy upstream and momentum downstream together.
//!
//! With the contraction held at 0.61 that energy and momentum method steps the flow down by a
//! few per cent the moment the jump is drowned, since the root next to the jet depth vanishes.
//! Real gates pass through a short unsteady band there; treat flows within a few centimetres
//! of tail either side of the limit as uncertain by that much.

use crate::error::{positive, Error, Result};
use crate::numeric::root;
use crate::units::{G, RHO};

/// The contraction of a jet under a sharp edged vertical gate.
pub const CONTRACTION: f64 = 0.61;

/// A vertical underflow gate `width` wide, raised `opening` above its sill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    pub width: f64,
    pub opening: f64,
}

/// How water leaves a gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Discharge {
    /// The flow in m3/s.
    pub flow: f64,
    /// True when the tail water drowns the jet.
    pub drowned: bool,
    /// The coefficient Q / (b a sqrt(2 g h1)) this works out to.
    pub coefficient: f64,
    /// The depth of the jet at the vena contracta.
    pub jet_depth: f64,
    /// The highest tail the jet could stand before drowning.
    pub free_limit: f64,
}

impl Gate {
    /// A gate, checking the measurements.
    pub fn new(width: f64, opening: f64) -> Result<Gate> {
        positive("a gate width", width)?;
        positive("a gate opening", opening)?;
        Ok(Gate { width, opening })
    }

    /// The flow per unit width with a free jet, for depth `upstream` over the sill.
    fn free_unit_flow(&self, upstream: f64) -> f64 {
        let ca = CONTRACTION * self.opening;
        ca * (2.0 * G * (upstream - ca) / (1.0 - (ca / upstream).powi(2))).sqrt()
    }

    /// The flow under the gate with water `upstream` deep above the sill and `tail` deep
    /// below it, both measured from the sill.
    pub fn discharge(&self, upstream: f64, tail: f64) -> Result<Discharge> {
        positive("the depth above the gate", upstream)?;
        if self.opening >= upstream {
            return Err(Error::range(format!(
                "a gate raised {:.3} m is clear of water {upstream:.3} m deep: it is a weir now",
                self.opening
            )));
        }
        if tail >= upstream {
            return Err(Error::range(
                "the tail stands as high as the water above the gate",
            ));
        }
        let ca = CONTRACTION * self.opening;
        let q_free = self.free_unit_flow(upstream);
        let v_jet = q_free / ca;
        let froude = v_jet / (G * ca).sqrt();
        let free_limit = ca / 2.0 * ((1.0 + 8.0 * froude * froude).sqrt() - 1.0);
        let base = self.width * self.opening * (2.0 * G * upstream).sqrt();
        if tail <= free_limit {
            return Ok(Discharge {
                flow: q_free * self.width,
                drowned: false,
                coefficient: q_free * self.width / base,
                jet_depth: ca,
                free_limit,
            });
        }
        // drowned: water stands y deep over the jet; energy gives the jet speed from y and
        // momentum between the jet and the tail fixes y
        let shrink = 1.0 - (ca / upstream).powi(2);
        let speed = |y: f64| (2.0 * G * (upstream - y) / shrink).max(0.0).sqrt();
        let momentum = |y: f64| {
            let v = speed(y);
            let q = ca * v;
            y * y / 2.0 + q * v / G - tail * tail / 2.0 - q * q / (G * tail)
        };
        let y = root("the depth over a drowned jet", momentum, ca, upstream)?;
        let q = ca * speed(y) * self.width;
        Ok(Discharge {
            flow: q,
            drowned: true,
            coefficient: q / base,
            jet_depth: y,
            free_limit,
        })
    }

    /// The opening that passes `q`, for the given depths above and below.
    pub fn opening_for(width: f64, q: f64, upstream: f64, tail: f64) -> Result<f64> {
        positive("a flow", q)?;
        positive("a gate width", width)?;
        let flow_at = |a: f64| -> f64 {
            Gate { width, opening: a }
                .discharge(upstream, tail)
                .map(|d| d.flow)
                .unwrap_or(f64::NAN)
        };
        let top = upstream * 0.999;
        let most = flow_at(top);
        if most.is_nan() || most < q {
            return Err(Error::range(format!(
                "a {width:.3} m gate passes at most {most:.3} m3/s with those depths"
            )));
        }
        root("the gate opening", |a| flow_at(a) - q, 1e-6, top)
    }

    /// The water's thrust on the gate leaf in newtons: the upstream face from the bottom
    /// edge to the surface, less the tail where it stands above the bottom edge.
    pub fn thrust(&self, upstream: f64, tail: f64) -> f64 {
        let up = (upstream - self.opening).max(0.0);
        let down = (tail - self.opening).max(0.0);
        RHO * G * self.width * (up * up - down * down) / 2.0
    }

    /// The force to start the gate lifting: its weight plus friction on the guides, which
    /// the thrust presses it against with coefficient `friction` (about 0.5 for wet timber
    /// on stone, 0.3 for cast iron on cast iron).
    pub fn lifting_force(&self, upstream: f64, tail: f64, weight: f64, friction: f64) -> f64 {
        weight + friction * self.thrust(upstream, tail)
    }
}
