//! The wheel's rules: rim speed, efficiency, filling and spilling, bucket layout.

use super::*;

/// The rim speeds a kind of wheel is best run at, in m/s.
pub fn rim_speeds(kind: Kind) -> (f64, f64) {
    match kind {
        Kind::Overshot | Kind::Pitchback => (0.8, 2.2),
        Kind::HighBreast | Kind::LowBreast => (1.0, 2.5),
        Kind::Undershot | Kind::Poncelet => (1.0, 4.0),
        Kind::Screw => (0.5, 6.0),
    }
}

/// The wheel's own rules, at its working point.
pub fn wheel_rules(mill: &Mill, p: &Performance) -> Vec<Finding> {
    let mut out = Vec::new();
    let kind = mill.wheel.kind();
    let (lo, hi) = rim_speeds(kind);
    if p.rim_speed < lo || p.rim_speed > hi {
        out.push(warn(
            "wheel",
            format!(
                "the rim runs at {:.2} m/s; {} {} wheel does best between {lo} and {hi}",
                p.rim_speed,
                article(kind.name()),
                kind.name()
            ),
        ));
    }
    if p.efficiency < 0.5 * kind.range().efficiency.0 {
        out.push(fault(
            "wheel",
            format!(
                "it turns only {:.0}% of the fall into work",
                100.0 * p.efficiency
            ),
        ));
    } else if p.efficiency < kind.range().efficiency.0 {
        out.push(warn(
            "wheel",
            format!(
                "{:.0}% of the fall turned into work is under the {:.0}% {} {} wheel usually manages",
                100.0 * p.efficiency,
                100.0 * kind.range().efficiency.0,
                article(kind.name()),
                kind.name()
            ),
        ));
    }
    if let Machine::Overshot(_) = mill.wheel {
        if p.overflow > 0.0 {
            out.push(fault(
                "wheel",
                format!(
                    "{:.0}% of the water spills at entry: the buckets are too small for the flow",
                    100.0 * p.overflow
                ),
            ));
        } else if p.fill_ratio > 0.5 {
            out.push(warn(
                "wheel",
                format!(
                    "the buckets are {:.0}% full; a third to a half spills less",
                    100.0 * p.fill_ratio
                ),
            ));
        }
        if let Some(s) = p.spill_start {
            if s.to_degrees() < 90.0 {
                out.push(warn("wheel", format!("the buckets begin to spill {:.0} degrees past the top, before the axle's level", s.to_degrees())));
            }
        }
    }
    out.extend(bucket_rules(mill));
    if let Machine::Breast(b) = mill.wheel {
        if p.overflow > 0.1 {
            out.push(warn("wheel", format!("{:.0}% of the water escapes round the paddles; the breast gap of {:.0} mm wants closing", 100.0 * p.overflow, b.gap * 1e3)));
        }
    }
    out
}

/// Bucket spacing a millwright keeps to at the rim, in metres.
pub const BUCKET_SPACING: (f64, f64) = (0.25, 0.42);

/// Shroud depth as a share of the wheel's radius, in practice.
pub const SHROUD_SHARE: (f64, f64) = (0.08, 0.2);

/// The buckets' layout: spacing at the rim, and shroud depth against the wheel's size.
pub fn bucket_rules(mill: &Mill) -> Vec<Finding> {
    let mut out = Vec::new();
    let Machine::Overshot(o) = &mill.wheel else {
        return out;
    };
    let b = &o.buckets;
    let spacing = b.pitch() * b.radius;
    if spacing < BUCKET_SPACING.0 || spacing > BUCKET_SPACING.1 {
        out.push(warn(
            "wheel",
            format!(
                "the buckets stand {:.0} mm apart at the rim; {:.0} to {:.0} mm fills and empties them cleanly",
                spacing * 1e3,
                BUCKET_SPACING.0 * 1e3,
                BUCKET_SPACING.1 * 1e3
            ),
        ));
    }
    let share = b.depth / b.radius;
    if share < SHROUD_SHARE.0 || share > SHROUD_SHARE.1 {
        out.push(warn(
            "wheel",
            format!(
                "shrouds {:.0} mm deep on a {:.2} m wheel are {:.0}% of its radius; {:.0} to {:.0}% is usual",
                b.depth * 1e3,
                2.0 * b.radius,
                100.0 * share,
                100.0 * SHROUD_SHARE.0,
                100.0 * SHROUD_SHARE.1
            ),
        ));
    }
    out
}
