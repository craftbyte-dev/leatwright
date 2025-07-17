//! Daily flow records: reading a gauged series and finding what it says about the stream.
//!
//! A record is a CSV file with a date and a mean daily flow on each line. The heading of the
//! flow column carries its unit, as in `date,flow m3/s` or `date,flow l/s`; a missing day is
//! an empty cell or one of `NA`, `-` or `M`, and a day left out of the file altogether counts
//! as missing too.

use crate::date::Date;
use crate::error::{Error, Result};
use crate::units::{self, Dimension};

/// A run of mean daily flows in m3/s, one per day from `start`, with gaps as `None`.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub start: Date,
    pub flows: Vec<Option<f64>>,
}

/// The longest run of days a record may hold: a century.
pub const MAX_DAYS: usize = 36_600;

impl Series {
    /// A series from flows held in m3/s, refusing negative or impossible values.
    pub fn new(start: Date, flows: Vec<Option<f64>>) -> Result<Series> {
        if flows.is_empty() {
            return Err(Error::spec("a flow record needs at least one day"));
        }
        if flows.len() > MAX_DAYS {
            return Err(Error::spec(
                "a flow record of more than a century is not one record",
            ));
        }
        for (i, q) in flows.iter().enumerate() {
            if let Some(q) = q {
                if !(q.is_finite() && *q >= 0.0) {
                    return Err(Error::range(format!(
                        "{}: a flow of {q} is not a flow",
                        start.add_days(i as i64)
                    )));
                }
            }
        }
        Ok(Series { start, flows })
    }

    /// Read a record from CSV text, naming `source` in errors.
    pub fn parse(source: &str, text: &str) -> Result<Series> {
        let mut lines = text
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l.trim()))
            .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'));
        let (_, header) = lines
            .next()
            .ok_or_else(|| Error::spec(format!("{source}: the file is empty")))?;
        let cols: Vec<&str> = header.split(',').map(str::trim).collect();
        if cols.len() < 2 || !cols[0].eq_ignore_ascii_case("date") {
            return Err(Error::spec(format!(
                "{source}: the first line should read date,flow followed by the flow's unit"
            )));
        }
        let unit = cols[1]
            .strip_prefix("flow")
            .or_else(|| cols[1].strip_prefix("Flow"))
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .ok_or_else(|| {
                Error::spec(format!(
                    "{source}: name the flow column with its unit, as in flow m3/s"
                ))
            })?;
        let scale = units::factor(Dimension::Flow, unit).ok_or_else(|| Error::Unit {
            what: "a flow",
            unit: unit.to_string(),
        })?;
        let mut days: Vec<(Date, Option<f64>)> = Vec::new();
        for (n, line) in lines {
            let cells: Vec<&str> = line.split(',').map(str::trim).collect();
            let date = Date::parse(cells[0])
                .map_err(|e| Error::spec(format!("{source} line {n}: {e}")))?;
            let cell = cells.get(1).copied().unwrap_or("");
            let flow = if matches!(cell, "" | "NA" | "na" | "-" | "M") {
                None
            } else {
                let v: f64 = cell
                    .parse()
                    .ok()
                    .filter(|v: &f64| v.is_finite())
                    .ok_or_else(|| {
                        Error::spec(format!(
                            "{source} line {n}: cannot read a flow from {cell:?}"
                        ))
                    })?;
                Some(v * scale)
            };
            if let Some(&(last, _)) = days.last() {
                if date <= last {
                    return Err(Error::spec(format!(
                        "{source} line {n}: {date} does not follow {last}"
                    )));
                }
                let step = date.day_number() - last.day_number();
                if days.len() + step as usize > MAX_DAYS {
                    return Err(Error::spec(format!(
                        "{source}: more than a century of days"
                    )));
                }
                for k in 1..step {
                    days.push((last.add_days(k), None));
                }
            }
            days.push((date, flow));
        }
        let start = days
            .first()
            .map(|d| d.0)
            .ok_or_else(|| Error::spec(format!("{source}: no days below the heading")))?;
        Series::new(start, days.into_iter().map(|d| d.1).collect())
    }

    /// Read a record from a file.
    pub fn read(path: &std::path::Path) -> Result<Series> {
        let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
        Series::parse(&path.display().to_string(), &text)
    }

    /// The last day of the record.
    pub fn end(&self) -> Date {
        self.start.add_days(self.flows.len() as i64 - 1)
    }

    /// The date of the `i`th day.
    pub fn date(&self, i: usize) -> Date {
        self.start.add_days(i as i64)
    }

    /// The flows that were gauged, gaps left out.
    pub fn known(&self) -> Vec<f64> {
        self.flows.iter().flatten().copied().collect()
    }

    /// The number of missing days.
    pub fn missing(&self) -> usize {
        self.flows.iter().filter(|q| q.is_none()).count()
    }

    /// The share of days that were gauged.
    pub fn completeness(&self) -> f64 {
        1.0 - self.missing() as f64 / self.flows.len() as f64
    }
}

