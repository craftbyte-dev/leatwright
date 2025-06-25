//! The leat: the channel that carries water from the river to the mill, reach by reach.
//!
//! A leat is described from its intake down. Each reach has a length, a fall in its bed, a
//! section and a lining, and may have a bank height above its bed for the freeboard check.
//! Bed levels follow from the intake sill level and the falls.

use crate::channel::{self, Lining, Section, SILTING_VELOCITY};
use crate::error::{positive, Error, Result};

/// One length of leat with a uniform section and fall.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    pub name: String,
    pub length: f64,
    pub fall: f64,
    pub section: Section,
    pub lining: Lining,
    /// Height of the lower bank above the bed, if known.
    pub bank: Option<f64>,
}

impl Reach {
    /// A reach, checking its length and fall.
    pub fn new(
        name: &str,
        length: f64,
        fall: f64,
        section: Section,
        lining: Lining,
    ) -> Result<Reach> {
        positive("a reach length", length)?;
        positive("a reach's fall", fall)?;
        if fall >= length {
            return Err(Error::range(format!(
                "reach {name} falls more than its length"
            )));
        }
        Ok(Reach {
            name: name.to_string(),
            length,
            fall,
            section,
            lining,
            bank: None,
        })
    }

    /// The bed slope.
    pub fn slope(&self) -> f64 {
        self.fall / self.length
    }
}

/// A whole leat from intake to pentrough.
#[derive(Debug, Clone, PartialEq)]
pub struct Leat {
    /// Bed level at the intake, above the site datum.
    pub intake_bed: f64,
    pub reaches: Vec<Reach>,
}

/// How one reach runs at a flow when the water is at its normal depth.
#[derive(Debug, Clone, PartialEq)]
pub struct ReachFlow {
    pub name: String,
    pub depth: f64,
    pub velocity: f64,
    pub froude: f64,
    /// Bank above the water surface, if the bank height is known.
    pub freeboard: Option<f64>,
    /// Water level at the reach's downstream end.
    pub level_out: f64,
    pub notes: Vec<String>,
}

/// The least freeboard a leat should keep at its working flow.
pub const MIN_FREEBOARD: f64 = 0.15;

impl Leat {
    /// A leat, checking it has reaches.
    pub fn new(intake_bed: f64, reaches: Vec<Reach>) -> Result<Leat> {
        if reaches.is_empty() {
            return Err(Error::spec("a leat needs at least one reach"));
        }
        if !intake_bed.is_finite() {
            return Err(Error::spec("the intake bed level must be a number"));
        }
        Ok(Leat {
            intake_bed,
            reaches,
        })
    }

    /// The total length.
    pub fn length(&self) -> f64 {
        self.reaches.iter().map(|r| r.length).sum()
    }

    /// The total fall of the bed.
    pub fn fall(&self) -> f64 {
        self.reaches.iter().map(|r| r.fall).sum()
    }

    /// Bed levels at the start of each reach and at the leat's end.
    pub fn bed_levels(&self) -> Vec<f64> {
        let mut z = vec![self.intake_bed];
        for r in &self.reaches {
            z.push(z.last().unwrap() - r.fall);
        }
        z
    }

    /// Each reach at normal depth for flow `q`, with the checks that apply to it.
    pub fn uniform(&self, q: f64) -> Result<Vec<ReachFlow>> {
        let beds = self.bed_levels();
        let mut rows = Vec::new();
        for (i, r) in self.reaches.iter().enumerate() {
            let y = channel::normal_depth(&r.section, q, r.lining.manning_n, r.slope())
                .map_err(|e| Error::range(format!("reach {}: {e}", r.name)))?;
            let st = channel::state(&r.section, q, y)?;
            let mut notes = Vec::new();
            if st.velocity > r.lining.scour_velocity {
                notes.push(format!(
                    "{:.2} m/s will scour {} (it stands {:.1} m/s)",
                    st.velocity, r.lining.name, r.lining.scour_velocity
                ));
            }
            if st.velocity < SILTING_VELOCITY {
                notes.push(format!(
                    "{:.2} m/s is slow enough to silt and weed up",
                    st.velocity
                ));
            }
            if st.froude > 0.8 {
                notes.push(format!(
                    "Froude {:.2} is near critical: expect standing waves",
                    st.froude
                ));
            }
            let freeboard = r.bank.map(|b| b - y);
            if let Some(f) = freeboard {
                if f < MIN_FREEBOARD {
                    notes.push(format!("only {f:.2} m of freeboard"));
                }
            }
            rows.push(ReachFlow {
                name: r.name.clone(),
                depth: y,
                velocity: st.velocity,
                froude: st.froude,
                freeboard,
                level_out: beds[i + 1] + y,
                notes,
            });
        }
        Ok(rows)
    }

