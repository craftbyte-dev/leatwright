//! What a new bucket wheel is made of: a bill of materials for the millwright's yard.
//!
//! A timber wheel's shrouds are built of curved segments, the felloes, cut from oak plank, two
//! rings of them; the sole and bucket boards are elm or deal; the arms are oak, two sets on the
//! shaft. An iron wheel has cast shroud segments and arms and plate buckets. Bolts join every
//! felloe to its neighbour and every board to the shrouds.

use crate::bucket::Buckets;
use crate::error::Result;
use crate::shaft::Build;
use std::f64::consts::PI;

/// One line of the bill.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub part: &'static str,
    pub count: usize,
    /// What each piece measures, as text.
    pub size: String,
    /// The mass of all of them, in kg.
    pub mass: f64,
}

/// The longest felloe cut from one plank, measured round the rim.
const FELLOE_LENGTH: f64 = 1.2;

/// The bill of materials for a wheel of this layout and build.
pub fn bill(b: &Buckets, build: Build) -> Result<Vec<Line>> {
    let arms_per_set = ((b.radius * 4.0).round() as usize).max(6);
    let felloes = ((2.0 * PI * b.radius / FELLOE_LENGTH).ceil() as usize).max(arms_per_set);
    let board = b.depth * (1.0 + b.lean);
    let (shroud_t, plate_t, arm_area, frame, plate) = match build {
        Build::Timber => (0.075, 0.038, 0.2 * 0.15, 720.0, 600.0),
        Build::Iron => (0.016, 0.005, 0.004, 7200.0, 7850.0),
    };
    let felloe_len = 2.0 * PI * b.radius / felloes as f64;
    let ring = PI * (b.radius.powi(2) - b.sole().powi(2));
    let sole_len = 2.0 * PI * b.sole();
    let sole_boards = (sole_len / 0.15).ceil() as usize;
    let arm_len = b.sole();
    let mm = |m: f64| format!("{:.0} mm", m * 1e3);
    let (frame_word, plate_word) = match build {
        Build::Timber => ("oak", "elm"),
        Build::Iron => ("cast iron", "steel plate"),
    };
    let lines = vec![
        Line {
            part: "felloes",
            count: 2 * felloes,
            size: format!(
                "{frame_word}, {} round by {} deep by {} thick",
                mm(felloe_len),
                mm(b.depth),
                mm(shroud_t)
            ),
            mass: 2.0 * ring * shroud_t * frame,
        },
        Line {
            part: "bucket boards",
            count: b.count,
            size: format!(
                "{plate_word}, {} by {} by {}",
                mm(b.width),
                mm(board),
                mm(plate_t)
            ),
            mass: b.count as f64 * board * b.width * plate_t * plate,
        },
        Line {
            part: "sole boards",
            count: if build == Build::Timber {
                sole_boards
            } else {
                felloes
            },
            size: format!("{plate_word}, {} long by {}", mm(b.width), mm(plate_t)),
            mass: sole_len * b.width * plate_t * plate,
        },
        Line {
            part: "arms",
            count: 2 * arms_per_set,
            size: format!("{frame_word}, {} long", mm(arm_len)),
            mass: 2.0 * arms_per_set as f64 * arm_len * arm_area * frame,
        },
        Line {
            part: "bolts",
            count: 2 * felloes * 2 + b.count * 4 + 2 * arms_per_set * 2,
            size: "20 mm by 250 mm, with nuts and washers".into(),
            mass: (2 * felloes * 2 + b.count * 4 + 2 * arms_per_set * 2) as f64 * 0.75,
        },
    ];
    Ok(lines)
}

/// The total mass of a bill.
pub fn total(lines: &[Line]) -> f64 {
    lines.iter().map(|l| l.mass).sum()
}
