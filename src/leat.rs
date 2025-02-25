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
