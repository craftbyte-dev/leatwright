//! A mill built from its file: every part turned from text into the models that work it.
//!
//! Errors name the key they came from, as `wheel.diameter: cannot read a length from "13"`,
//! so a mistake in a long file is easy to find.

use crate::error::{Error, Result};
use crate::gear::{self, Material, Train};
use crate::grain::{self, Product};
use crate::hydrology::Series;
use crate::leat::{Leat, Reach};
use crate::licence::Licence;
use crate::machine::{Machine, WheelBuild};
use crate::shaft::{self, ShaftMaterial};
use crate::site::Site;
use crate::stones::{self, Pair};
use crate::units::{self, Dimension, System};
use crate::wheel::Kind;

/// A pair of stones with its name and what it makes.
#[derive(Debug, Clone, PartialEq)]
pub struct Stones {
    pub name: String,
    pub pair: Pair,
    pub product: Product,
}

/// The gearing, one train to each stone nut.
#[derive(Debug, Clone, PartialEq)]
pub struct Gearing {
    pub trains: Vec<Train>,
    pub face: f64,
    pub cogs: Material,
    pub pinions: Material,
}

/// The wheelshaft as built.
#[derive(Debug, Clone, PartialEq)]
pub struct ShaftParts {
    pub material: ShaftMaterial,
    pub span: f64,
    pub offset: f64,
    pub pit_mass: f64,
    /// The diameter it was built to, if known.
    pub diameter: Option<f64>,
    /// Diameter and length of the gudgeons.
    pub gudgeon: (f64, f64),
}

/// A whole mill, ready to work.
#[derive(Debug, Clone, PartialEq)]
pub struct Mill {
    pub name: String,
    pub system: System,
    pub datum: Option<String>,
    pub series: Option<Series>,
    pub licence: Option<Licence>,
    pub intake_level: Option<f64>,
    pub leat: Option<Leat>,
    pub wheel: Machine,
    /// The flow the wheel is set for.
    pub flow: f64,
    /// The speed it is set to run at, if given.
    pub rpm: Option<f64>,
    pub head_level: Option<f64>,
    pub tail_level: Option<f64>,
    /// The wheel's own mass, given or estimated.
    pub wheel_mass: f64,
    pub gearing: Option<Gearing>,
    pub shaft: Option<ShaftParts>,
    pub stones: Vec<Stones>,
    pub pond: Option<crate::pond::Pond>,
    /// The river's rating below the wheel.
    pub rating: Option<crate::tail::Rating>,
    /// Other machines driven from the wheel.
    pub machines: Vec<crate::auxiliary::Auxiliary>,
    /// The head gate's width and sill level.
    pub intake: Option<(f64, f64)>,
    /// The screen in the leat and what it is meant to keep out.
    pub screen: Option<(crate::screen::Screen, crate::screen::Protection)>,
    /// Working hours for a day at the mill.
    pub hours: Option<Vec<crate::day::Spell>>,
}

fn at<T>(key: &str, r: Result<T>) -> Result<T> {
    r.map_err(|e| Error::spec(format!("{key}: {e}")))
}

fn length(key: &str, text: &str) -> Result<f64> {
    at(key, units::length(text))
}

fn positive(key: &str, text: &str) -> Result<f64> {
    at(key, units::read_positive(Dimension::Length, text))
}

