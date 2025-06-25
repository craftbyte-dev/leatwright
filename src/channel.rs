//! Open channels: the cross sections a leat, launder or culvert takes, and Manning's formula
//! for the flow they carry at a depth.
//!
//! Depths are measured from the channel bed. A side slope is horizontal run per unit rise, so
//! a slope of 1.5 is the 1.5 to 1 bank of a dug earth leat.

use crate::error::{positive, Error, Result};

/// A channel cross section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Section {
    /// Vertical sides: a stone or timber lined leat, a launder or a flume.
    Rectangle { width: f64 },
    /// Sloping banks: a dug earth leat.
    Trapezoid { bottom: f64, side_slope: f64 },
    /// A pipe or culvert running part full.
    Circle { diameter: f64 },
}

impl Section {
    /// A rectangle, refusing a width that is not above zero.
    pub fn rectangle(width: f64) -> Result<Section> {
        Ok(Section::Rectangle {
            width: positive("a channel width", width)?,
        })
    }

    /// A trapezoid; a zero bottom gives a V and a zero slope a rectangle.
    pub fn trapezoid(bottom: f64, side_slope: f64) -> Result<Section> {
        let ok = |v: f64| v.is_finite() && v >= 0.0;
        if !(ok(bottom) && ok(side_slope)) {
            return Err(Error::range(
                "a trapezoid needs a bottom and side slope of zero or more",
            ));
        }
        if bottom == 0.0 && side_slope == 0.0 {
            return Err(Error::range(
                "a trapezoid with no bottom and upright sides holds no water",
            ));
        }
        Ok(Section::Trapezoid { bottom, side_slope })
    }

    /// A circle, refusing a diameter that is not above zero.
    pub fn circle(diameter: f64) -> Result<Section> {
        Ok(Section::Circle {
            diameter: positive("a culvert diameter", diameter)?,
        })
    }

    /// The deepest the water can stand: the crown of a culvert, unlimited for open channels.
    pub fn max_depth(&self) -> f64 {
        match *self {
            Section::Circle { diameter } => diameter,
            _ => f64::INFINITY,
        }
    }

    /// The half angle subtended at a culvert's centre by the water surface.
    fn half_angle(diameter: f64, y: f64) -> f64 {
        (1.0 - 2.0 * y.clamp(0.0, diameter) / diameter).acos()
    }

    /// The wetted area at depth `y`.
    pub fn area(&self, y: f64) -> f64 {
        match *self {
            Section::Rectangle { width } => width * y,
            Section::Trapezoid { bottom, side_slope } => (bottom + side_slope * y) * y,
            Section::Circle { diameter } => {
                let t = Self::half_angle(diameter, y);
                diameter * diameter / 8.0 * (2.0 * t - (2.0 * t).sin())
            }
        }
    }

    /// The length of bed and banks the water touches at depth `y`.
    pub fn wetted_perimeter(&self, y: f64) -> f64 {
        match *self {
            Section::Rectangle { width } => width + 2.0 * y,
            Section::Trapezoid { bottom, side_slope } => {
                bottom + 2.0 * y * (1.0 + side_slope * side_slope).sqrt()
            }
            Section::Circle { diameter } => diameter * Self::half_angle(diameter, y),
        }
    }

    /// The width of the water surface at depth `y`.
    pub fn top_width(&self, y: f64) -> f64 {
        match *self {
            Section::Rectangle { width } => width,
            Section::Trapezoid { bottom, side_slope } => bottom + 2.0 * side_slope * y,
            Section::Circle { diameter } => diameter * Self::half_angle(diameter, y).sin(),
        }
    }

    /// Area over wetted perimeter.
    pub fn hydraulic_radius(&self, y: f64) -> f64 {
        let p = self.wetted_perimeter(y);
        if p > 0.0 {
            self.area(y) / p
        } else {
            0.0
        }
    }

    /// Area over top width: the depth a rectangle of the same surface width would have.
    pub fn hydraulic_depth(&self, y: f64) -> f64 {
        let t = self.top_width(y);
        if t > 0.0 {
            self.area(y) / t
        } else {
            0.0
        }
    }

    /// A short description for tables.
    pub fn describe(&self) -> String {
        match *self {
            Section::Rectangle { width } => format!("rectangle {width:.3} m wide"),
            Section::Trapezoid { bottom, side_slope } => {
                format!("trapezoid {bottom:.3} m bed, banks {side_slope} to 1")
            }
            Section::Circle { diameter } => format!("culvert {diameter:.3} m bore"),
        }
    }
}

