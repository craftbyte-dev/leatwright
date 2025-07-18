//! A day at the mill: the pond drawn down while the wheel works and filled again while it
//! stands, minute by minute.
//!
//! The wheel stands directly under the pond, so the fall it works under is the pond level less
//! the tail. As the pond is drawn down the fall shrinks and the wheel makes less, until the
//! level is too low for it to work at all and the miller must stop and let the pond fill.

use crate::error::{Error, Result};
use crate::machine::Machine;
use crate::pond::Pond;

/// A spell of work, in minutes after midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spell {
    pub start: u32,
    pub end: u32,
}

/// Read working hours written as `06:00-12:00,13:00-17:30`.
pub fn parse_hours(text: &str) -> Result<Vec<Spell>> {
    let minute = |t: &str| -> Result<u32> {
        let (h, m) = t.trim().split_once(':').ok_or_else(|| Error::Parse {
            what: "a time (07:30)",
            text: t.to_string(),
        })?;
        let (h, m): (u32, u32) = (
            h.parse().map_err(|_| Error::Parse {
                what: "an hour",
                text: t.to_string(),
            })?,
            m.parse().map_err(|_| Error::Parse {
                what: "a minute",
                text: t.to_string(),
            })?,
        );
        if h > 24 || m > 59 || (h == 24 && m > 0) {
            return Err(Error::range(format!("{t} is not a time of day")));
        }
        Ok(h * 60 + m)
    };
    let mut spells: Vec<Spell> = Vec::new();
    for part in text.split(',') {
        let (a, b) = part.split_once('-').ok_or_else(|| Error::Parse {
            what: "a spell (06:00-12:00)",
            text: part.to_string(),
        })?;
        let s = Spell {
            start: minute(a)?,
            end: minute(b)?,
        };
        if s.end <= s.start {
            return Err(Error::range(format!(
                "{} ends before it starts",
                part.trim()
            )));
        }
        if spells.last().is_some_and(|l| s.start < l.end) {
            return Err(Error::range(
                "spells of work must run in order without overlapping",
            ));
        }
        spells.push(s);
    }
    Ok(spells)
}

/// The mill's day, set up.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    pub pond: Pond,
    pub wheel: Machine,
    pub tail: f64,
    /// Stream flow into the pond, steady through the day.
    pub inflow: f64,
    /// Flow the wheel draws while working.
    pub draw: f64,
    /// Speed the wheel runs at.
    pub rpm: f64,
    pub spells: Vec<Spell>,
}

/// One sample of the day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub minute: u32,
    pub level: f64,
    pub power: f64,
    pub spill: f64,
}

/// What the day came to.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub samples: Vec<Sample>,
    /// Hours the wheel worked.
    pub worked: f64,
    /// Hours meant for work lost to low water.
    pub lost: f64,
    /// Energy at the shaft, kWh.
    pub energy: f64,
    pub lowest: f64,
    /// Level at midnight.
    pub end_level: f64,
    /// Water over the bywash, m3.
    pub spilled: f64,
}

impl Outcome {
    /// The samples as CSV: minute, time, pond level in metres, shaft power in kW and spill
    /// in m3/s.
    pub fn csv(&self) -> String {
        let mut s = String::from("minute,time,level_m,power_kw,spill_m3s\n");
        for x in &self.samples {
            s.push_str(&format!(
                "{},{:02}:{:02},{:.4},{:.3},{:.4}\n",
                x.minute,
                x.minute / 60,
                x.minute % 60,
                x.level,
                x.power / 1000.0,
                x.spill
            ));
        }
        s
    }

    /// The wheel's mean shaft power over the hours it ran, in watts.
    pub fn mean_power(&self) -> f64 {
        if self.worked > 0.0 {
            self.energy * 1000.0 / self.worked
        } else {
            0.0
        }
    }
}

impl Day {
    /// The wheel's power with the pond at `level`, or nothing when the fall will not serve.
    pub fn power_at(&self, level: f64) -> f64 {
        let head = level - self.tail;
        if head <= 0.0 {
            return 0.0;
        }
        self.wheel
            .with_head(head)
            .and_then(|w| w.perform(self.draw, self.rpm))
            .map(|p| p.shaft_power)
            .unwrap_or(0.0)
    }

    /// Work through the day from midnight with the pond at `start`, a minute at a time.
    pub fn run(&self, start: f64) -> Result<Outcome> {
        crate::error::positive("the wheel's draw", self.draw)?;
        crate::error::not_negative("the inflow", self.inflow)?;
        // the power curve against level, worked once rather than every minute
        let (lo, hi) = (self.pond.floor(), self.pond.crest() + 0.3);
        let table: Vec<f64> = crate::numeric::linspace(lo, hi, 40);
        let powers: Vec<f64> = table.iter().map(|&z| self.power_at(z)).collect();
        let mut volume = self.pond.storage(start.max(lo));
        let (mut worked, mut lost, mut energy, mut spilled) = (0.0, 0.0, 0.0, 0.0);
        let mut lowest = f64::INFINITY;
        let mut samples = Vec::new();
        for minute in 0..24 * 60u32 {
            let level = self.pond.level_for(volume)?;
            lowest = lowest.min(level);
            let wanted = self
                .spells
                .iter()
                .any(|s| minute >= s.start && minute < s.end);
            let power = if wanted {
                crate::numeric::interpolate(&table, &powers, level)
            } else {
                0.0
            };
            let running = wanted && power > 0.0;
            if running {
                worked += 1.0 / 60.0;
                energy += power / 1000.0 / 60.0;
            } else if wanted {
                lost += 1.0 / 60.0;
            }
            let spill = self.pond.spill(level);
            let out = if running { self.draw } else { 0.0 } + spill;
            spilled += spill * 60.0;
            volume = (volume + (self.inflow - out) * 60.0).max(0.0);
            if minute % 10 == 0 {
                samples.push(Sample {
                    minute,
                    level,
                    power: if running { power } else { 0.0 },
                    spill,
                });
            }
        }
        Ok(Outcome {
            samples,
            worked,
            lost,
            energy,
            lowest,
            end_level: self.pond.level_for(volume)?,
            spilled,
        })
    }
}