impl Mill {
    /// Build every part of a mill from its file.
    pub fn from_site(site: &Site) -> Result<Mill> {
        let system = match &site.units {
            Some(u) => at("units", System::parse(u))?,
            None => System::Metric,
        };
        let series = match site.river.as_ref().and_then(|r| r.flows.as_ref()) {
            Some(f) => Some(at("river.flows", Series::read(&site.resolve(f)))?),
            None => None,
        };
        let licence = match &site.river {
            Some(r) => match (&r.hands_off, &r.max_rate) {
                (Some(h), Some(m)) => {
                    let annual = match &r.annual {
                        Some(v) => Some(at(
                            "river.annual",
                            units::read_positive(Dimension::Volume, v),
                        )?),
                        None => None,
                    };
                    Some(at(
                        "river",
                        Licence::new(
                            at("river.hands_off", units::flow(h))?,
                            r.share.unwrap_or(0.5),
                            at("river.max_rate", units::flow(m))?,
                            annual,
                        ),
                    )?)
                }
                (None, None) => None,
                _ => {
                    return Err(Error::spec(
                        "river: a licence needs both hands_off and max_rate",
                    ))
                }
            },
            None => None,
        };
        let licence = match (licence, site.river.as_ref()) {
            (Some(l), Some(r)) if !r.hands_off_months.is_empty() => {
                if r.hands_off_months.len() != 12 {
                    return Err(Error::spec(
                        "river.hands_off_months: give twelve flows, January first",
                    ));
                }
                let mut m = [0.0; 12];
                for (i, q) in r.hands_off_months.iter().enumerate() {
                    m[i] = at("river.hands_off_months", units::flow(q))?;
                }
                Some(at("river.hands_off_months", l.seasonal(m))?)
            }
            (l, _) => l,
        };
        let intake_level = site
            .river
            .as_ref()
            .and_then(|r| r.intake_level.as_deref())
            .map(|l| length("river.intake_level", l))
            .transpose()?;
        let leat = match &site.leat {
            Some(l) => {
                let mut reaches = Vec::new();
                for (i, r) in l.reaches.iter().enumerate() {
                    let key = format!("leat.reach {} ({})", i + 1, r.name);
                    let section = at(
                        &key,
                        crate::cli::SectionArgs {
                            width: r.width.clone(),
                            bottom: r.bottom.clone(),
                            banks: r.banks,
                            bore: r.bore.clone(),
                        }
                        .section(),
                    )?;
                    let lining = at(&key, crate::channel::lining(&r.lining))?;
                    let mut reach = at(
                        &key,
                        Reach::new(
                            &r.name,
                            positive(&key, &r.length)?,
                            positive(&key, &r.fall)?,
                            section,
                            lining,
                        ),
                    )?;
                    reach.bank = r.bank.as_deref().map(|b| positive(&key, b)).transpose()?;
                    reaches.push(reach);
                }
                Some(at(
                    "leat",
                    Leat::new(length("leat.intake_bed", &l.intake_bed)?, reaches),
                )?)
            }
            None => None,
        };
        let w = &site.wheel;
        let head_level = w
            .head_level
            .as_deref()
            .map(|l| length("wheel.head_level", l))
            .transpose()?;
        let tail_level = site
            .tail
            .as_ref()
            .map(|t| length("tail.level", &t.level))
            .transpose()?;
        let head = match (&w.head, head_level, tail_level) {
            (Some(h), _, _) => positive("wheel.head", h)?,
            (None, Some(top), Some(bottom)) if top > bottom => top - bottom,
            (None, Some(_), Some(_)) => {
                return Err(Error::spec(
                    "wheel.head_level: the head water is below the tail",
                ))
            }
            _ => {
                return Err(Error::spec(
                    "wheel: give head, or head_level with a tail level",
                ))
            }
        };
        let kind = at("wheel.kind", Kind::parse(&w.kind))?;
        let mut build = WheelBuild::new(
            kind,
            positive("wheel.diameter", &w.diameter)? / 2.0,
            positive("wheel.width", &w.width)?,
            head,
        );
        if let Some(s) = &w.shroud {
            build.depth = positive("wheel.shroud", s)?;
        }
        if let Some(n) = w.buckets {
            build.count = n;
        }
        if let Some(c) = &w.clearance {
            build.clearance = length("wheel.clearance", c)?;
        }
        build.entry = w.entry;
        build.gap = w
            .gap
            .as_deref()
            .map(|g| length("wheel.gap", g))
            .transpose()?;
        let wheel = at("wheel", build.build())?;
        let flow = at("wheel.flow", units::flow(&w.flow))?;
        let rpm = w
            .rpm
            .as_deref()
            .map(|n| at("wheel.rpm", units::read_positive(Dimension::Rotation, n)))
            .transpose()?;
        let wheel_mass = match (&w.mass, &wheel) {
            (Some(m), _) => at("wheel.mass", units::read(Dimension::Mass, m))?,
            (None, Machine::Overshot(o)) => {
                let build = at(
                    "wheel.build",
                    shaft::Build::parse(w.build.as_deref().unwrap_or("timber")),
                )?;
                shaft::wheel_mass(&o.buckets, build)
            }
            (None, _) => 0.0,
        };
        let gearing = match &site.gearing {
            Some(g) => {
                let pitch = positive("gearing.pitch", &g.pitch)?;
                let spur_pitch = g
                    .spur_pitch
                    .as_deref()
                    .map(|p| positive("gearing.spur_pitch", p))
                    .transpose()?
                    .unwrap_or(pitch);
                if g.nuts.is_empty() {
                    return Err(Error::spec(
                        "gearing.nuts: give a stone nut for each pair of stones",
                    ));
                }
                let trains = g
                    .nuts
                    .iter()
                    .map(|&nut| {
                        at(
                            "gearing",
                            Train::corn_mill(g.pit, g.wallower, g.spur, nut, pitch, spur_pitch),
                        )
                    })
                    .collect::<Result<Vec<_>>>()?;
                Some(Gearing {
                    trains,
                    face: g
                        .face
                        .as_deref()
                        .map(|f| positive("gearing.face", f))
                        .transpose()?
                        .unwrap_or(0.15),
                    cogs: at(
                        "gearing.cogs",
                        gear::material(g.cogs.as_deref().unwrap_or("hornbeam")),
                    )?,
                    pinions: at(
                        "gearing.pinions",
                        gear::material(g.pinions.as_deref().unwrap_or("cast-iron")),
                    )?,
                })
            }
            None => None,
        };
        let shaft = match &site.shaft {
            Some(s) => {
                let span = positive("shaft.span", &s.span)?;
                Some(ShaftParts {
                    material: at(
                        "shaft.material",
                        shaft::shaft_material(s.material.as_deref().unwrap_or("oak")),
                    )?,
                    span,
                    offset: s
                        .offset
                        .as_deref()
                        .map(|o| length("shaft.offset", o))
                        .transpose()?
                        .unwrap_or(span / 2.0),
                    pit_mass: s
                        .pit_mass
                        .as_deref()
                        .map(|m| at("shaft.pit_mass", units::read(Dimension::Mass, m)))
                        .transpose()?
                        .unwrap_or(0.0),
                    diameter: s
                        .diameter
                        .as_deref()
                        .map(|d| positive("shaft.diameter", d))
                        .transpose()?,
                    gudgeon: (
                        s.gudgeon
                            .as_deref()
                            .map(|g| positive("shaft.gudgeon", g))
                            .transpose()?
                            .unwrap_or(0.12),
                        s.gudgeon_length
                            .as_deref()
                            .map(|g| positive("shaft.gudgeon_length", g))
                            .transpose()?
                            .unwrap_or(0.15),
                    ),
                })
            }
            None => None,
        };
        let mut stones_out = Vec::new();
        for (i, s) in site.stones.iter().enumerate() {
            let key = format!("stones {} ({})", i + 1, s.name);
            let kind = at(
                &key,
                stones::kind(s.kind.as_deref().unwrap_or("french-burr")),
            )?;
            let pair = at(
                &key,
                Pair::new(
                    kind,
                    positive(&key, &s.diameter)?,
                    s.thickness
                        .as_deref()
                        .map(|t| positive(&key, t))
                        .transpose()?
                        .unwrap_or(0.3),
                ),
            )?;
            let product = at(
                &key,
                grain::product(s.product.as_deref().unwrap_or("wholemeal")),
            )?;
            stones_out.push(Stones {
                name: s.name.clone(),
                pair,
                product,
            });
        }
        if let Some(g) = &gearing {
            if g.trains.len() != stones_out.len() && !stones_out.is_empty() {
                return Err(Error::spec(format!(
                    "gearing.nuts: {} stone nuts for {} pairs of stones",
                    g.trains.len(),
                    stones_out.len()
                )));
            }
        }
        let (pond, hours) = match &site.pond {
            Some(p) => {
                let bywash = at(
                    "pond.bywash",
                    crate::weir::Weir::broad_crested(
                        positive("pond.bywash", &p.bywash)?,
                        p.bywash_cd.unwrap_or(0.9),
                    ),
                )?;
                let pond = if !p.levels.is_empty() {
                    let levels = p
                        .levels
                        .iter()
                        .map(|l| length("pond.levels", l))
                        .collect::<Result<Vec<_>>>()?;
                    let areas = p
                        .areas
                        .iter()
                        .map(|a| at("pond.areas", units::read(Dimension::Area, a)))
                        .collect::<Result<Vec<_>>>()?;
                    at("pond", crate::pond::Pond::new(levels, areas, bywash))?
                } else {
                    let need = |v: &Option<String>, k: &str| {
                        v.clone().ok_or_else(|| Error::spec(format!("pond: give levels and areas, or floor, depth and area ({k} is missing)")))
                    };
                    at(
                        "pond",
                        crate::pond::Pond::prismatic(
                            length("pond.floor", &need(&p.floor, "floor")?)?,
                            positive("pond.depth", &need(&p.depth, "depth")?)?,
                            at(
                                "pond.area",
                                units::read_positive(Dimension::Area, &need(&p.area, "area")?),
                            )?,
                            p.banks.unwrap_or(1.0),
                            bywash,
                        ),
                    )?
                };
                let hours = p
                    .hours
                    .as_deref()
                    .map(|h| at("pond.hours", crate::day::parse_hours(h)))
                    .transpose()?;
                (Some(pond), hours)
            }
            None => (None, None),
        };
        let rating = match &site.tail {
            Some(t) => match (&t.rating, &t.gaugings) {
                (Some(r), None) => Some(at(
                    "tail.rating",
                    crate::tail::Rating::new(r.a, r.b, length("tail.rating.zero", &r.zero)?),
                )?),
                (None, Some(g)) => {
                    let path = site.resolve(g);
                    let text = at(
                        "tail.gaugings",
                        std::fs::read_to_string(&path).map_err(|e| Error::io(&path, e)),
                    )?;
                    let gaugings = at(
                        "tail.gaugings",
                        crate::fit::read_gaugings(&path.display().to_string(), &text),
                    )?;
                    Some(at("tail.gaugings", crate::fit::fit(&gaugings))?.rating)
                }
                (None, None) => None,
                (Some(_), Some(_)) => {
                    return Err(Error::spec("tail: give a rating or gaugings, not both"))
                }
            },
            None => None,
        };
        let mut machines = Vec::new();
        for (i, m) in site.machines.iter().enumerate() {
            let key = format!("machines {} ({})", i + 1, m.name);
            let made = match (&m.power, &m.load, &m.speed) {
                (Some(p), None, None) => crate::auxiliary::Auxiliary {
                    name: m.name.clone(),
                    power: at(&key, units::read_positive(Dimension::Power, p))?,
                },
                (None, Some(l), Some(v)) => crate::auxiliary::Auxiliary {
                    name: m.name.clone(),
                    power: at(
                        &key,
                        crate::auxiliary::hoist_power(
                            at(&key, units::read_positive(Dimension::Mass, l))?,
                            at(&key, units::read_positive(Dimension::Speed, v))?,
                        ),
                    )?,
                },
                (None, None, None) => at(&key, crate::auxiliary::Auxiliary::preset(&m.name))?,
                _ => {
                    return Err(Error::spec(format!(
                        "{key}: give its power, or a hoist's load and speed"
                    )))
                }
            };
            machines.push(made);
        }
        let screen = match &site.screen {
            Some(s) => {
                let bar = at(
                    "screen.bar",
                    crate::screen::Bar::parse(s.bar.as_deref().unwrap_or("flat")),
                )?;
                let made = at(
                    "screen",
                    crate::screen::Screen::new(
                        positive("screen.width", &s.width)?,
                        positive("screen.depth", &s.depth)?,
                        bar,
                        s.thickness
                            .as_deref()
                            .map(|t| positive("screen.thickness", t))
                            .transpose()?
                            .unwrap_or(0.01),
                        positive("screen.gap", &s.gap)?,
                        s.angle.unwrap_or(60.0),
                    ),
                )?;
                let class = at(
                    "screen.protect",
                    crate::screen::protection(s.protect.as_deref().unwrap_or("eels-and-smolts")),
                )?;
                Some((made, class))
            }
            None => None,
        };
        Ok(Mill {
            name: site.name.clone(),
            system,
            datum: site.datum.clone(),
            series,
            licence,
            intake_level,
            leat,
            wheel,
            flow,
            rpm,
            head_level,
            tail_level,
            wheel_mass,
            gearing,
            shaft,
            stones: stones_out,
            pond,
            rating,
            machines,
            screen,
            intake: match &site.intake {
                Some(i) => Some((
                    positive("intake.width", &i.width)?,
                    length("intake.sill", &i.sill)?,
                )),
                None => None,
            },
            hours,
        })
    }

