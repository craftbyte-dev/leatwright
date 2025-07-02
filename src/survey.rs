//! Levelling by rise and fall: the survey that settles the fall from the leat's intake to the
//! tail, and so the head a restored wheel can have.
//!
//! A booking lists each staff position with its backsight, intermediate sight or foresight.
//! The first reading of each set up is a backsight; a change point carries the foresight that
//! closes one set up and the backsight that opens the next. Each reading after the first in a
//! set up is a rise or a fall from the one before, and the reduced levels follow from the
//! starting benchmark. The arithmetic is checked three ways: the sum of backsights less
//! foresights, the sum of rises less falls, and the last level less the first must agree.

use crate::error::{Error, Result};
use crate::units::{self, Dimension};

/// One line of a level book.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub station: String,
    pub backsight: Option<f64>,
    pub intermediate: Option<f64>,
    pub foresight: Option<f64>,
    pub remark: String,
}

/// A reduced line of the book.
#[derive(Debug, Clone, PartialEq)]
pub struct Reduced {
    pub station: String,
    pub rise: f64,
    pub fall: f64,
    pub level: f64,
    pub remark: String,
}

/// A whole booking reduced.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub lines: Vec<Reduced>,
    pub sum_backsights: f64,
    pub sum_foresights: f64,
    pub sum_rises: f64,
    pub sum_falls: f64,
    /// Number of set ups.
    pub setups: usize,
}

impl Book {
    /// True when the three checks agree to a tenth of a millimetre.
    pub fn checks(&self) -> bool {
        let a = self.sum_backsights - self.sum_foresights;
        let b = self.sum_rises - self.sum_falls;
        let c = self.lines.last().map_or(0.0, |l| l.level)
            - self.lines.first().map_or(0.0, |l| l.level);
        (a - b).abs() < 1e-4 && (b - c).abs() < 1e-4
    }

    /// The level of a station by name, the last time it was read.
    pub fn level_of(&self, station: &str) -> Option<f64> {
        self.lines
            .iter()
            .rev()
            .find(|l| l.station.eq_ignore_ascii_case(station))
            .map(|l| l.level)
    }
}

/// Read a level book from CSV text: a heading `station,bs m,is m,fs m,remark` naming the unit
/// the staff reads in, then a line per staff position with the sights it has.
pub fn read_book(source: &str, text: &str) -> Result<Vec<Reading>> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let head = lines
        .next()
        .ok_or_else(|| Error::spec(format!("{source}: the file is empty")))?;
    let cols: Vec<&str> = head.split(',').map(str::trim).collect();
    if cols.len() < 4 || !cols[0].eq_ignore_ascii_case("station") {
        return Err(Error::spec(format!(
            "{source}: the heading should read station,bs m,is m,fs m,remark"
        )));
    }
    let unit = cols[1]
        .strip_prefix("bs")
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .unwrap_or("m");
    let scale = units::factor(Dimension::Length, unit).ok_or_else(|| Error::Unit {
        what: "a staff reading",
        unit: unit.to_string(),
    })?;
    let mut out = Vec::new();
    for (n, line) in lines.enumerate() {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        let sight = |i: usize| -> Result<Option<f64>> {
            match cells.get(i).copied().unwrap_or("") {
                "" => Ok(None),
                c => c
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .map(|v| Some(v * scale))
                    .ok_or_else(|| {
                        Error::spec(format!(
                            "{source} line {}: cannot read a staff reading from {c:?}",
                            n + 2
                        ))
                    }),
            }
        };
        let r = Reading {
            station: cells[0].to_string(),
            backsight: sight(1)?,
            intermediate: sight(2)?,
            foresight: sight(3)?,
            remark: cells.get(4).copied().unwrap_or("").to_string(),
        };
        if r.intermediate.is_some() && (r.backsight.is_some() || r.foresight.is_some()) {
            return Err(Error::spec(format!(
                "{source} line {}: an intermediate sight stands alone",
                n + 2
            )));
        }
        if r.backsight.is_none() && r.intermediate.is_none() && r.foresight.is_none() {
            return Err(Error::spec(format!(
                "{source} line {}: no sight booked",
                n + 2
            )));
        }
        out.push(r);
    }
    Ok(out)
}

