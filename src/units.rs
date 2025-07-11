//! Quantities as millwrights write them, read into the units the calculations use.
//!
//! Inside the crate everything is SI: metres, cubic metres per second, watts, kilograms,
//! newtons, pascals and revolutions per minute for a turning shaft. Readers accept a number
//! followed by a unit, with or without a space, and lengths may be written in feet and inches
//! as old drawings give them: `14 ft 6 in`, `14'6"` or `14 ft 6`.

use crate::error::{Error, Result};

/// Standard gravity in m/s2.
pub const G: f64 = 9.806_65;
/// Density of fresh water in kg/m3, taken at the cool temperatures of a mill stream.
pub const RHO: f64 = 999.7;
/// One foot in metres.
pub const FOOT: f64 = 0.3048;
/// One inch in metres.
pub const INCH: f64 = 0.0254;
/// One pound in kilograms.
pub const POUND: f64 = 0.453_592_37;
/// One imperial horsepower in watts.
pub const HORSEPOWER: f64 = 745.699_872;
/// One cubic foot per second in m3/s.
pub const CUSEC: f64 = 0.028_316_846_592;
/// One imperial gallon in cubic metres.
pub const GALLON: f64 = 4.546_09e-3;
/// One imperial bushel in cubic metres.
pub const BUSHEL: f64 = 0.036_368_72;

/// The kinds of quantity the readers know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Area,
    Volume,
    Flow,
    Speed,
    Rotation,
    Power,
    Energy,
    Mass,
    Force,
    Torque,
    Stress,
}

impl Dimension {
    /// Every dimension, in the order `convert` tries them.
    pub const ALL: [Dimension; 12] = [
        Dimension::Length,
        Dimension::Area,
        Dimension::Volume,
        Dimension::Flow,
        Dimension::Speed,
        Dimension::Rotation,
        Dimension::Power,
        Dimension::Energy,
        Dimension::Mass,
        Dimension::Force,
        Dimension::Torque,
        Dimension::Stress,
    ];

    /// What a quantity of this kind is called in messages.
    pub fn noun(self) -> &'static str {
        match self {
            Dimension::Length => "a length",
            Dimension::Area => "an area",
            Dimension::Volume => "a volume",
            Dimension::Flow => "a flow",
            Dimension::Speed => "a speed",
            Dimension::Rotation => "a turning speed",
            Dimension::Power => "a power",
            Dimension::Energy => "an energy",
            Dimension::Mass => "a mass",
            Dimension::Force => "a force",
            Dimension::Torque => "a torque",
            Dimension::Stress => "a stress",
        }
    }

    /// The SI unit the calculations hold this kind in.
    pub fn base(self) -> &'static str {
        match self {
            Dimension::Length => "m",
            Dimension::Area => "m2",
            Dimension::Volume => "m3",
            Dimension::Flow => "m3/s",
            Dimension::Speed => "m/s",
            Dimension::Rotation => "rpm",
            Dimension::Power => "W",
            Dimension::Energy => "kWh",
            Dimension::Mass => "kg",
            Dimension::Force => "N",
            Dimension::Torque => "N m",
            Dimension::Stress => "Pa",
        }
    }
}

/// The names a unit is written under and its size in the base unit.
type Unit = (&'static [&'static str], f64);