    /// Read and build a mill from its file.
    pub fn read(path: &std::path::Path) -> Result<Mill> {
        Mill::from_site(&Site::read(path)?)
    }
}

/// What the stones get from the wheel.
#[derive(Debug, Clone, PartialEq)]
pub struct PairWork {
    pub name: String,
    pub rpm: f64,
    pub power: f64,
    /// Grain ground, in kg/h.
    pub rate: f64,
}

impl Mill {
    /// The wheel's working point at its set flow: at its set speed, or the best one.
    pub fn working_point(&self) -> Result<crate::overshot::Performance> {
        match self.rpm {
            Some(n) => self.wheel.perform(self.flow, n),
            None => self.wheel.best_speed(self.flow),
        }
    }

    /// The pairs of stones driven at once, sharing the shaft power after the gearing loses
    /// `gear_loss` of it, each through its own stone nut.
    pub fn stone_work(&self, shaft_power: f64, wheel_rpm: f64, gear_loss: f64) -> Vec<PairWork> {
        let n = self.stones.len().max(1) as f64;
        let each = shaft_power * (1.0 - gear_loss) / n;
        self.stones
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let rpm = match &self.gearing {
                    Some(g) => wheel_rpm * g.trains[i.min(g.trains.len() - 1)].step_up(),
                    None => s.pair.usual_speed(),
                };
                let rate = s.pair.rate_at(rpm, each, s.product.energy).unwrap_or(0.0);
                PairWork {
                    name: s.name.clone(),
                    rpm,
                    power: each,
                    rate,
                }
            })
            .collect()
    }
}