/// What a channel is lined with, and Manning's roughness for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lining {
    pub name: &'static str,
    pub manning_n: f64,
    /// The mean velocity above which the lining begins to scour, in m/s.
    pub scour_velocity: f64,
    pub note: &'static str,
}

/// Below this mean velocity silt settles and weed takes hold in any leat.
pub const SILTING_VELOCITY: f64 = 0.3;

/// The linings a mill leat or launder is commonly found in, roughest last.
pub const LININGS: [Lining; 11] = [
    Lining {
        name: "steel",
        manning_n: 0.012,
        scour_velocity: 4.0,
        note: "riveted or welded steel launder",
    },
    Lining {
        name: "timber",
        manning_n: 0.013,
        scour_velocity: 3.0,
        note: "planed boards, a timber launder in good order",
    },
    Lining {
        name: "cast-iron",
        manning_n: 0.013,
        scour_velocity: 4.0,
        note: "cast iron trough or pipe",
    },
    Lining {
        name: "brick",
        manning_n: 0.015,
        scour_velocity: 2.5,
        note: "brick in cement mortar",
    },
    Lining {
        name: "concrete",
        manning_n: 0.015,
        scour_velocity: 3.0,
        note: "trowelled or shuttered concrete",
    },
    Lining {
        name: "dressed-stone",
        manning_n: 0.017,
        scour_velocity: 3.0,
        note: "ashlar or dressed stone walls",
    },
    Lining {
        name: "clay",
        manning_n: 0.020,
        scour_velocity: 1.1,
        note: "puddled clay, kept clear",
    },
    Lining {
        name: "earth",
        manning_n: 0.022,
        scour_velocity: 0.6,
        note: "dug earth, straight and clean",
    },
    Lining {
        name: "rubble",
        manning_n: 0.025,
        scour_velocity: 2.0,
        note: "rubble stone walls and bed",
    },
    Lining {
        name: "gravel",
        manning_n: 0.027,
        scour_velocity: 1.2,
        note: "earth with a gravel and cobble bed",
    },
    Lining {
        name: "weedy",
        manning_n: 0.035,
        scour_velocity: 0.9,
        note: "earth with weed and grass, as most leats are by summer",
    },
];

/// A lining by name, or an explicit roughness written as `n=0.03`.
pub fn lining(name: &str) -> Result<Lining> {
    let key = name.trim().to_ascii_lowercase();
    if let Some(n) = key.strip_prefix("n=") {
        let manning_n: f64 = n.parse().map_err(|_| Error::Parse {
            what: "a Manning roughness",
            text: name.to_string(),
        })?;
        if !(0.008..=0.2).contains(&manning_n) {
            return Err(Error::range(format!(
                "a Manning roughness of {manning_n} is outside 0.008 to 0.2"
            )));
        }
        return Ok(Lining {
            name: "given",
            manning_n,
            scour_velocity: 1.0,
            note: "roughness given directly; scour judged as for a firm earth bed",
        });
    }
    LININGS
        .iter()
        .find(|l| l.name == key)
        .copied()
        .ok_or_else(|| {
            let names: Vec<_> = LININGS.iter().map(|l| l.name).collect();
            Error::range(format!(
                "no lining called {name:?}; the linings are {}, or give n=0.03",
                names.join(", ")
            ))
        })
}

/// The flow in m3/s Manning's formula gives for depth `y` on bed slope `slope` (fall over
/// length) with roughness `n`.
pub fn manning_flow(section: &Section, y: f64, n: f64, slope: f64) -> f64 {
    if y <= 0.0 || slope <= 0.0 {
        return 0.0;
    }
    section.area(y) * section.hydraulic_radius(y).powf(2.0 / 3.0) * slope.sqrt() / n
}

/// The slope the same formula needs to carry `q` at depth `y`.
pub fn manning_slope(section: &Section, y: f64, n: f64, q: f64) -> Result<f64> {
    positive("a depth", y)?;
    let conveyance = section.area(y) * section.hydraulic_radius(y).powf(2.0 / 3.0) / n;
    Ok((q / conveyance).powi(2))
}

