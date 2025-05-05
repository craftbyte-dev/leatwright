//! A mill restored to make electricity: the wheel driving a generator through a gearbox.
//!
//! A generator's losses are a fixed part, there however lightly it is loaded, and a part that
//! grows with the square of its load, so its efficiency falls away at light load. The year is
//! worked round the clock from the flow record, and what is made is either used on the site,
//! saving what it would have cost to buy, or exported at the export price.

use crate::error::{fraction, not_negative, positive, Result};
use crate::year::Year;

/// A generator and the gearing to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Generator {
    /// Electrical output at full load, in watts.
    pub rated: f64,
    /// Losses at no load, as a share of the rating.
    pub no_load: f64,
    /// Losses that grow with the square of the load, as a share of the rating at full load.
    pub load_loss: f64,
    /// Efficiency of the gearbox or belts from the wheelshaft.
    pub gearbox: f64,
}

impl Generator {
    /// A generator with the losses of a small induction machine.
    pub fn new(rated: f64) -> Result<Generator> {
        positive("a generator's rating", rated)?;
        Ok(Generator {
            rated,
            no_load: 0.03,
            load_loss: 0.05,
            gearbox: 0.95,
        })
    }

    /// Electrical output from `shaft` watts at the wheelshaft: the gearbox takes its share,
    /// the generator its losses, and it gives no more than its rating.
    pub fn output(&self, shaft: f64) -> f64 {
        let input = shaft.max(0.0) * self.gearbox;
        // solve input = out + rated (no_load + load_loss (out / rated)^2) for out
        let (a, b, c) = (
            self.load_loss / self.rated,
            1.0,
            self.rated * self.no_load - input,
        );
        if c >= 0.0 {
            return 0.0;
        }
        let out = (-b + (b * b - 4.0 * a * c).sqrt()) / (2.0 * a);
        out.min(self.rated)
    }

    /// Efficiency from the wheelshaft to the terminals at `shaft` watts.
    pub fn efficiency(&self, shaft: f64) -> f64 {
        if shaft <= 0.0 {
            0.0
        } else {
            self.output(shaft) / shaft
        }
    }
}

/// What the electricity is worth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prices {
    /// Paid for each kWh exported.
    pub export: f64,
    /// Saved for each kWh used on site rather than bought.
    pub import: f64,
    /// Share of what is made that the site uses itself.
    pub own_use: f64,
}

impl Prices {
    /// Prices, checking them.
    pub fn new(export: f64, import: f64, own_use: f64) -> Result<Prices> {
        not_negative("the export price", export)?;
        not_negative("the import price", import)?;
        fraction("the share used on site", own_use)?;
        Ok(Prices {
            export,
            import,
            own_use,
        })
    }
}

/// A year of generation.
#[derive(Debug, Clone, PartialEq)]
pub struct Generation {
    /// Electricity made in an average year, kWh.
    pub energy: f64,
    /// That over what the generator would make at full load all year.
    pub capacity_factor: f64,
    /// Months' electricity, kWh, over the whole record.
    pub monthly: [f64; 12],
    /// Value in an average year at the prices given.
    pub value: f64,
}

/// Work the generator through a year worked round the clock.
pub fn generate(year: &Year, g: &Generator, prices: &Prices) -> Generation {
    let mut monthly = [0.0; 12];
    let mut total = 0.0;
    let mut gauged = 0usize;
    for d in &year.days {
        if d.river.is_none() {
            continue;
        }
        gauged += 1;
        let kwh = g.output(d.power) * year.hours / 1000.0;
        monthly[d.date.month as usize - 1] += kwh;
        total += kwh;
    }
    let energy = total / gauged.max(1) as f64 * 365.25;
    let capacity_factor = energy / (g.rated / 1000.0 * 8766.0);
    let value = energy * (prices.own_use * prices.import + (1.0 - prices.own_use) * prices.export);
    Generation {
        energy,
        capacity_factor,
        monthly,
        value,
    }
}
