//! A first estimate of what a restoration costs, for a mill trust's budget or a grant bid.
//!
//! The rates are round figures for work in England in 2025, labour included, and are meant
//! for a first budget only: a millwright's quotation replaces every one of them.

use crate::error::Result;
use crate::machine::Machine;
use crate::mill::Mill;

/// Pounds a kilogram for a new timber wheel, built and hung.
pub const TIMBER_WHEEL: f64 = 14.0;
/// Pounds a kilogram for a new iron wheel, cast, built and hung.
pub const IRON_WHEEL: f64 = 10.0;
/// Pounds for each new hornbeam cog, made and fitted.
pub const COG: f64 = 45.0;
/// Pounds for each pinion tooth, cast.
pub const PINION_TOOTH: f64 = 30.0;
/// Pounds to dress a pair of stones.
pub const DRESSING: f64 = 650.0;
/// Pounds a metre to dredge and repair a leat.
pub const LEAT: f64 = 28.0;
/// Pounds a metre of width for a new sluice gate and its gear.
pub const SLUICE: f64 = 3_800.0;
/// Pounds a square metre of screen face.
pub const SCREEN: f64 = 1_600.0;
/// Pounds a kilowatt for a generator, gearbox and controls.
pub const GENERATOR: f64 = 1_300.0;

/// One item of the estimate.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub what: String,
    pub pounds: f64,
}

/// The estimate for a mill; with a generator of `rated` watts when one is wanted.
pub fn estimate(mill: &Mill, rated: Option<f64>) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    if let Machine::Overshot(o) = &mill.wheel {
        let lines = crate::bom::bill(&o.buckets, crate::shaft::Build::Timber)?;
        let kg = crate::bom::total(&lines);
        items.push(Item {
            what: format!("new timber wheel, {kg:.0} kg of work"),
            pounds: kg * TIMBER_WHEEL,
        });
    } else {
        // paddle and impulse wheels are reckoned by their weight as given, else by size
        let kg = if mill.wheel_mass > 0.0 {
            mill.wheel_mass
        } else {
            600.0 * mill.wheel.radius() * mill.wheel_width()
        };
        items.push(Item {
            what: format!("new iron wheel, {kg:.0} kg"),
            pounds: kg * IRON_WHEEL,
        });
    }
    if let Some(g) = &mill.gearing {
        let t = &g.trains[0];
        let cogs: u32 = t.meshes.iter().map(|m| m.driver.teeth).sum::<u32>();
        let pinions: u32 = g
            .trains
            .iter()
            .flat_map(|t| t.meshes.iter().map(|m| m.driven.teeth))
            .sum::<u32>();
        items.push(Item {
            what: format!("{cogs} new cogs"),
            pounds: cogs as f64 * COG,
        });
        items.push(Item {
            what: format!("{pinions} pinion teeth recast"),
            pounds: pinions as f64 * PINION_TOOTH,
        });
    }
    if !mill.stones.is_empty() {
        items.push(Item {
            what: format!("dressing {} pairs of stones", mill.stones.len()),
            pounds: mill.stones.len() as f64 * DRESSING,
        });
    }
    if let Some(leat) = &mill.leat {
        items.push(Item {
            what: format!("dredging {:.0} m of leat", leat.length()),
            pounds: leat.length() * LEAT,
        });
    }
    // a gate at the intake and one at the pentrough, each as wide as the wheel
    items.push(Item {
        what: "two sluice gates".into(),
        pounds: 2.0 * SLUICE * mill.wheel_width().max(0.6),
    });
    if let Some((s, _)) = &mill.screen {
        items.push(Item {
            what: format!("screen of {:.1} m2", s.face_area()),
            pounds: s.face_area() * SCREEN,
        });
    }
    if let Some(r) = rated {
        items.push(Item {
            what: format!("generator of {:.1} kW with its controls", r / 1000.0),
            pounds: r / 1000.0 * GENERATOR,
        });
    }
    Ok(items)
}

/// The total of an estimate.
pub fn total(items: &[Item]) -> f64 {
    items.iter().map(|i| i.pounds).sum()
}

/// Years to pay back `pounds` at `a_year` pounds a year; `None` when nothing comes back.
pub fn payback(pounds: f64, a_year: f64) -> Option<f64> {
    (a_year > 0.0).then(|| pounds / a_year)
}
