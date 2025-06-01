//! The kinds of water wheel, and which suit a site's head and flow.
//!
//! The ranges follow the surveys of working wheels by Muller and Kauppert and the later
//! measurements of Quaranta and Revelli: overshot and pitchback wheels for high falls and
//! small flows, breast wheels in the middle, undershot and Poncelet wheels for low falls with
//! plenty of water. An Archimedes screw is listed beside them because it is what a low head
//! site is offered today.

use crate::error::{Error, Result};
use crate::units::{G, RHO};

/// The ways water can drive a wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Water poured into buckets over the top, the wheel turning away from the pentrough.
    Overshot,
    /// Water poured in just short of the top, the wheel turning back towards the pentrough.
    Pitchback,
    /// Water entering above the axle, held against a close fitting breast.
    HighBreast,
    /// Water entering below the axle against a breast.
    LowBreast,
    /// Flat paddles pushed by the stream at the bottom of the wheel.
    Undershot,
    /// Curved blades the water runs up and falls back from, after Poncelet.
    Poncelet,
    /// An inclined Archimedes screw run as a turbine.
    Screw,
}

/// What a kind of wheel is suited to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub kind: Kind,
    pub head: (f64, f64),
    pub flow: (f64, f64),
    pub efficiency: (f64, f64),
}

/// Every kind, from the highest falls down.
pub const KINDS: [Kind; 7] = [
    Kind::Overshot,
    Kind::Pitchback,
    Kind::HighBreast,
    Kind::LowBreast,
    Kind::Poncelet,
    Kind::Undershot,
    Kind::Screw,
];

impl Kind {
    /// Read a kind by name.
    pub fn parse(text: &str) -> Result<Kind> {
        let key = text.trim().to_ascii_lowercase().replace(['_', ' '], "-");
        KINDS
            .iter()
            .copied()
            .find(|k| k.name() == key || k.aliases().contains(&key.as_str()))
            .ok_or_else(|| {
                let names: Vec<_> = KINDS.iter().map(|k| k.name()).collect();
                Error::range(format!(
                    "no wheel called {text:?}; the kinds are {}",
                    names.join(", ")
                ))
            })
    }

    /// The name used in files and commands.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Overshot => "overshot",
            Kind::Pitchback => "pitchback",
            Kind::HighBreast => "high-breast",
            Kind::LowBreast => "low-breast",
            Kind::Undershot => "undershot",
            Kind::Poncelet => "poncelet",
            Kind::Screw => "screw",
        }
    }

    fn aliases(self) -> &'static [&'static str] {
        match self {
            Kind::Pitchback => &["backshot"],
            Kind::HighBreast => &["breastshot", "breast"],
            Kind::Screw => &["archimedes", "archimedes-screw"],
            _ => &[],
        }
    }

    /// The head, flow and efficiency this kind is usually found working at.
    pub fn range(self) -> Range {
        let (head, flow, efficiency) = match self {
            // old wheels measured from about 60%, well built new ones to 85%
            Kind::Overshot => ((2.5, 10.0), (0.05, 0.5), (0.60, 0.85)),
            Kind::Pitchback => ((3.0, 12.0), (0.05, 0.6), (0.60, 0.85)),
            Kind::HighBreast => ((2.0, 5.0), (0.15, 1.0), (0.65, 0.80)),
            Kind::LowBreast => ((1.2, 3.0), (0.3, 1.5), (0.55, 0.70)),
            Kind::Poncelet => ((0.5, 2.0), (0.3, 2.5), (0.50, 0.65)),
            Kind::Undershot => ((0.3, 1.5), (0.5, 3.0), (0.25, 0.35)),
            Kind::Screw => ((1.0, 10.0), (0.1, 10.0), (0.70, 0.85)),
        };
        Range {
            kind: self,
            head,
            flow,
            efficiency,
        }
    }

    /// True for the kinds where the water's weight does most of the work.
    pub fn gravity(self) -> bool {
        !matches!(self, Kind::Undershot | Kind::Poncelet)
    }
}

/// How well one kind fits a site.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    pub kind: Kind,
    pub head_ok: bool,
    pub flow_ok: bool,
    /// Shaft power at the middle of the kind's usual efficiency, in watts.
    pub power: f64,
}

impl Fit {
    /// True when both head and flow are in the kind's usual range.
    pub fn suits(&self) -> bool {
        self.head_ok && self.flow_ok
    }
}

/// The power in watts held in `q` falling through `head`.
pub fn water_power(q: f64, head: f64) -> f64 {
    RHO * G * q * head
}

/// Every kind judged against a site's head and flow, those that suit first and the more
/// powerful first among equals.
pub fn fits(head: f64, q: f64) -> Result<Vec<Fit>> {
    crate::error::positive("a head", head)?;
    crate::error::positive("a flow", q)?;
    let mut out: Vec<Fit> = KINDS
        .iter()
        .map(|&kind| {
            let r = kind.range();
            Fit {
                kind,
                head_ok: (r.head.0..=r.head.1).contains(&head),
                flow_ok: (r.flow.0..=r.flow.1).contains(&q),
                power: water_power(q, head) * 0.5 * (r.efficiency.0 + r.efficiency.1),
            }
        })
        .collect();
    out.sort_by(|a, b| b.suits().cmp(&a.suits()).then(b.power.total_cmp(&a.power)));
    Ok(out)
}
