//! Fitting a river's rating to gaugings: pairs of level and flow measured at the tail.
//!
//! The rating Q = a (h - h0)^b is a straight line in logarithms once h0 is known, so for each
//! trial h0 below the lowest gauged level the line is fitted by least squares, and h0 is chosen
//! where the fit is best.

use crate::error::{Error, Result};
use crate::tail::Rating;
use crate::units::{self, Dimension};

/// A gauging: the level read on the staff and the flow measured with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gauging {
    pub level: f64,
    pub flow: f64,
}

/// A fitted rating and how well it fits.
#[derive(Debug, Clone, PartialEq)]
pub struct Fitted {
    pub rating: Rating,
    /// Share of the scatter of log flow the rating explains.
    pub r_squared: f64,
    /// The largest miss on any gauging, as a share of its flow.
    pub worst: f64,
}

/// Read gaugings from CSV text with a heading naming each column's unit, as in
/// `level m,flow m3/s`.
pub fn read_gaugings(source: &str, text: &str) -> Result<Vec<Gauging>> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let head = lines
        .next()
        .ok_or_else(|| Error::spec(format!("{source}: the file is empty")))?;
    let cols: Vec<&str> = head.split(',').map(str::trim).collect();
    let unit = |c: Option<&&str>, word: &str| -> Result<String> {
        c.and_then(|c| c.strip_prefix(word))
            .map(|u| u.trim().to_string())
            .filter(|u| !u.is_empty())
            .ok_or_else(|| {
                Error::spec(format!(
                    "{source}: the heading should read level m,flow m3/s with the units you used"
                ))
            })
    };
    let (lu, fu) = (unit(cols.first(), "level")?, unit(cols.get(1), "flow")?);
    let lf = units::factor(Dimension::Length, &lu).ok_or_else(|| Error::Unit {
        what: "a level",
        unit: lu.clone(),
    })?;
    let ff = units::factor(Dimension::Flow, &fu).ok_or_else(|| Error::Unit {
        what: "a flow",
        unit: fu.clone(),
    })?;
    let mut out = Vec::new();
    for (n, line) in lines.enumerate() {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        let num = |i: usize| -> Result<f64> {
            cells
                .get(i)
                .and_then(|c| c.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .ok_or_else(|| {
                    Error::spec(format!(
                        "{source}: gauging {} has no number in column {}",
                        n + 1,
                        i + 1
                    ))
                })
        };
        let g = Gauging {
            level: num(0)? * lf,
            flow: num(1)? * ff,
        };
        if g.flow <= 0.0 {
            return Err(Error::spec(format!(
                "{source}: gauging {} has no flow",
                n + 1
            )));
        }
        out.push(g);
    }
    Ok(out)
}

fn line_fit(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    let n = xs.len() as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let sxx: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let sxy: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let sse: f64 = xs
        .iter()
        .zip(ys)
        .map(|(x, y)| (y - intercept - slope * x).powi(2))
        .sum();
    (intercept, slope, sse)
}

/// Fit a rating to four or more gaugings at different levels.
pub fn fit(gaugings: &[Gauging]) -> Result<Fitted> {
    if gaugings.len() < 4 {
        return Err(Error::spec("a rating needs at least four gaugings"));
    }
    let lowest = gaugings
        .iter()
        .map(|g| g.level)
        .fold(f64::INFINITY, f64::min);
    let highest = gaugings
        .iter()
        .map(|g| g.level)
        .fold(f64::NEG_INFINITY, f64::max);
    let range = highest - lowest;
    if range <= 0.0 {
        return Err(Error::spec(
            "the gaugings must be taken at different levels",
        ));
    }
    let ys: Vec<f64> = gaugings.iter().map(|g| g.flow.ln()).collect();
    let sse_at = |h0: f64| {
        let xs: Vec<f64> = gaugings.iter().map(|g| (g.level - h0).ln()).collect();
        line_fit(&xs, &ys).2
    };
    // h0 lies below the lowest gauging, by no more than three times the gauged range
    let (lo, hi) = (lowest - 3.0 * range - 0.5, lowest - 1e-4 * range.max(0.01));
    let h0 = crate::numeric::maximise(|h| -sse_at(h), lo, hi, 60);
    let xs: Vec<f64> = gaugings.iter().map(|g| (g.level - h0).ln()).collect();
    let (intercept, b, sse) = line_fit(&xs, &ys);
    let my = ys.iter().sum::<f64>() / ys.len() as f64;
    let sst: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    let rating = Rating::new(intercept.exp(), b, h0)
        .map_err(|e| Error::range(format!("the gaugings do not fit a rating: {e}")))?;
    let worst = gaugings
        .iter()
        .map(|g| (rating.flow(g.level) / g.flow - 1.0).abs())
        .fold(0.0, f64::max);
    Ok(Fitted {
        rating,
        r_squared: if sst > 0.0 { 1.0 - sse / sst } else { 1.0 },
        worst,
    })
}
