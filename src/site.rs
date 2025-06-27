//! The mill file: a TOML description of a whole mill, from the river to the stones.
//!
//! Every quantity is written with its unit, as on a drawing. Unknown keys are refused, so a
//! misspelt key is an error rather than a setting silently ignored. Paths in the file, such as
//! the flow record, are read relative to the file itself.

use crate::error::{Error, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// A whole mill as written in its file.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub name: String,
    /// metric or imperial, for reports.
    #[serde(default)]
    pub units: Option<String>,
    /// What the levels are measured from.
    #[serde(default)]
    pub datum: Option<String>,
    #[serde(default)]
    pub river: Option<River>,
    #[serde(default)]
    pub leat: Option<LeatSpec>,
    pub wheel: WheelSpec,
    #[serde(default)]
    pub gearing: Option<GearingSpec>,
    #[serde(default)]
    pub shaft: Option<ShaftSpec>,
    #[serde(default)]
    pub stones: Vec<StoneSpec>,
    #[serde(default)]
    pub tail: Option<TailSpec>,
    #[serde(default)]
    pub pond: Option<PondSpec>,
    #[serde(default)]
    pub machines: Vec<MachineSpec>,
    #[serde(default)]
    pub screen: Option<ScreenSpec>,
    #[serde(default)]
    pub intake: Option<IntakeSpec>,
    /// The directory the file was read from, for relative paths.
    #[serde(skip)]
    pub base: PathBuf,
}

/// The river and the licence to take from it.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct River {
    /// A daily flow record, relative to the mill file.
    #[serde(default)]
    pub flows: Option<String>,
    #[serde(default)]
    pub hands_off: Option<String>,
    #[serde(default)]
    pub share: Option<f64>,
    #[serde(default)]
    pub max_rate: Option<String>,
    #[serde(default)]
    pub annual: Option<String>,
    /// A hands off flow for each month, January first, where the licence sets them by season.
    #[serde(default)]
    pub hands_off_months: Vec<String>,
    /// River level at the intake at an ordinary flow.
    #[serde(default)]
    pub intake_level: Option<String>,
}

/// The leat from intake to pentrough.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LeatSpec {
    pub intake_bed: String,
    #[serde(rename = "reach")]
    pub reaches: Vec<ReachSpec>,
}

/// One reach of the leat.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReachSpec {
    pub name: String,
    pub length: String,
    pub fall: String,
    #[serde(default)]
    pub width: Option<String>,
    #[serde(default)]
    pub bottom: Option<String>,
    #[serde(default)]
    pub banks: Option<f64>,
    #[serde(default)]
    pub bore: Option<String>,
    #[serde(default = "default_lining")]
    pub lining: String,
    /// Height of the lower bank above the bed.
    #[serde(default)]
    pub bank: Option<String>,
}

fn default_lining() -> String {
    "earth".to_string()
}

/// The wheel and the fall it works under.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WheelSpec {
    #[serde(default = "default_kind")]
    pub kind: String,
    pub diameter: String,
    pub width: String,
    #[serde(default)]
    pub shroud: Option<String>,
    #[serde(default)]
    pub buckets: Option<usize>,
    /// The fall; worked out from the levels when left out.
    #[serde(default)]
    pub head: Option<String>,
    /// Pentrough water level, for working out the fall.
    #[serde(default)]
    pub head_level: Option<String>,
    #[serde(default)]
    pub clearance: Option<String>,
    #[serde(default)]
    pub rpm: Option<String>,
    /// The flow the wheel is set for.
    pub flow: String,
    #[serde(default)]
    pub entry: Option<f64>,
    #[serde(default)]
    pub gap: Option<String>,
    #[serde(default)]
    pub build: Option<String>,
    #[serde(default)]
    pub mass: Option<String>,
}

fn default_kind() -> String {
    "overshot".to_string()
}

/// The gearing from pit wheel to stone nuts.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GearingSpec {
    pub pit: u32,
    pub wallower: u32,
    pub spur: u32,
    /// One stone nut for each pair of stones.
    pub nuts: Vec<u32>,
    pub pitch: String,
    #[serde(default)]
    pub spur_pitch: Option<String>,
    #[serde(default)]
    pub face: Option<String>,
    #[serde(default)]
    pub cogs: Option<String>,
    #[serde(default)]
    pub pinions: Option<String>,
}

