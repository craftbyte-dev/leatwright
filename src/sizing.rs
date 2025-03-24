//! First sizes for every kind of wheel on a site, each run through its own model, so a
//! restorer can see what each would make before drawing any of them properly.
//!
//! The sizes follow common practice: an overshot as tall as the fall allows after a jet of
//! about 0.4 m and clearance over the tail, buckets a third full with the rim at a metre and a
//! half a second; breast wheels with the sill 0.3 m under the head water; impulse wheels four
//! metres across with a jet 0.2 m deep; a screw of usual proportions just big enough.

use crate::breast::Breast;
use crate::bucket::Buckets;
use crate::error::{positive, Result};
use crate::impulse::Impulse;
use crate::machine::Machine;
use crate::overshot::{rpm_for_rim_speed, Overshot, Performance};
use crate::screw::{self, Screw, ScrewSite};
use crate::wheel::Kind;
use std::f64::consts::PI;

/// A candidate for the site.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub kind: Kind,
    /// Outside diameter.
    pub diameter: f64,
    /// Width between shrouds, or the screw's length.
    pub width: f64,
    /// The working point at its best speed, or why it cannot be built.
    pub result: std::result::Result<Performance, String>,
    /// True when the head and flow are inside the kind's usual range.
    pub usual: bool,
}

const SHROUD: f64 = 0.3;
/// The smallest overshot worth building.
const MIN_OVERSHOT: f64 = 1.5;
/// The widest and narrowest wheels a millwright would build.
const WIDTHS: (f64, f64) = (0.3, 6.0);
const RIM_SPEED: f64 = 1.5;

fn overshot(head: f64, q: f64) -> Result<(f64, f64, Machine)> {
    let d = head - 0.1 - 0.4;
    if d < MIN_OVERSHOT {
        return Err(crate::error::Error::range(format!(
            "the fall leaves room for a wheel only {d:.2} m across"
        )));
    }
    let r = d / 2.0;
    let count = ((PI * d / 0.3).round() as usize).clamp(16, 120);
    let probe = Buckets::new(r, SHROUD.min(0.15 * r), count, 1.0)?;
    let rpm = rpm_for_rim_speed(r, RIM_SPEED);
    let width = q / (0.33 * probe.area() * count as f64 * rpm / 60.0);
    let b = Buckets { width, ..probe };
    Ok((d, width, Machine::Overshot(Overshot::new(b, head, 0.1)?)))
}

fn breast(head: f64, q: f64, high: bool) -> Result<(f64, f64, Machine)> {
    let entry: f64 = if high { 60f64 } else { 110f64 }.to_radians();
    let r = ((head - 0.35) / (1.0 + entry.cos())).clamp(1.2, 4.0);
    let depth = 0.35_f64.min(0.15 * r);
    let paddles = ((2.0 * PI * r / 0.35).round() as usize).clamp(16, 120);
    let cell = PI * (r * r - (r - depth).powi(2)) / paddles as f64;
    let rpm = rpm_for_rim_speed(r, RIM_SPEED);
    let width = q / (0.6 * cell * paddles as f64 * rpm / 60.0);
    let w = Breast::new(r, depth, width, paddles, head, entry)?;
    Ok((2.0 * r, width, Machine::Breast(w)))
}

fn impulse(head: f64, q: f64, curved: bool) -> Result<(f64, f64, Machine)> {
    let r = 2.0;
    let v = 0.9 * (2.0 * crate::units::G * head).sqrt();
    let width = q / (v * 0.2);
    let w = if curved {
        Impulse::poncelet(r, width, 0.5, head)?
    } else {
        Impulse::undershot(r, width, 0.4, head)?
    };
    Ok((2.0 * r, width, Machine::Impulse(w)))
}

/// The screw of usual proportions whose buckets carry `q` at nine tenths of its top speed.
pub fn screw_for(head: f64, q: f64) -> Result<ScrewSite> {
    let carries = |d: f64| -> f64 {
        Screw::usual(d)
            .map(|s| s.volume_per_turn() * 0.9 * screw::top_speed(d) / 60.0)
            .unwrap_or(0.0)
    };
    let d = crate::numeric::root_above("the screw diameter", |d| carries(d) - q, 0.3, 1.0)?;
    ScrewSite::new(Screw::usual(d)?, head, 0.0015 * d)
}

/// Every kind sized for the site and run at its best speed.
pub fn candidates(head: f64, q: f64) -> Result<Vec<Candidate>> {
    positive("a head", head)?;
    positive("a flow", q)?;
    let mut out = Vec::new();
    for kind in crate::wheel::KINDS {
        let r = kind.range();
        let usual = (r.head.0..=r.head.1).contains(&head) && (r.flow.0..=r.flow.1).contains(&q);
        let built: Result<(f64, f64, std::result::Result<Performance, String>)> = match kind {
            Kind::Pitchback => continue,
            Kind::Screw => screw_for(head, q).map(|s| {
                let rpm = s
                    .matched_speed(q)
                    .max(0.05 * screw::top_speed(2.0 * s.screw.outer));
                (
                    2.0 * s.screw.outer,
                    s.length(),
                    s.perform(q, rpm).map_err(|e| e.to_string()),
                )
            }),
            _ => {
                let made = match kind {
                    Kind::Overshot => overshot(head, q),
                    Kind::HighBreast => breast(head, q, true),
                    Kind::LowBreast => breast(head, q, false),
                    Kind::Poncelet => impulse(head, q, true),
                    _ => impulse(head, q, false),
                };
                made.map(|(d, w, m)| {
                    let result = if w > WIDTHS.1 {
                        Err(format!("it would need to be {w:.1} m wide"))
                    } else if w < WIDTHS.0 {
                        Err(format!(
                            "so little water would want a wheel only {:.0} mm wide",
                            w * 1e3
                        ))
                    } else {
                        m.best_speed(q).map_err(|e| e.to_string())
                    };
                    (d, w, result)
                })
            }
        };
        out.push(match built {
            Ok((diameter, width, result)) => Candidate {
                kind,
                diameter,
                width,
                result,
                usual,
            },
            Err(e) => Candidate {
                kind,
                diameter: 0.0,
                width: 0.0,
                result: Err(e.to_string()),
                usual,
            },
        });
    }
    Ok(out)
}
