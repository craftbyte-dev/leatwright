//! The rules for the gearing, the stones and their wear, and the wheelshaft.

use super::*;

/// The gearing's rules: hunting teeth, and cogs within their working stress.
pub fn gearing_rules(mill: &Mill, p: &Performance) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    let Some(g) = &mill.gearing else {
        return Ok(out);
    };
    let mut seen = Vec::new();
    for t in &g.trains {
        for m in t.not_hunting() {
            let pair = (
                m.driver.name.clone(),
                m.driven.name.clone(),
                m.driver.teeth,
                m.driven.teeth,
            );
            if !seen.contains(&pair) {
                out.push(warn(
                    "gearing",
                    format!(
                        "{} of {} and {} of {} share a factor and do not hunt: the same teeth meet every {} turns",
                        m.driver.name, m.driver.teeth, m.driven.name, m.driven.teeth, m.turns_to_repeat()
                    ),
                ));
                seen.push(pair);
            }
        }
    }
    let t = &g.trains[0];
    let mut rpm = p.rpm;
    for m in &t.meshes {
        let load = m.load(p.shaft_power, rpm, g.face)?;
        let (cogs, pinion) = load.usage(&g.cogs, &g.pinions);
        for (what, use_, material) in [
            (&m.driver.name, cogs, g.cogs.name),
            (&m.driven.name, pinion, g.pinions.name),
        ] {
            if use_ > 1.0 {
                out.push(fault(
                    "gearing",
                    format!(
                        "the {what}'s {material} teeth work at {:.0}% of their working stress",
                        100.0 * use_
                    ),
                ));
            } else if use_ > 0.8 {
                out.push(warn(
                    "gearing",
                    format!(
                        "the {what}'s {material} teeth work at {:.0}% of their working stress",
                        100.0 * use_
                    ),
                ));
            }
        }
        if load.speed > COG_SPEED && ["hornbeam", "apple", "beech", "oak"].contains(&g.cogs.name) {
            out.push(warn(
                "gearing",
                format!(
                    "the {}'s wooden cogs run at {:.1} m/s on the pitch line; over {COG_SPEED} they knock and wear",
                    m.driver.name, load.speed
                ),
            ));
        }
        rpm *= m.step_up();
    }
    Ok(out)
}

/// The stones' rules: run at a sound skirt speed, with power enough to grind.
pub fn stone_rules(mill: &Mill, p: &Performance) -> Vec<Finding> {
    let mut out = Vec::new();
    if mill.stones.is_empty() {
        return out;
    }
    let (lo, hi) = crate::stones::RIM_SPEEDS;
    for w in mill.stone_work(p.shaft_power, p.rpm, mill.gear_loss()) {
        let s = mill
            .stones
            .iter()
            .find(|s| s.name == w.name)
            .expect("work comes from the stones");
        let skirt = s.pair.rim_speed(w.rpm);
        if skirt < lo || skirt > hi {
            out.push(warn(
                "stones",
                format!(
                    "the {} run their skirt at {skirt:.1} m/s; millers kept to {lo} to {hi}",
                    w.name
                ),
            ));
        }
        if w.power < 1.2 * s.pair.idle_power(w.rpm) {
            out.push(fault("stones", format!("the {} get too little power to grind: hardly more than turning them empty takes", w.name)));
        }
    }
    out
}

/// The stones' wear: a runner that a year's work through the record would wear out within
/// five years.
pub fn wear_rules(mill: &Mill) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    if mill.series.is_none() || mill.stones.is_empty() {
        return Ok(out);
    }
    let energy = crate::year::work(mill, 10.0)?.yearly_energy();
    let pairs = mill.stones.len() as f64;
    for s in &mill.stones {
        let tonnes = energy / s.product.energy / pairs;
        if let Some(years) = s.pair.runner_life(tonnes) {
            if years < 5.0 {
                out.push(warn(
                    "stones",
                    format!("the {} runner, grinding {tonnes:.0} t a year, is worn out in {years:.1} years", s.name),
                ));
            }
        }
    }
    Ok(out)
}

/// The shaft's rules: as thick as the loads need, and stiff enough.
pub fn shaft_rules(mill: &Mill, p: &Performance) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    let (Some(sh), Machine::Overshot(o)) = (&mill.shaft, &mill.wheel) else {
        return Ok(out);
    };
    let water = o.water_carried(mill.flow, p.rpm)?;
    let load = crate::shaft::Loading::new(
        sh.span,
        sh.offset,
        mill.wheel_mass + water + sh.pit_mass,
        p.torque,
    )?;
    let need = load.size(&sh.material);
    let (gd, gl) = sh.gudgeon;
    let heavier = need.reactions.0.max(need.reactions.1);
    let pressure = crate::shaft::gudgeon_pressure(heavier, gd, gl);
    if pressure > crate::shaft::GUDGEON_PRESSURE {
        out.push(warn(
            "shaft",
            format!(
                "the heavier gudgeon bears {:.1} MPa on its brass, over the {:.0} a slow journal stands",
                pressure / 1e6,
                crate::shaft::GUDGEON_PRESSURE / 1e6
            ),
        ));
    }
    if let Some(d) = sh.diameter {
        if d < need.diameter {
            out.push(fault(
                "shaft",
                format!(
                    "built {:.0} mm through, it needs {:.0} mm of {}",
                    d * 1e3,
                    need.diameter * 1e3,
                    sh.material.name
                ),
            ));
        }
        // sag goes as the inverse fourth power of the diameter
        let sag = need.deflection * (need.diameter / d).powi(4);
        if sag > sh.span / 1000.0 {
            out.push(warn(
                "shaft",
                format!(
                    "it sags {:.1} mm under the wheel, over a thousandth of its span",
                    sag * 1e3
                ),
            ));
        }
    }
    Ok(out)
}

/// Fastest pitch line speed wooden cogs run at before they knock and wear, in m/s.
pub const COG_SPEED: f64 = 3.0;