/// The flow exceeded `percent` of the time in a set of flows, by Weibull plotting positions:
/// sorted from the highest, the `i`th of `n` is exceeded i/(n+1) of the time.
pub fn exceeded(flows: &[f64], percent: f64) -> Result<f64> {
    if flows.is_empty() {
        return Err(Error::spec("no gauged days to take a flow from"));
    }
    if !(0.0..=100.0).contains(&percent) {
        return Err(Error::range(format!(
            "{percent} is not a percentage of time"
        )));
    }
    let mut q = flows.to_vec();
    q.sort_by(|a, b| b.total_cmp(a));
    let n = q.len() as f64;
    let ps: Vec<f64> = (1..=q.len())
        .map(|i| 100.0 * i as f64 / (n + 1.0))
        .collect();
    Ok(crate::numeric::interpolate(&ps, &q, percent))
}

/// The percentages a duration curve is usually read at.
pub const DURATION_POINTS: [f64; 13] = [
    1.0, 5.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 95.0, 99.0,
];

/// What a record says about the stream.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub days: usize,
    pub missing: usize,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    /// Flow exceeded at each of `DURATION_POINTS`.
    pub duration: Vec<(f64, f64)>,
    /// Mean flow in each calendar month, where the month has any gauged days.
    pub monthly: [Option<f64>; 12],
    /// The share of the flow that comes from ground water, by the Institute of Hydrology
    /// five day minimum method; `None` when the record is too short or broken.
    pub base_flow_index: Option<f64>,
}

impl Series {
    /// The mean daily flow in each calendar month.
    pub fn monthly_means(&self) -> [Option<f64>; 12] {
        let mut sum = [0.0; 12];
        let mut count = [0usize; 12];
        for (i, q) in self.flows.iter().enumerate() {
            if let Some(q) = q {
                let m = self.date(i).month as usize - 1;
                sum[m] += q;
                count[m] += 1;
            }
        }
        std::array::from_fn(|m| (count[m] > 0).then(|| sum[m] / count[m] as f64))
    }

    /// The base flow index by the five day minimum method: the minimum of each block of five
    /// days is a turning point when 0.9 of it lies below both neighbouring minima; straight
    /// lines through the turning points make the base flow, never above the flow itself.
    /// Blocks holding a gap are left out, and fewer than three turning points give `None`.
    pub fn base_flow_index(&self) -> Option<f64> {
        let mut minima: Vec<(usize, f64)> = Vec::new();
        for (b, block) in self.flows.chunks(5).enumerate() {
            if block.len() < 5 || block.iter().any(Option::is_none) {
                continue;
            }
            let (k, q) = block
                .iter()
                .enumerate()
                .map(|(k, q)| (k, q.unwrap()))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            minima.push((b * 5 + k, q));
        }
        let turning: Vec<(usize, f64)> = minima
            .windows(3)
            .filter(|w| 0.9 * w[1].1 <= w[0].1 && 0.9 * w[1].1 <= w[2].1)
            .map(|w| w[1])
            .collect();
        if turning.len() < 3 {
            return None;
        }
        let (first, last) = (turning[0].0, turning[turning.len() - 1].0);
        let xs: Vec<f64> = turning.iter().map(|t| t.0 as f64).collect();
        let ys: Vec<f64> = turning.iter().map(|t| t.1).collect();
        let (mut base, mut total) = (0.0, 0.0);
        for i in first..=last {
            // a missing day leaves the sums alone rather than spoiling the whole index
            let Some(q) = self.flows[i] else { continue };
            let b = crate::numeric::interpolate(&xs, &ys, i as f64).min(q);
            base += b;
            total += q;
        }
        (total > 0.0).then(|| base / total)
    }

