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
                let v: f64 = cell.parse().map_err(|_| {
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
