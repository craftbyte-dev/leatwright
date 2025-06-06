//! The mill worked through its flow record a day at a time.
//!
//! Each day the leat takes what the licence allows, up to the flow the wheel is set for; the
//! wheel makes what that flow gives it, less what the tail water costs in flood. Too little
//! water and the wheel stands. Power against flow and against tail level are worked once and
//! read off for each day, since the full wheel model is too slow to run thousands of times.

use crate::date::Date;
use crate::error::{Error, Result};
use crate::mill::Mill;
use crate::numeric::{interpolate, linspace};

/// The least share of its set flow a wheel will turn on usefully.
pub const LEAST_SHARE: f64 = 0.2;

/// One day of the record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayWork {
    pub date: Date,
    /// River flow, `None` on a missing day.
    pub river: Option<f64>,
    /// Flow onto the wheel.
    pub flow: f64,
    /// Mean shaft power through the hours worked.
    pub power: f64,
    /// True when the tail water cost the wheel a tenth or more.
    pub tail_bound: bool,
}

/// A calendar month's totals.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Month {
    pub days: usize,
    pub full: usize,
    pub short: usize,
    pub stood: usize,
    pub tail: usize,
    /// Work at the shaft, kWh.
    pub energy: f64,
}

/// The record worked through.
#[derive(Debug, Clone, PartialEq)]
pub struct Year {
    pub days: Vec<DayWork>,
    pub months: [Month; 12],
    /// Hours worked each day.
    pub hours: f64,
}

impl Year {
    /// Work at the shaft over the whole record, kWh.
    pub fn energy(&self) -> f64 {
        self.months.iter().map(|m| m.energy).sum()
    }

    /// Mean work a year, kWh.
    pub fn yearly_energy(&self) -> f64 {
        let gauged = self.days.iter().filter(|d| d.river.is_some()).count();
        self.energy() / gauged.max(1) as f64 * 365.25
    }
}

/// Work `mill` through its flow record, `hours` a day.
pub fn work(mill: &Mill, hours: f64) -> Result<Year> {
    if !(0.0..=24.0).contains(&hours) || hours == 0.0 {
        return Err(Error::range("a working day is up to 24 hours"));
    }
    let series = mill
        .series
        .as_ref()
        .ok_or_else(|| Error::spec(format!("{} has no flow record", mill.name)))?;
    let rpm = match mill.rpm {
        Some(n) => n,
        None => mill.wheel.best_speed(mill.flow)?.rpm,
    };
    let flows = linspace(LEAST_SHARE * mill.flow, mill.flow, 12);
    let powers = flows
        .iter()
        .map(|&q| mill.wheel.perform(q, rpm).map(|p| p.shaft_power))
        .collect::<Result<Vec<_>>>()?;
    // the tail's cost as a share of the power, against river flow
    let top = series.known().into_iter().fold(0.0, f64::max);
    let tail_table = mill.tail_table(rpm, top)?;
    let mut months = [Month::default(); 12];
    let mut days = Vec::with_capacity(series.flows.len());
    for (i, q) in series.flows.iter().enumerate() {
        let date = series.date(i);
        let m = &mut months[date.month as usize - 1];
        m.days += 1;
        let Some(river) = *q else {
            days.push(DayWork {
                date,
                river: None,
                flow: 0.0,
                power: 0.0,
                tail_bound: false,
            });
            continue;
        };
        let available = mill.licence.map_or(river, |l| l.take(river));
        let flow = available.min(mill.flow);
        let mut power = if flow >= LEAST_SHARE * mill.flow {
            interpolate(&flows, &powers, flow)
        } else {
            0.0
        };
        let mut tail_bound = false;
        if let (Some(table), Some(r)) = (&tail_table, mill.rating) {
            let share = table.share(r.level(river));
            tail_bound = share < 0.9;
            power *= share;
        }
        if power <= 0.0 {
            m.stood += 1;
        } else if flow >= mill.flow * (1.0 - 1e-9) {
            m.full += 1;
        } else {
            m.short += 1;
        }
        if tail_bound {
            m.tail += 1;
        }
        m.energy += power * hours / 1000.0;
        days.push(DayWork {
            date,
            river: Some(river),
            flow,
            power,
            tail_bound,
        });
    }
    Ok(Year {
        days,
        months,
        hours,
    })
}