/// The share of power lost in each mesh of wooden and iron gearing.
pub const MESH_LOSS: f64 = 0.04;

impl Mill {
    /// The level of the bottom of the wheel: the ordinary tail plus the wheel's clearance.
    pub fn wheel_bottom(&self) -> Option<f64> {
        let clearance = match &self.wheel {
            Machine::Overshot(o) => o.clearance,
            Machine::Breast(b) => b.clearance,
            Machine::Impulse(_) => 0.0,
        };
        self.tail_level.map(|t| t + clearance)
    }

    /// The width that drags in the tail water.
    pub fn wheel_width(&self) -> f64 {
        match &self.wheel {
            Machine::Overshot(o) => o.buckets.width,
            Machine::Breast(b) => b.width,
            Machine::Impulse(i) => i.width,
        }
    }
}

/// The wheel's power at its set flow against the level of the tail water, worked once so it
/// can be read off for every day of a record.
#[derive(Debug, Clone, PartialEq)]
pub struct TailTable {
    pub levels: Vec<f64>,
    pub powers: Vec<f64>,
    /// The power with the tail at its lowest, nothing standing in the pit.
    pub clear: f64,
}

impl TailTable {
    /// The power with the tail at `level`.
    pub fn power(&self, level: f64) -> f64 {
        crate::numeric::interpolate(&self.levels, &self.powers, level)
    }