/// Reduce a booking from the level of its first station.
pub fn reduce(readings: &[Reading], start: f64) -> Result<Book> {
    let first = readings
        .first()
        .ok_or_else(|| Error::spec("the book has no readings"))?;
    let mut last = first
        .backsight
        .ok_or_else(|| Error::spec("a level book starts with a backsight on the benchmark"))?;
    if first.foresight.is_some() || first.intermediate.is_some() {
        return Err(Error::spec("the first line carries only the backsight"));
    }
    let mut level = start;
    let mut lines = vec![Reduced {
        station: first.station.clone(),
        rise: 0.0,
        fall: 0.0,
        level,
        remark: first.remark.clone(),
    }];
    let (mut bs, mut fs, mut rises, mut falls) = (last, 0.0, 0.0, 0.0);
    let mut setups = 1;
    for (i, r) in readings.iter().enumerate().skip(1) {
        let now = r.intermediate.or(r.foresight).ok_or_else(|| {
            Error::spec(format!(
                "line {} ({}): a backsight with no foresight before it",
                i + 1,
                r.station
            ))
        })?;
        let diff = last - now;
        let (rise, fall) = if diff >= 0.0 {
            (diff, 0.0)
        } else {
            (0.0, -diff)
        };
        rises += rise;
        falls += fall;
        level += diff;
        if let Some(f) = r.foresight {
            fs += f;
        }
        last = now;
        if let Some(b) = r.backsight {
            bs += b;
            last = b;
            setups += 1;
        }
        lines.push(Reduced {
            station: r.station.clone(),
            rise,
            fall,
            level,
            remark: r.remark.clone(),
        });
    }
    if readings.last().is_some_and(|r| r.backsight.is_some()) {
        return Err(Error::spec(
            "the book ends on a backsight: close it with a foresight",
        ));
    }
    Ok(Book {
        lines,
        sum_backsights: bs,
        sum_foresights: fs,
        sum_rises: rises,
        sum_falls: falls,
        setups,
    })
}

/// The misclosure allowed on a closed levelling of `setups` set ups, in metres: five
/// millimetres times the square root of the set ups, ordinary site levelling.
pub fn allowance(setups: usize) -> f64 {
    0.005 * (setups as f64).sqrt()
}

/// How a booking closes on a level known beforehand.
#[derive(Debug, Clone, PartialEq)]
pub struct Closure {
    /// Reduced level less known level at the closing station.
    pub misclosure: f64,
    pub allowed: f64,
    /// Levels with the misclosure spread back through the set ups.
    pub adjusted: Vec<f64>,
}

impl Closure {
    /// True when the misclosure is within the allowance.
    pub fn acceptable(&self) -> bool {
        self.misclosure.abs() <= self.allowed
    }
}

impl Book {
    /// Close the booking on `station`, whose level is known to be `known`: the misclosure is
    /// shared out in proportion to the set ups before each line, the first set up's lines
    /// taking a share of one, and so on.
    pub fn close_on(&self, readings: &[Reading], station: &str, known: f64) -> Result<Closure> {
        let at = self
            .lines
            .iter()
            .rposition(|l| l.station.eq_ignore_ascii_case(station))
            .ok_or_else(|| Error::spec(format!("no station {station:?} in the book")))?;
        let misclosure = self.lines[at].level - known;
        let mut setup = 1usize;
        let mut adjusted = Vec::with_capacity(self.lines.len());
        let total = readings[..=at]
            .iter()
            .skip(1)
            .filter(|r| r.backsight.is_some())
            .count()
            + 1;
        for (i, (l, r)) in self.lines.iter().zip(readings).enumerate() {
            let share = if i == 0 {
                0.0
            } else {
                setup as f64 / total as f64
            };
            adjusted.push(l.level - misclosure * share.min(1.0));
            if i > 0 && r.backsight.is_some() {
                setup += 1;
            }
        }
        Ok(Closure {
            misclosure,
            allowed: allowance(total),
            adjusted,
        })
    }
}

/// One line reduced by height of collimation: the instrument's height for its set up, and
/// the level of the staff position.
#[derive(Debug, Clone, PartialEq)]
pub struct Collimated {
    pub station: String,
    pub collimation: f64,
    pub level: f64,
}

/// Reduce a booking by height of collimation, the other way of reducing a level book: each
/// backsight added to its station's level gives the height of the instrument, and every
/// other sight taken from that height gives a level. The method's own arithmetic check is
/// laborious by hand; here its levels are held to agree with those found by rise and fall.
pub fn collimate(readings: &[Reading], start: f64) -> Result<Vec<Collimated>> {
    let first = readings
        .first()
        .ok_or_else(|| Error::spec("the book has no readings"))?;
    let bs = first
        .backsight
        .ok_or_else(|| Error::spec("a level book starts with a backsight on the benchmark"))?;
    let mut height = start + bs;
    let mut out = vec![Collimated {
        station: first.station.clone(),
        collimation: height,
        level: start,
    }];
    for (i, r) in readings.iter().enumerate().skip(1) {
        let sight = r.intermediate.or(r.foresight).ok_or_else(|| {
            Error::spec(format!(
                "line {} ({}): a backsight with no foresight before it",
                i + 1,
                r.station
            ))
        })?;
        let level = height - sight;
        out.push(Collimated {
            station: r.station.clone(),
            collimation: height,
            level,
        });
        if let Some(b) = r.backsight {
            height = level + b;
        }
    }
    Ok(out)
}