/// The wheelshaft.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShaftSpec {
    #[serde(default)]
    pub material: Option<String>,
    pub span: String,
    #[serde(default)]
    pub offset: Option<String>,
    #[serde(default)]
    pub pit_mass: Option<String>,
    #[serde(default)]
    pub diameter: Option<String>,
    /// Diameter of the gudgeons the shaft turns on.
    #[serde(default)]
    pub gudgeon: Option<String>,
    /// Length of the gudgeons in their brasses.
    #[serde(default)]
    pub gudgeon_length: Option<String>,
}

/// A pair of stones.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StoneSpec {
    pub name: String,
    #[serde(default)]
    pub kind: Option<String>,
    pub diameter: String,
    #[serde(default)]
    pub thickness: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
}

/// The tail water below the wheel.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TailSpec {
    /// Tail water level at an ordinary flow.
    pub level: String,
    /// The river's rating below the wheel, given directly.
    #[serde(default)]
    pub rating: Option<RatingSpec>,
    /// Or gaugings to fit one to, relative to the mill file.
    #[serde(default)]
    pub gaugings: Option<String>,
}

/// A rating Q = a (h - zero)^b, in m3/s and metres.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RatingSpec {
    pub a: f64,
    pub b: f64,
    pub zero: String,
}

/// The sluice gate at the head of the leat.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IntakeSpec {
    pub width: String,
    /// Level of the gate's sill.
    pub sill: String,
}

/// The trash rack or fish screen in the leat.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ScreenSpec {
    pub width: String,
    /// Depth of water at the screen.
    pub depth: String,
    pub gap: String,
    #[serde(default)]
    pub thickness: Option<String>,
    #[serde(default)]
    pub bar: Option<String>,
    /// Angle of the bars to the horizontal in degrees.
    #[serde(default)]
    pub angle: Option<f64>,
    /// What it must keep out of the leat.
    #[serde(default)]
    pub protect: Option<String>,
}

/// Another machine driven from the wheel: a preset by name, a sack hoist by its load and
/// speed, or anything else by its power.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MachineSpec {
    pub name: String,
    #[serde(default)]
    pub power: Option<String>,
    #[serde(default)]
    pub load: Option<String>,
    #[serde(default)]
    pub speed: Option<String>,
}

/// The millpond, as a table of levels and areas or as a simple basin.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PondSpec {
    #[serde(default)]
    pub levels: Vec<String>,
    #[serde(default)]
    pub areas: Vec<String>,
    #[serde(default)]
    pub floor: Option<String>,
    #[serde(default)]
    pub depth: Option<String>,
    #[serde(default)]
    pub area: Option<String>,
    #[serde(default)]
    pub banks: Option<f64>,
    pub bywash: String,
    #[serde(default)]
    pub bywash_cd: Option<f64>,
    /// Working hours, as 07:00-12:00,13:00-17:00.
    #[serde(default)]
    pub hours: Option<String>,
}

impl Site {
    /// Read a mill from TOML text, naming `source` in errors; relative paths are taken from
    /// `base`.
    pub fn parse(source: &str, text: &str, base: &Path) -> Result<Site> {
        let mut site: Site = toml::from_str(text).map_err(|e| {
            let msg = e.to_string();
            Error::spec(format!("{source}: {}", msg.trim().replace('\n', " ")))
        })?;
        if site.name.trim().is_empty() {
            return Err(Error::spec(format!("{source}: the mill needs a name")));
        }
        site.base = base.to_path_buf();
        Ok(site)
    }

    /// Read a mill file.
    pub fn read(path: &Path) -> Result<Site> {
        let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
        let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
        Site::parse(&path.display().to_string(), &text, &base)
    }

    /// A path written in the file, taken relative to the file.
    pub fn resolve(&self, path: &str) -> PathBuf {
        let p = Path::new(path);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            self.base.join(p)
        }
    }
}