    /// That power as a share of the power with a clear pit.
    pub fn share(&self, level: f64) -> f64 {
        if self.clear > 0.0 {
            (self.power(level) / self.clear).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

impl Mill {
    /// The share of the shaft's power lost in the gearing to the stones: each mesh of wood
    /// and iron loses a little.
    pub fn gear_loss(&self) -> f64 {
        let meshes = self
            .gearing
            .as_ref()
            .map_or(0, |g| g.trains[0].meshes.len());
        1.0 - (1.0 - MESH_LOSS).powi(meshes as i32)
    }

    /// The wheel's power at its set flow and `rpm` with the tail standing at `level`.
    pub fn power_in_tail(&self, rpm: f64, level: f64) -> Result<f64> {
        let (Some(bottom), Some(tail)) = (self.wheel_bottom(), self.tail_level) else {
            return Err(Error::spec(format!(
                "{}: the tail needs its ordinary level",
                self.name
            )));
        };
        let head_level = tail + self.wheel.head();
        crate::tail::working_in_tail(
            &self.wheel,
            self.flow,
            rpm,
            head_level,
            bottom,
            self.wheel_width(),
            level,
        )
        .map(|p| p.shaft_power)
    }

    /// The power table against tail level for river flows up to `top`, or `None` when the
    /// mill has no rating or no ordinary tail level.
    pub fn tail_table(&self, rpm: f64, top: f64) -> Result<Option<TailTable>> {
        let (Some(r), Some(_), Some(_)) = (self.rating, self.wheel_bottom(), self.tail_level)
        else {
            return Ok(None);
        };
        let levels = crate::numeric::linspace(r.level(0.0), r.level(top.max(1e-6)), 40);
        let powers = levels
            .iter()
            .map(|&z| self.power_in_tail(rpm, z))
            .collect::<Result<Vec<_>>>()?;
        Ok(Some(TailTable {
            clear: powers[0],
            levels,
            powers,
        }))
    }
}

/// How the head gate passes the wheel's flow at one river level.
#[derive(Debug, Clone, PartialEq)]
pub struct GateSetting {
    pub river: f64,
    /// The opening, or why the gate cannot pass the flow.
    pub opening: std::result::Result<f64, String>,
}

impl Mill {
    /// The head gate's opening to send the wheel's flow down the leat with the river at
    /// `river`, the leat's own level at its head standing below the gate as its tail.
    pub fn gate_setting(&self, river: f64) -> Result<GateSetting> {
        let (width, sill) = self
            .intake
            .ok_or_else(|| Error::spec(format!("{} has no intake gate", self.name)))?;
        let leat = self
            .leat
            .as_ref()
            .ok_or_else(|| Error::spec(format!("{} has no leat", self.name)))?;
        let head = leat.backwater(self.flow, self.head_level.unwrap_or(f64::NEG_INFINITY))?;
        let tail = (head[0].level - sill).max(0.0);
        let upstream = river - sill;
        let opening = if upstream <= tail {
            Err("the river stands no higher than the leat: nothing flows in".to_string())
        } else {
            crate::sluice::Gate::opening_for(width, self.flow, upstream, tail)
                .map_err(|e| e.to_string())
        };
        Ok(GateSetting { river, opening })
    }
}