    /// Summarise the record; it must hold at least one gauged day.
    pub fn summary(&self) -> Result<Summary> {
        let known = self.known();
        if known.is_empty() {
            return Err(Error::spec("the record has no gauged days"));
        }
        let duration = DURATION_POINTS
            .iter()
            .map(|&p| exceeded(&known, p).map(|q| (p, q)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Summary {
            days: self.flows.len(),
            missing: self.missing(),
            mean: known.iter().sum::<f64>() / known.len() as f64,
            min: known.iter().copied().fold(f64::INFINITY, f64::min),
            max: known.iter().copied().fold(0.0, f64::max),
            duration,
            monthly: self.monthly_means(),
            base_flow_index: self.base_flow_index(),
        })
    }
}

impl Series {
    /// The flow exceeded `percent` of the time in each calendar month, where the month has
    /// gauged days.
    pub fn monthly_exceeded(&self, percent: f64) -> Result<[Option<f64>; 12]> {
        let mut by_month: [Vec<f64>; 12] = Default::default();
        for (i, q) in self.flows.iter().enumerate() {
            if let Some(q) = q {
                by_month[self.date(i).month as usize - 1].push(*q);
            }
        }
        let mut out = [None; 12];
        for (m, flows) in by_month.iter().enumerate() {
            if !flows.is_empty() {
                out[m] = Some(exceeded(flows, percent)?);
            }
        }
        Ok(out)
    }

    /// The lowest mean flow over seven days running in each calendar year, for years with a
    /// complete week; gaps break a run.
    pub fn seven_day_minima(&self) -> Vec<(i32, f64)> {
        let mut out: Vec<(i32, f64)> = Vec::new();
        for i in 6..self.flows.len() {
            let week = &self.flows[i - 6..=i];
            if week.iter().any(Option::is_none) {
                continue;
            }
            let mean = week.iter().flatten().sum::<f64>() / 7.0;
            let year = self.date(i).year;
            match out.last_mut() {
                Some(last) if last.0 == year => last.1 = last.1.min(mean),
                _ => out.push((year, mean)),
            }
        }
        out
    }
}

impl Series {
    /// The record with gaps of up to `longest` days filled by a straight line between the
    /// gauged days either side, and how many days were filled. Gaps at the ends and longer
    /// gaps are left alone.
    pub fn filled(&self, longest: usize) -> (Series, usize) {
        let mut flows = self.flows.clone();
        let mut filled = 0;
        let mut i = 0;
        while i < flows.len() {
            if flows[i].is_some() {
                i += 1;
                continue;
            }
            let start = i;
            while i < flows.len() && flows[i].is_none() {
                i += 1;
            }
            let len = i - start;
            if start == 0 || i == flows.len() || len > longest {
                continue;
            }
            let (a, b) = (flows[start - 1].unwrap(), flows[i].unwrap());
            for (k, f) in flows[start..i].iter_mut().enumerate() {
                let t = (k + 1) as f64 / (len + 1) as f64;
                *f = Some(a + t * (b - a));
            }
            filled += len;
        }
        (
            Series {
                start: self.start,
                flows,
            },
            filled,
        )
    }

    /// The mean flow and the share of days gauged in each water year, October to September.
    pub fn water_years(&self) -> Vec<(i32, Option<f64>, f64)> {
        let mut out: Vec<(i32, f64, usize, usize)> = Vec::new();
        for (i, q) in self.flows.iter().enumerate() {
            let wy = self.date(i).water_year();
            if out.last().map(|y| y.0) != Some(wy) {
                out.push((wy, 0.0, 0, 0));
            }
            let y = out.last_mut().expect("a year was just pushed");
            y.3 += 1;
            if let Some(q) = q {
                y.1 += q;
                y.2 += 1;
            }
        }
        out.into_iter()
            .map(|(wy, sum, n, days)| (wy, (n > 0).then(|| sum / n as f64), n as f64 / days as f64))
            .collect()
    }
}