/// The depth at which a culvert carries the most: a little below the crown, where the
/// growing area stops paying for the friction of the closing roof.
pub fn depth_of_greatest_flow(section: &Section) -> f64 {
    let d = section.max_depth();
    if !d.is_finite() {
        return d;
    }
    // golden section on area times radius to the two thirds
    let conveyance = |y: f64| section.area(y) * section.hydraulic_radius(y).powf(2.0 / 3.0);
    let (mut a, mut b) = (0.5 * d, d);
    let r = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..100 {
        let c = b - r * (b - a);
        let e = a + r * (b - a);
        if conveyance(c) > conveyance(e) {
            b = e;
        } else {
            a = c;
        }
    }
    0.5 * (a + b)
}

/// The depth at which a channel of slope `slope` and roughness `n` carries `q` steadily.
pub fn normal_depth(section: &Section, q: f64, n: f64, slope: f64) -> Result<f64> {
    positive("a flow", q)?;
    positive("a bed slope", slope)?;
    let f = |y: f64| manning_flow(section, y, n, slope) - q;
    let top = depth_of_greatest_flow(section);
    if top.is_finite() {
        if f(top) < 0.0 {
            return Err(Error::range(format!(
                "{} cannot carry {q:.3} m3/s on that fall: it runs full at {:.3} m3/s",
                section.describe(),
                manning_flow(section, top, n, slope)
            )));
        }
        crate::numeric::root("the normal depth", f, 0.0, top)
    } else {
        crate::numeric::root_above("the normal depth", f, 0.0, 1.0)
    }
}

/// The depth at which `q` flows with the least specific energy, where the Froude number is 1.
pub fn critical_depth(section: &Section, q: f64) -> Result<f64> {
    positive("a flow", q)?;
    let g = crate::units::G;
    let f = |y: f64| {
        let a = section.area(y);
        g * a * a * a - q * q * section.top_width(y)
    };
    let d = section.max_depth();
    if d.is_finite() {
        let top = 0.999 * d;
        if f(top) < 0.0 {
            return Err(Error::range(format!(
                "{} is too small to pass {q:.3} m3/s at critical depth",
                section.describe()
            )));
        }
        crate::numeric::root("the critical depth", f, 1e-9, top)
    } else {
        crate::numeric::root_above("the critical depth", f, 1e-9, 1.0)
    }
}

/// Whether flow is tranquil, critical or shooting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Regime {
    Subcritical,
    Critical,
    Supercritical,
}

impl Regime {
    /// The regime for a Froude number, with a band either side of 1 called critical, since a
    /// surface that near critical stands in waves whatever the figures say.
    pub fn of(froude: f64) -> Regime {
        if froude < 0.95 {
            Regime::Subcritical
        } else if froude <= 1.05 {
            Regime::Critical
        } else {
            Regime::Supercritical
        }
    }

    /// The word for it.
    pub fn word(self) -> &'static str {
        match self {
            Regime::Subcritical => "subcritical",
            Regime::Critical => "critical",
            Regime::Supercritical => "supercritical",
        }
    }
}

/// Everything about a flow at one depth in one section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    pub depth: f64,
    pub area: f64,
    pub velocity: f64,
    pub froude: f64,
    /// Depth plus velocity head, measured from the bed.
    pub specific_energy: f64,
    pub regime: Regime,
}

/// The state of `q` flowing at depth `y`.
pub fn state(section: &Section, q: f64, y: f64) -> Result<State> {
    positive("a depth", y)?;
    let area = section.area(y);
    let velocity = q / area;
    let hd = section.hydraulic_depth(y);
    let froude = if hd > 0.0 {
        velocity / (crate::units::G * hd).sqrt()
    } else {
        f64::INFINITY
    };
    Ok(State {
        depth: y,
        area,
        velocity,
        froude,
        specific_energy: y + velocity * velocity / (2.0 * crate::units::G),
        regime: Regime::of(froude),
    })
}

/// The roughness weed adds to an earthen channel by midsummer.
pub const SUMMER_WEED: f64 = 0.013;

impl Lining {
    /// True for linings weed grows in: earth, clay and gravel.
    pub fn grows_weed(&self) -> bool {
        matches!(self.name, "earth" | "clay" | "gravel")
    }

    /// The lining as it is by midsummer, rougher where weed grows in it.
    pub fn in_summer(&self) -> Lining {
        if self.grows_weed() {
            Lining {
                manning_n: self.manning_n + SUMMER_WEED,
                note: "weed grown by midsummer",
                ..*self
            }
        } else {
            *self
        }
    }
}