fn table(d: Dimension) -> &'static [Unit] {
    match d {
        Dimension::Length => &[
            (&["m", "metre", "metres", "meter", "meters"], 1.0),
            (&["mm"], 1e-3),
            (&["cm"], 1e-2),
            (&["km"], 1e3),
            (&["ft", "foot", "feet", "'"], FOOT),
            (&["in", "inch", "inches", "\""], INCH),
            (&["yd", "yard", "yards"], 0.9144),
            (&["chain", "chains"], 20.1168),
            (&["rod", "rods", "pole", "poles", "perch"], 5.0292),
            (&["mi", "mile", "miles"], 1609.344),
        ],
        Dimension::Area => &[
            (&["m2", "sq m"], 1.0),
            (&["mm2"], 1e-6),
            (&["cm2"], 1e-4),
            (&["ha", "hectare", "hectares"], 1e4),
            (&["km2"], 1e6),
            (&["ft2", "sq ft"], FOOT * FOOT),
            (&["in2", "sq in"], INCH * INCH),
            (&["yd2", "sq yd"], 0.836_127_36),
            (&["acre", "acres"], 4_046.856_422_4),
        ],
        Dimension::Volume => &[
            (&["m3", "cu m"], 1.0),
            (&["l", "litre", "litres", "liter", "liters"], 1e-3),
            (&["ml", "megalitre", "megalitres"], 1e3),
            (&["ft3", "cu ft"], 0.028_316_846_592),
            (&["gal", "gallon", "gallons"], GALLON),
            (&["bu", "bushel", "bushels"], BUSHEL),
        ],
        Dimension::Flow => &[
            (&["m3/s", "cumec", "cumecs"], 1.0),
            (&["l/s"], 1e-3),
            (&["m3/h"], 1.0 / 3600.0),
            (&["m3/d"], 1.0 / 86_400.0),
            (&["ml/d"], 1e6 * 1e-3 / 86_400.0),
            (&["cfs", "cusec", "cusecs", "ft3/s"], CUSEC),
            (&["ft3/min", "cfm"], CUSEC / 60.0),
            (&["gpm", "gal/min"], GALLON / 60.0),
            (&["gph", "gal/h"], GALLON / 3600.0),
        ],
        Dimension::Speed => &[
            (&["m/s"], 1.0),
            (&["m/min"], 1.0 / 60.0),
            (&["km/h"], 1.0 / 3.6),
            (&["ft/s", "fps"], FOOT),
            (&["ft/min", "fpm"], FOOT / 60.0),
            (&["mph"], 0.447_04),
        ],
        Dimension::Rotation => &[
            (&["rpm", "rev/min", "r/min"], 1.0),
            (&["rev/s", "rps"], 60.0),
            (&["rad/s"], 60.0 / std::f64::consts::TAU),
            (&["rev/h", "rph"], 1.0 / 60.0),
        ],
        Dimension::Power => &[
            (&["w", "watt", "watts"], 1.0),
            (&["kw"], 1e3),
            (&["mw"], 1e6),
            (&["hp", "bhp"], HORSEPOWER),
            (&["ft lbf/s"], 1.355_817_948),
        ],
        Dimension::Energy => &[
            (&["kwh"], 1.0),
            (&["wh"], 1e-3),
            (&["mwh"], 1e3),
            (&["gwh"], 1e6),
            (&["j"], 1.0 / 3.6e6),
            (&["kj"], 1.0 / 3.6e3),
            (&["mj"], 1.0 / 3.6),
            (&["hph", "hp h"], HORSEPOWER / 1e3),
        ],
        Dimension::Mass => &[
            (&["kg"], 1.0),
            (&["g"], 1e-3),
            (&["t", "tonne", "tonnes"], 1e3),
            (&["lb", "lbs", "pound", "pounds"], POUND),
            (&["oz"], POUND / 16.0),
            (&["st", "stone", "stones"], 14.0 * POUND),
            (&["qr", "quarter", "quarters"], 28.0 * POUND),
            (&["cwt"], 112.0 * POUND),
            (&["ton", "tons"], 2240.0 * POUND),
        ],
        Dimension::Force => &[
            (&["n"], 1.0),
            (&["kn"], 1e3),
            (&["kgf"], G),
            (&["lbf"], POUND * G),
            (&["tonf"], 2240.0 * POUND * G),
        ],
        Dimension::Torque => &[
            (&["n m", "nm", "n.m"], 1.0),
            (&["kn m", "knm", "kn.m"], 1e3),
            (&["lbf ft", "ft lbf", "lb ft"], POUND * G * FOOT),
            (&["lbf in", "in lbf"], POUND * G * INCH),
        ],
        Dimension::Stress => &[
            (&["pa"], 1.0),
            (&["kpa"], 1e3),
            (&["mpa", "n/mm2"], 1e6),
            (&["psi", "lbf/in2"], POUND * G / (INCH * INCH)),
            (&["ksi"], 1e3 * POUND * G / (INCH * INCH)),
            (&["tonf/in2", "tsi"], 2240.0 * POUND * G / (INCH * INCH)),
        ],
    }
}

/// Every unit a dimension knows, by its first name, with its size in the base unit.
pub fn units_of(d: Dimension) -> Vec<(&'static str, f64)> {
    table(d).iter().map(|(names, f)| (names[0], *f)).collect()
}

/// The size of one named unit of a dimension in the base unit, if the dimension has it.
pub fn factor(d: Dimension, unit: &str) -> Option<f64> {
    let key = normalise(unit);
    table(d)
        .iter()
        .find(|(names, _)| names.iter().any(|n| normalise(n) == key))
        .map(|&(_, f)| f)
}

