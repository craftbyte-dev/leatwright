//! Drawings of the mill's parts: the wheel with its water, and the record's duration curve.

use crate::error::Result;
use crate::geometry::{Point, Polygon};
use crate::overshot::Overshot;
use crate::svg::{Chart, Drawing};
use std::f64::consts::TAU;

const WATER: &str = "#5b9bd5";
const TIMBER: &str = "#7a4f2a";

/// An overshot wheel in elevation at flow `q` and speed `rpm`: each bucket drawn with the
/// water it holds where it stands, the pentrough and jet above, the tail below.
pub fn overshot(w: &Overshot, q: f64, rpm: f64) -> Result<String> {
    let b = &w.buckets;
    let ret = w.retention(q, rpm)?;
    let omega = TAU * rpm / 60.0;
    let size = 600.0;
    let margin = 60.0;
    let span = 2.0 * b.radius + w.jet_head() + w.clearance + 0.6;
    let scale = (size - 2.0 * margin) / span;
    let cx = size / 2.0;
    let cy = margin + (w.jet_head() + 0.3 + b.radius) * scale;
    let at = |p: Point| (cx + p.x * scale, cy - p.y * scale);
    let mut d = Drawing::new(size, size);
    d.text(
        size / 2.0,
        24.0,
        &format!("Overshot wheel at {rpm:.1} rpm taking {q:.3} m3/s"),
        15.0,
        "middle",
    );
    // tail water and pentrough
    let tail = cy + (b.radius + w.clearance) * scale;
    d.rect(
        margin / 2.0,
        tail,
        size - margin,
        size - tail - 10.0,
        WATER,
        "none",
    );
    let trough = cy - (b.radius + w.jet_head()) * scale;
    d.rect(
        margin / 2.0,
        trough,
        cx - margin / 2.0 + 10.0,
        14.0,
        WATER,
        TIMBER,
    );
    // rim and sole
    d.circle(cx, cy, b.radius * scale, "none", TIMBER);
    d.circle(cx, cy, b.sole() * scale, "none", TIMBER);
    d.circle(cx, cy, 6.0, TIMBER, "none");
    let section = b.section();
    let xs: Vec<f64> = ret.held.iter().map(|h| h.angle).collect();
    let areas: Vec<f64> = ret.held.iter().map(|h| h.area).collect();
    for k in 0..b.count {
        let theta = k as f64 * b.pitch();
        // water in the buckets between entry and empty
        let ahead = theta.rem_euclid(TAU);
        if ahead >= w.entry && ahead <= ret.empty {
            let area = crate::numeric::interpolate(&xs, &areas, ahead);
            if area > 1e-9 {
                let tilt = b.tilt(ahead, omega);
                let turned = section.turned(ahead + tilt);
                let level = turned.level_for_area(area)?;
                if let Ok(water) = Polygon::new(turned.below(level)) {
                    let pts: Vec<(f64, f64)> =
                        water.points.iter().map(|p| at(p.turned(-tilt))).collect();
                    d.polygon(&pts, WATER, "none");
                }
            }
        }
        // the board: root, elbow, lip
        let root = Point::polar(b.sole(), theta);
        let elbow = Point::polar(b.sole() + b.start * b.depth, theta);
        let lip = Point::polar(b.radius, theta - b.trail());
        d.polyline(&[at(root), at(elbow), at(lip)], TIMBER, 2.0);
    }
    // the jet from the trough to the entry point
    let entry = Point::polar(b.radius - b.depth * 0.3, w.entry - b.trail());
    let (ex, ey) = at(entry);
    d.polyline(&[(cx - 8.0, trough + 14.0), (ex, ey)], WATER, 6.0);
    if let Some(s) = ret.spill_start {
        let p = at(Point::polar(b.radius + 0.15, s));
        d.text(
            p.0 + 6.0,
            p.1,
            &format!("spills from {:.0} degrees", s.to_degrees()),
            11.0,
            "start",
        );
    }
    Ok(d.finish())
}