    /// The water level at the leat's end when every reach runs at normal depth, which is
    /// how far down the head is delivered when nothing holds the water up.
    pub fn delivered_level(&self, q: f64) -> Result<f64> {
        Ok(self
            .uniform(q)?
            .last()
            .expect("a leat has reaches")
            .level_out)
    }
}

/// The loss of head entering the leat from the river, as a share of the velocity head.
pub const ENTRY_LOSS: f64 = 0.5;

/// Shares of the change in velocity head lost where one reach meets the next: less where the
/// water speeds up into a narrower section than where it slows into a wider one.
pub const CONTRACTION_LOSS: f64 = 0.1;
pub const EXPANSION_LOSS: f64 = 0.3;

/// Velocity heads lost entering a culvert from an open channel.
pub const CULVERT_ENTRY_LOSS: f64 = 0.5;

/// The head lost passing from reach `up` into reach `down` at flow `q`, with depths `yu` and
/// `yd` either side of the junction.
pub fn junction_loss(q: f64, up: &Reach, down: &Reach, yu: f64, yd: f64) -> f64 {
    let g2 = 2.0 * crate::units::G;
    let (vu, vd) = (q / up.section.area(yu), q / down.section.area(yd));
    let culvert = down.section.max_depth().is_finite() && !up.section.max_depth().is_finite();
    if culvert {
        CULVERT_ENTRY_LOSS * vd * vd / g2
    } else if vd > vu {
        CONTRACTION_LOSS * (vd * vd - vu * vu) / g2
    } else {
        EXPANSION_LOSS * (vu * vu - vd * vd) / g2
    }
}

/// The depth just upstream of a junction, with `yd` just downstream: energy either side
/// balances once the junction's loss is paid. Where no tranquil depth balances, the water
/// passes critical depth there.
fn junction(q: f64, up: &Reach, down: &Reach, yd: f64) -> Result<f64> {
    let yc = channel::critical_depth(&up.section, q)?;
    let target = energy(down, q, yd);
    let balance = |yu: f64| energy(up, q, yu) - target - junction_loss(q, up, down, yu, yd);
    let top = up.section.max_depth();
    let hi = if top.is_finite() {
        top * 0.999
    } else {
        (yd * 4.0).max(yc * 4.0) + 1.0
    };
    let lo = yc * 1.0001;
    if balance(lo) < 0.0 && balance(hi) > 0.0 {
        crate::numeric::root("the depth above a junction", balance, lo, hi)
    } else if balance(hi) <= 0.0 {
        Err(Error::range(format!(
            "reach {}: the water stands over its crown at the junction",
            up.name
        )))
    } else {
        Ok(yc)
    }
}

/// Steps each reach is divided into for the backwater profile.
pub const STEPS_PER_REACH: usize = 40;

/// The water at one place along the leat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfilePoint {
    /// Distance down the leat from the intake.
    pub chainage: f64,
    pub bed: f64,
    pub depth: f64,
    pub level: f64,
    pub velocity: f64,
}

fn friction_slope(r: &Reach, q: f64, y: f64) -> f64 {
    let k = r.section.area(y) * r.section.hydraulic_radius(y).powf(2.0 / 3.0) / r.lining.manning_n;
    (q / k).powi(2)
}

fn energy(r: &Reach, q: f64, y: f64) -> f64 {
    let v = q / r.section.area(y);
    y + v * v / (2.0 * crate::units::G)
}

