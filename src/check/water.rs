//! The water's rules: the leat, the licence, the screen, the pond, the tail and the record.

use super::*;

/// The water's rules: the leat, the licence, the pond, the tail and the record.
pub fn water_rules(mill: &Mill) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    if let Some(leat) = &mill.leat {
        // weed by midsummer raises the water: the freeboard is judged then, the rest as dug
        let summer = leat.in_summer().uniform(mill.flow)?;
        for r in &summer {
            for n in r.notes.iter().filter(|n| n.contains("freeboard")) {
                out.push(warn("leat", format!("{} by midsummer: {n}", r.name)));
            }
        }
        for r in leat.uniform(mill.flow)? {
            for n in r.notes {
                out.push(warn("leat", format!("{}: {n}", r.name)));
            }
        }
        if let (Some(river), Some(head)) = (mill.intake_level, mill.head_level) {
            let cap = leat.capacity(river, head)?;
            if cap < mill.flow {
                out.push(fault(
                    "leat",
                    format!("it carries {cap:.3} m3/s with the river at its ordinary level, less than the {:.3} m3/s the wheel is set for", mill.flow),
                ));
            }
        }
    }
    if let (Some(_), Some(river), Some(_)) = (mill.intake, mill.intake_level, &mill.leat) {
        if let Err(why) = mill.gate_setting(river)?.opening {
            out.push(fault("intake", format!("at the river's ordinary level the head gate cannot pass the wheel's flow: {why}")));
        }
    }
    if let Some(l) = &mill.licence {
        if l.max_rate < mill.flow {
            out.push(warn(
                "licence",
                format!(
                    "the wheel is set for {:.3} m3/s but the licence allows at most {:.3}",
                    mill.flow, l.max_rate
                ),
            ));
        }
    }
    if let Some((s, class)) = &mill.screen {
        for short in s.shortfalls(mill.flow, class) {
            out.push(warn("screen", short));
        }
        let loss = s.head_loss(mill.flow, 0.3)?;
        if loss > 0.05 * mill.wheel.head() {
            out.push(warn(
                "screen",
                format!(
                    "partly blinded it costs {:.0} mm of head, over a twentieth of the fall",
                    loss * 1e3
                ),
            ));
        }
    }
    if let Some(p) = &mill.pond {
        let hours = p.storage(p.crest()) / mill.flow / 3600.0;
        if hours < 2.0 {
            out.push(warn(
                "pond",
                format!(
                    "full, it feeds the wheel for only {hours:.1} hours with nothing coming in"
                ),
            ));
        }
    }
    if let Some(s) = &mill.series {
        if s.completeness() < 0.9 {
            out.push(warn(
                "record",
                format!(
                    "only {:.0}% of its days were gauged",
                    100.0 * s.completeness()
                ),
            ));
        }
        if mill.rating.is_some() && mill.wheel_bottom().is_some() {
            let y = crate::year::work(mill, 24.0)?;
            let tail: usize = y.months.iter().map(|m| m.tail).sum();
            let per_year = tail as f64 / (s.flows.len() as f64 / 365.25);
            if per_year > 20.0 {
                out.push(warn(
                    "tail",
                    format!("the wheel works in tail water on {per_year:.0} days a year"),
                ));
            }
        }
    }
    Ok(out)
}