/// Lower case with runs of spaces cut to one, so `kN m` and `kn  m` are one unit.
fn normalise(unit: &str) -> String {
    unit.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// Split "14 ft" or "14ft" into the number and the unit text.
pub fn split_quantity(text: &str) -> Option<(f64, &str)> {
    let t = text.trim();
    let end = t
        .char_indices()
        .find(|&(i, c)| {
            !(c.is_ascii_digit()
                || c == '.'
                || ((c == '-' || c == '+')
                    && (i == 0 || matches!(t.as_bytes()[i - 1], b'e' | b'E')))
                || ((c == 'e' || c == 'E')
                    && i > 0
                    && t.as_bytes()[i - 1].is_ascii_digit()
                    && t[i + 1..]
                        .starts_with(|n: char| n.is_ascii_digit() || n == '-' || n == '+')))
        })
        .map(|(i, _)| i)
        .unwrap_or(t.len());
    let (num, unit) = t.split_at(end);
    let value: f64 = num.parse().ok()?;
    value.is_finite().then_some((value, unit.trim()))
}

/// Feet and inches together: `14 ft 6 in`, `14'6"`, `14 ft 6` or `14' 6.5"`.
fn feet_and_inches(text: &str) -> Option<f64> {
    let t = text.trim();
    let (feet, rest) = split_quantity(t)?;
    let rest = rest
        .strip_prefix("ft")
        .or_else(|| rest.strip_prefix("feet"))
        .or_else(|| rest.strip_prefix('\''))?
        .trim();
    if rest.is_empty() {
        return None;
    }
    let (inches, unit) = split_quantity(rest)?;
    if !matches!(unit, "" | "in" | "inch" | "inches" | "\"") || !(0.0..12.0).contains(&inches) {
        return None;
    }
    let sign = if feet < 0.0 || t.starts_with('-') {
        -1.0
    } else {
        1.0
    };
    Some(sign * (feet.abs() * FOOT + inches * INCH))
}

/// Read a quantity of the given kind into its base unit. A bare number is refused, since a
/// drawing that leaves out the unit is the commonest mistake there is.
pub fn read(d: Dimension, text: &str) -> Result<f64> {
    if d == Dimension::Length {
        if let Some(v) = feet_and_inches(text) {
            return bounded(d, text, v);
        }
    }
    let (v, unit) = split_quantity(text).ok_or_else(|| Error::Parse {
        what: d.noun(),
        text: text.to_string(),
    })?;
    if unit.is_empty() {
        return Err(Error::Parse {
            what: d.noun(),
            text: format!("{text} (it needs a unit)"),
        });
    }
    let f = factor(d, unit).ok_or_else(|| Error::Unit {
        what: d.noun(),
        unit: unit.to_string(),
    })?;
    bounded(d, text, v * f)
}

/// The largest size, in its base unit, any quantity may have: anything bigger is a slip of
/// the keyboard, and would overflow the sums that follow.
pub const LARGEST: f64 = 1e12;

fn bounded(d: Dimension, text: &str, v: f64) -> Result<f64> {
    if v.abs() > LARGEST {
        return Err(Error::range(format!(
            "{text} is too large to be {}",
            d.noun()
        )));
    }
    Ok(v)
}

/// Read a quantity that must be above zero.
pub fn read_positive(d: Dimension, text: &str) -> Result<f64> {
    let v = read(d, text)?;
    if v > 0.0 {
        Ok(v)
    } else {
        Err(Error::range(format!("{text} must be above zero")))
    }
}

/// A length in metres.
pub fn length(text: &str) -> Result<f64> {
    read(Dimension::Length, text)
}

/// A flow in m3/s.
pub fn flow(text: &str) -> Result<f64> {
    let q = read(Dimension::Flow, text)?;
    if q < 0.0 {
        return Err(Error::range(format!("{text} is a negative flow")));
    }
    Ok(q)
}

/// A power in watts.
pub fn power(text: &str) -> Result<f64> {
    read(Dimension::Power, text)
}

/// A turning speed in revolutions per minute.
pub fn rotation(text: &str) -> Result<f64> {
    read(Dimension::Rotation, text)
}

/// Read a quantity in whichever dimension knows its unit, and express it in another unit
/// of the same dimension. Returns the value and the dimension it was read as.
pub fn convert(quantity: &str, unit: &str) -> Result<(f64, Dimension)> {
    for d in Dimension::ALL {
        if let Ok(v) = read(d, quantity) {
            let f = factor(d, unit).ok_or_else(|| {
                Error::range(format!(
                    "{quantity} is {} and {unit:?} is not a unit of one",
                    d.noun()
                ))
            })?;
            return Ok((v / f, d));
        }
    }
    let unit_text = split_quantity(quantity).map(|(_, u)| u).unwrap_or("");
    Err(Error::Unit {
        what: "any quantity",
        unit: unit_text.to_string(),
    })
}

/// Round for printing without ever showing "-0".
pub fn fixed(value: f64, decimals: usize) -> String {
    let s = format!("{value:.decimals$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

/// The units a report is written in. Calculations are SI either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum System {
    /// Metres, cubic metres per second, kilowatts and kilograms.
    #[default]
    Metric,
    /// Feet, cusecs, horsepower and pounds, as the old millwrights' books give them.
    Imperial,
}

impl System {
    /// Read "metric" or "imperial" (or "si").
    pub fn parse(text: &str) -> Result<System> {
        match text.trim().to_ascii_lowercase().as_str() {
            "metric" | "si" => Ok(System::Metric),
            "imperial" | "british" => Ok(System::Imperial),
            _ => Err(Error::Parse {
                what: "a system of units (metric or imperial)",
                text: text.to_string(),
            }),
        }
    }

    /// The unit a report prints a quantity of this kind in, and the decimals it uses.
    pub fn unit(self, d: Dimension) -> (&'static str, usize) {
        match (self, d) {
            (System::Metric, Dimension::Length) => ("m", 3),
            (System::Metric, Dimension::Area) => ("m2", 2),
            (System::Metric, Dimension::Volume) => ("m3", 3),
            (System::Metric, Dimension::Flow) => ("m3/s", 3),
            (System::Metric, Dimension::Speed) => ("m/s", 2),
            (System::Metric, Dimension::Power) => ("kW", 2),
            (System::Metric, Dimension::Mass) => ("kg", 0),
            (System::Metric, Dimension::Force) => ("kN", 2),
            (System::Metric, Dimension::Torque) => ("kN m", 2),
            (System::Metric, Dimension::Stress) => ("MPa", 2),
            (System::Imperial, Dimension::Length) => ("ft", 2),
            (System::Imperial, Dimension::Area) => ("ft2", 1),
            (System::Imperial, Dimension::Volume) => ("ft3", 1),
            (System::Imperial, Dimension::Flow) => ("cusec", 2),
            (System::Imperial, Dimension::Speed) => ("ft/min", 0),
            (System::Imperial, Dimension::Power) => ("hp", 2),
            (System::Imperial, Dimension::Mass) => ("lb", 0),
            (System::Imperial, Dimension::Force) => ("lbf", 0),
            (System::Imperial, Dimension::Torque) => ("lbf ft", 0),
            (System::Imperial, Dimension::Stress) => ("psi", 0),
            (_, Dimension::Rotation) => ("rpm", 2),
            (_, Dimension::Energy) => ("kWh", 1),
        }
    }

    /// A value held in the base unit, expressed in this system's unit for its kind.
    pub fn value(self, d: Dimension, base: f64) -> f64 {
        let (unit, _) = self.unit(d);
        base / factor(d, unit).expect("every report unit is in its table")
    }

    /// A value held in the base unit, printed with this system's unit.
    pub fn show(self, d: Dimension, base: f64) -> String {
        let (unit, decimals) = self.unit(d);
        format!("{} {unit}", fixed(self.value(d, base), decimals))
    }

    /// A length printed as a millwright would mark it: feet and inches to the nearest
    /// eighth in imperial, millimetres in metric (to a tenth below 100 mm).
    pub fn mark(self, metres: f64) -> String {
        match self {
            System::Metric if metres.abs() < 0.1 => format!("{} mm", fixed(metres * 1e3, 1)),
            System::Metric => format!("{} mm", fixed(metres * 1e3, 0)),
            System::Imperial => {
                let sign = if metres < 0.0 { "-" } else { "" };
                let eighths = (metres.abs() / INCH * 8.0).round() as i64;
                let (feet, rest) = (eighths / 96, eighths % 96);
                let (inches, part) = (rest / 8, rest % 8);
                let fraction = match part {
                    0 => String::new(),
                    p if p % 4 == 0 => " 1/2".to_string(),
                    p if p % 2 == 0 => format!(" {}/4", p / 2),
                    p => format!(" {p}/8"),
                };
                if feet == 0 {
                    format!("{sign}{inches}{fraction} in")
                } else {
                    format!("{sign}{feet} ft {inches}{fraction} in")
                }
            }
        }
    }
}

/// A bed or water surface slope as fall over length: "1 in 1500", "1:1500", "0.067%" or a
/// plain fraction such as "0.00067".
pub fn slope(text: &str) -> Result<f64> {
    let t = text.trim();
    let bad = || Error::Parse {
        what: "a slope (1 in 1500, 1:1500, 0.07% or 0.0007)",
        text: text.to_string(),
    };
    let s = if let Some((a, b)) = t.split_once(" in ").or_else(|| t.split_once(':')) {
        let a: f64 = a.trim().parse().map_err(|_| bad())?;
        let b: f64 = b.trim().parse().map_err(|_| bad())?;
        a / b
    } else if let Some(p) = t.strip_suffix('%') {
        p.trim().parse::<f64>().map_err(|_| bad())? / 100.0
    } else {
        t.parse::<f64>().map_err(|_| bad())?
    };
    if !(s.is_finite() && s > 0.0 && s < 1.0) {
        return Err(Error::range(format!(
            "{text} is not a slope between level and vertical"
        )));
    }
    Ok(s)
}