/// The record's flow duration curve, with the licence's take beside it when there is one.
pub fn duration(flows: &[f64], licence: Option<&crate::licence::Licence>) -> Result<String> {
    let mut chart = Chart::new("Flow duration", "per cent of time exceeded", "flow m3/s");
    let curve: Vec<(f64, f64)> = (1..=99)
        .map(|p| crate::hydrology::exceeded(flows, p as f64).map(|q| (p as f64, q)))
        .collect::<Result<_>>()?;
    if let Some(l) = licence {
        chart.add(
            "taken down the leat",
            curve.iter().map(|&(p, q)| (p, l.take(q))).collect(),
        );
        chart.add(
            "left in the river",
            curve.iter().map(|&(p, q)| (p, l.residual(q))).collect(),
        );
    }
    chart.series.insert(
        0,
        crate::svg::Series {
            name: "river".into(),
            points: curve,
        },
    );
    Ok(chart.render())
}

/// A millstone's face with its dress, furrows shaded.
pub fn dress(d: &crate::dress::Dress) -> String {
    let size = 560.0;
    let scale = (size / 2.0 - 30.0) / d.radius;
    let c = size / 2.0;
    let at = |x: f64, y: f64| (c + x * scale, c - y * scale);
    let mut drawing = Drawing::new(size, size);
    drawing.circle(c, c, d.radius * scale, "#d8d2c4", "#555555");
    let turn = TAU / d.harps as f64;
    for f in d.furrows() {
        let psi = turn * f.harp as f64;
        let (n, u) = ((psi.cos(), psi.sin()), (psi.sin(), -psi.cos()));
        let corner = |off: f64, t: f64| at(off * n.0 + t * u.0, off * n.1 + t * u.1);
        let half = d.furrow_width / 2.0;
        let pts = [
            corner(f.offset - half, f.start),
            corner(f.offset - half, f.end),
            corner(f.offset + half, f.end),
            corner(f.offset + half, f.start),
        ];
        drawing.polygon(
            &pts,
            if f.rank == 0 { "#6b5e4a" } else { "#8c7d66" },
            "none",
        );
    }
    drawing.circle(c, c, d.eye * scale, "#ffffff", "#555555");
    drawing.circle(c, c, d.draft * scale, "none", "#b22222");
    drawing.text(
        c,
        20.0,
        &format!(
            "{} harps of {} furrows, draft {:.0} mm",
            d.harps,
            d.furrows,
            d.draft * 1e3
        ),
        14.0,
        "middle",
    );
    drawing.finish()
}

/// A long section of the leat: bed, water surface and the lower bank where known.
pub fn long_section(leat: &crate::leat::Leat, profile: &[crate::leat::ProfilePoint]) -> String {
    let mut chart = Chart::new("Leat long section", "distance from the intake m", "level m");
    chart.y_from_zero = false;
    chart.add(
        "water",
        profile.iter().map(|p| (p.chainage, p.level)).collect(),
    );
    chart.add("bed", profile.iter().map(|p| (p.chainage, p.bed)).collect());
    let beds = leat.bed_levels();
    let mut x = 0.0;
    let mut bank = Vec::new();
    for (i, r) in leat.reaches.iter().enumerate() {
        if let Some(b) = r.bank {
            bank.push((x, beds[i] + b));
            bank.push((x + r.length, beds[i + 1] + b));
        }
        x += r.length;
    }
    if !bank.is_empty() {
        chart.add("bank", bank);
    }
    chart.render()
}

/// A day at the mill: the pond's depth over its floor and the wheel's power through the day.
pub fn day(outcome: &crate::day::Outcome, floor: f64) -> String {
    let mut chart = Chart::new("A day at the mill", "hour", "kW, and m over the pond floor");
    chart.add(
        "shaft power kW",
        outcome
            .samples
            .iter()
            .map(|s| (s.minute as f64 / 60.0, s.power / 1000.0))
            .collect(),
    );
    chart.add(
        "pond depth m",
        outcome
            .samples
            .iter()
            .map(|s| (s.minute as f64 / 60.0, s.level - floor))
            .collect(),
    );
    chart.render()
}
