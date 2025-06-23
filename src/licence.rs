//! Abstraction licences: how much of the river a mill may take down its leat each day.
//!
//! A licence leaves a hands off flow in the river untouched, allows a share of what is above
//! it, caps the rate the leat may draw, and may cap the volume taken in a water year (October
//! to September). Once the year's volume is used the leat is shut until October.

use crate::error::{fraction, not_negative, positive, Error, Result};
use crate::hydrology::{Series, Summary};

/// The terms of an abstraction licence, flows in m3/s and the annual cap in m3.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Licence {
    pub hands_off: f64,
    pub share: f64,
    pub max_rate: f64,
    pub annual_volume: Option<f64>,
    /// A hands off flow for each calendar month, where the licence sets them by season; it
    /// takes the place of the single hands off flow.
    pub by_month: Option<[f64; 12]>,
}

/// A licence worked through a record, day by day.
#[derive(Debug, Clone, PartialEq)]
pub struct Abstraction {
    /// The flow taken each day, `None` where the river was not gauged.
    pub taken: Vec<Option<f64>>,
    /// Days the leat could draw its full rate.
    pub full_days: usize,
    /// Days the hands off flow shut the leat.
    pub shut_days: usize,
    /// Days the annual volume was spent and the leat shut.
    pub capped_days: usize,
    /// Volume taken in each water year, in m3, keyed by the year it ends.
    pub yearly: Vec<(i32, f64)>,
}

impl Licence {
    /// A licence, checking its terms.
    pub fn new(
        hands_off: f64,
        share: f64,
        max_rate: f64,
        annual_volume: Option<f64>,
    ) -> Result<Licence> {
        not_negative("the hands off flow", hands_off)?;
        fraction("the share of flow above the hands off flow", share)?;
        positive("the greatest rate the leat may draw", max_rate)?;
        if let Some(v) = annual_volume {
            positive("the annual volume", v)?;
        }
        if share == 0.0 {
            return Err(Error::range(
                "a licence that allows no share of the flow allows nothing",
            ));
        }
        Ok(Licence {
            hands_off,
            share,
            max_rate,
            annual_volume,
            by_month: None,
        })
    }

    /// Terms of the kind a regulator starts talks from for a low head scheme: nothing below
    /// Q95, half of what is above it, and no more than the mean flow.
    pub fn suggested(summary: &Summary) -> Result<Licence> {
        let q95 = summary
            .duration
            .iter()
            .find(|(p, _)| *p == 95.0)
            .map(|&(_, q)| q)
            .ok_or_else(|| Error::spec("the summary has no Q95"))?;
        Licence::new(q95, 0.5, summary.mean.max(q95 * 1.01), None)
    }

    /// The flow the leat may take with `river` flowing above the intake.
    pub fn take(&self, river: f64) -> f64 {
        if river <= self.hands_off {
            0.0
        } else {
            (self.share * (river - self.hands_off)).min(self.max_rate)
        }
    }

    /// The same licence with a hands off flow for each calendar month.
    pub fn seasonal(self, by_month: [f64; 12]) -> Result<Licence> {
        for (m, q) in by_month.iter().enumerate() {
            not_negative(
                &format!("the hands off flow in {}", crate::date::MONTHS[m]),
                *q,
            )?;
        }
        Ok(Licence {
            by_month: Some(by_month),
            ..self
        })
    }

    /// The hands off flow in calendar month `month`, 1 to 12.
    pub fn hands_off_in(&self, month: u32) -> f64 {
        self.by_month
            .map_or(self.hands_off, |m| m[(month.clamp(1, 12) - 1) as usize])
    }

    /// The flow the leat may take in calendar month `month` with `river` above the intake.
    pub fn take_in(&self, month: u32, river: f64) -> f64 {
        let hof = self.hands_off_in(month);
        if river <= hof {
            0.0
        } else {
            (self.share * (river - hof)).min(self.max_rate)
        }
    }

    /// The flow left in the river past the intake.
    pub fn residual(&self, river: f64) -> f64 {
        river - self.take(river)
    }

    /// Work the licence through a record.
    pub fn apply(&self, series: &Series) -> Abstraction {
        let mut taken = Vec::with_capacity(series.flows.len());
        let (mut full_days, mut shut_days, mut capped_days) = (0, 0, 0);
        let mut yearly: Vec<(i32, f64)> = Vec::new();
        for (i, q) in series.flows.iter().enumerate() {
            let wy = series.date(i).water_year();
            if yearly.last().map(|y| y.0) != Some(wy) {
                yearly.push((wy, 0.0));
            }
            let Some(q) = q else {
                taken.push(None);
                continue;
            };
            let spent = yearly.last().map(|y| y.1).unwrap_or(0.0);
            let month = series.date(i).month;
            let mut t = self.take_in(month, *q);
            if let Some(cap) = self.annual_volume {
                let left = (cap - spent).max(0.0) / 86_400.0;
                if t > 0.0 && left <= 0.0 {
                    capped_days += 1;
                }
                t = t.min(left);
            }
            if self.take_in(month, *q) == 0.0 {
                shut_days += 1;
            } else if t >= self.max_rate * (1.0 - 1e-12) {
                full_days += 1;
            }
            if let Some(y) = yearly.last_mut() {
                y.1 += t * 86_400.0;
            }
            taken.push(Some(t));
        }
        Abstraction {
            taken,
            full_days,
            shut_days,
            capped_days,
            yearly,
        }
    }
}
