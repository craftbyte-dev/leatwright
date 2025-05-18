//! A mill's figures in a form other programs can read, written as JSON.

use crate::error::Result;
use crate::mill::Mill;
use serde::Serialize;

/// One pair of stones at work.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StoneFigures {
    pub name: String,
    pub rpm: f64,
    pub power_w: f64,
    pub grain_kg_per_h: f64,
    pub product: String,
}

/// One finding of the check.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FindingFigures {
    pub part: String,
    pub severity: String,
    pub message: String,
}

/// The mill's figures, all in SI units.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Summary {
    pub name: String,
    pub kind: String,
    pub head_m: f64,
    pub flow_m3s: f64,
    pub rpm: f64,
    pub rim_speed_ms: f64,
    pub shaft_power_w: f64,
    pub torque_nm: f64,
    pub efficiency: f64,
    pub stones: Vec<StoneFigures>,
    pub findings: Vec<FindingFigures>,
}

/// The findings alone, as JSON values.
pub fn findings(mill: &Mill) -> Result<Vec<FindingFigures>> {
    Ok(crate::check::check(mill)?
        .into_iter()
        .map(|f| FindingFigures {
            part: f.part.to_string(),
            severity: f.severity.word().to_string(),
            message: f.message,
        })
        .collect())
}

/// Work the mill and gather its figures.
pub fn summarise(mill: &Mill) -> Result<Summary> {
    let p = mill.working_point()?;
    let meshes = mill
        .gearing
        .as_ref()
        .map_or(0, |g| g.trains[0].meshes.len());
    let loss = 1.0 - (1.0 - crate::mill::MESH_LOSS).powi(meshes as i32);
    let stones = mill
        .stone_work(p.shaft_power, p.rpm, loss)
        .into_iter()
        .zip(&mill.stones)
        .map(|(w, s)| StoneFigures {
            name: w.name,
            rpm: w.rpm,
            power_w: w.power,
            grain_kg_per_h: w.rate,
            product: s.product.name.to_string(),
        })
        .collect();
    Ok(Summary {
        name: mill.name.clone(),
        kind: mill.wheel.kind().name().to_string(),
        head_m: mill.wheel.head(),
        flow_m3s: mill.flow,
        rpm: p.rpm,
        rim_speed_ms: p.rim_speed,
        shaft_power_w: p.shaft_power,
        torque_nm: p.torque,
        efficiency: p.efficiency,
        stones,
        findings: findings(mill)?,
    })
}

/// Pretty printed JSON with a closing newline.
pub fn to_json<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string_pretty(value)
        .map(|s| s + "\n")
        .map_err(|e| crate::error::Error::range(format!("cannot write JSON: {e}")))
}