impl Leat {
    /// The water surface along the leat for flow `q` with the level at the leat's end held
    /// at `end_level` (by the pentrough sluice or the wheel), worked upstream by the standard
    /// step method. Where the end level is below critical depth the water falls freely there
    /// and the profile starts from critical depth. Points run from the intake down.
    pub fn backwater(&self, q: f64, end_level: f64) -> Result<Vec<ProfilePoint>> {
        positive("a flow", q)?;
        let beds = self.bed_levels();
        let last = self.reaches.last().expect("a leat has reaches");
        let yc = channel::critical_depth(&last.section, q)?;
        let mut y = (end_level - beds[beds.len() - 1]).max(yc);
        if y >= last.section.max_depth() {
            return Err(Error::range(format!(
                "reach {}: the end level stands over the crown",
                last.name
            )));
        }
        let mut chainage = self.length();
        let mut points = vec![ProfilePoint {
            chainage,
            bed: beds[beds.len() - 1],
            depth: y,
            level: beds[beds.len() - 1] + y,
            velocity: q / last.section.area(y),
        }];
        for (i, r) in self.reaches.iter().enumerate().rev() {
            if let Some(down) = self.reaches.get(i + 1) {
                y = junction(q, r, down, y)?;
            }
            let dx = r.length / STEPS_PER_REACH as f64;
            let yc = channel::critical_depth(&r.section, q)?;
            let top = r.section.max_depth();
            for step in 1..=STEPS_PER_REACH {
                let z_d = beds[i + 1] + r.fall * (step - 1) as f64 / STEPS_PER_REACH as f64;
                let z_u = beds[i + 1] + r.fall * step as f64 / STEPS_PER_REACH as f64;
                let (y_d, e_d, sf_d) = (y, energy(r, q, y), friction_slope(r, q, y));
                let balance = |yu: f64| {
                    z_u + energy(r, q, yu)
                        - z_d
                        - e_d
                        - 0.5 * (sf_d + friction_slope(r, q, yu)) * dx
                };
                let hi = if top.is_finite() {
                    top * 0.999
                } else {
                    (y_d * 4.0).max(yc * 4.0) + 1.0
                };
                y = if balance(yc * 1.0001) < 0.0 && balance(hi) > 0.0 {
                    crate::numeric::root("the backwater depth", balance, yc * 1.0001, hi)?
                } else if balance(hi) <= 0.0 {
                    return Err(Error::range(format!(
                        "reach {}: the water stands over the {} at {q:.3} m3/s",
                        r.name,
                        if top.is_finite() {
                            "crown"
                        } else {
                            "search depth"
                        }
                    )));
                } else {
                    // the reach is steep enough to run at or below critical: the surface
                    // cannot be held up from downstream here
                    yc
                };
                chainage -= dx;
                points.push(ProfilePoint {
                    chainage,
                    bed: z_u,
                    depth: y,
                    level: z_u + y,
                    velocity: q / r.section.area(y),
                });
            }
        }
        points.reverse();
        Ok(points)
    }

    /// The river level the intake needs to pass `q` with the leat's end held at `end_level`:
    /// the level at the head of the leat plus the velocity head and the entry loss.
    pub fn intake_level_for(&self, q: f64, end_level: f64) -> Result<f64> {
        let p = self.backwater(q, end_level)?;
        let first = p[0];
        Ok(first.level + (1.0 + ENTRY_LOSS) * first.velocity.powi(2) / (2.0 * crate::units::G))
    }

    /// The flow the leat carries with the river at `river_level` at the intake and the leat's
    /// end held at `end_level`.
    pub fn capacity(&self, river_level: f64, end_level: f64) -> Result<f64> {
        if river_level <= self.intake_bed {
            return Err(Error::range(
                "the river is below the intake sill: nothing enters the leat",
            ));
        }
        if end_level >= river_level {
            return Ok(0.0);
        }
        let need = |q: f64| {
            self.intake_level_for(q, end_level)
                .map(|l| l - river_level)
                .unwrap_or(f64::INFINITY)
        };
        let mut hi = 0.01;
        while need(hi) < 0.0 {
            hi *= 2.0;
            if hi > 1e4 {
                return Err(Error::range("the leat's capacity has no sensible bound"));
            }
        }
        if !need(hi).is_finite() {
            // the profile failed at the bracket: back off until it holds
            while hi > 1e-6 && !need(hi).is_finite() {
                hi /= 2.0;
            }
            if need(hi) < 0.0 {
                return Err(Error::range(
                    "the leat chokes before the river level is reached",
                ));
            }
        }
        crate::numeric::root("the leat's capacity", need, 1e-6, hi)
    }
}

impl Leat {
    /// The leat as it is by midsummer, its earthen reaches grown rough with weed.
    pub fn in_summer(&self) -> Leat {
        let reaches = self
            .reaches
            .iter()
            .map(|r| Reach {
                lining: r.lining.in_summer(),
                ..r.clone()
            })
            .collect();
        Leat {
            intake_bed: self.intake_bed,
            reaches,
        }
    }
}
