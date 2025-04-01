//! Mill gearing: the pit wheel on the wheelshaft, the wallower and great spur wheel on the
//! upright shaft, and a stone nut for each pair of stones.
//!
//! Gears are reckoned by their circular pitch, the distance from tooth to tooth along the
//! pitch circle, as millwrights mark them out. Two gears mesh only at the same pitch. A pair
//! "hunts" when its tooth counts share no factor, so every cog meets every tooth of the other
//! in turn and wear spreads evenly; old millwrights always added or took off a cog to make it so.

use crate::error::{positive, Error, Result};
use crate::numeric::gcd;
use std::f64::consts::PI;

/// A toothed wheel.
#[derive(Debug, Clone, PartialEq)]
pub struct Gear {
    pub name: String,
    pub teeth: u32,
    /// Circular pitch.
    pub pitch: f64,
}

impl Gear {
    /// A gear, checking its teeth and pitch.
    pub fn new(name: &str, teeth: u32, pitch: f64) -> Result<Gear> {
        positive("a gear's pitch", pitch)?;
        if !(6..=400).contains(&teeth) {
            return Err(Error::range(format!(
                "{name} cannot have {teeth} teeth: use 6 to 400"
            )));
        }
        Ok(Gear {
            name: name.to_string(),
            teeth,
            pitch,
        })
    }

    /// The pitch circle's diameter.
    pub fn pitch_diameter(&self) -> f64 {
        self.teeth as f64 * self.pitch / PI
    }
}

/// One gear driving another.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub driver: Gear,
    pub driven: Gear,
}

impl Mesh {
    /// A mesh; the two must share a pitch.
    pub fn new(driver: Gear, driven: Gear) -> Result<Mesh> {
        if (driver.pitch - driven.pitch).abs() > 1e-6 * driver.pitch {
            return Err(Error::spec(format!(
                "{} and {} have different pitches and cannot mesh",
                driver.name, driven.name
            )));
        }
        Ok(Mesh { driver, driven })
    }

    /// How many times faster the driven gear turns than the driver.
    pub fn step_up(&self) -> f64 {
        self.driver.teeth as f64 / self.driven.teeth as f64
    }

    /// True when the tooth counts share no factor.
    pub fn hunts(&self) -> bool {
        gcd(self.driver.teeth as u64, self.driven.teeth as u64) == 1
    }

    /// Turns of the driver before the same pair of teeth meet again.
    pub fn turns_to_repeat(&self) -> u64 {
        let (a, b) = (self.driver.teeth as u64, self.driven.teeth as u64);
        b / gcd(a, b)
    }

    /// Distance between the shafts' centres.
    pub fn centres(&self) -> f64 {
        (self.driver.pitch_diameter() + self.driven.pitch_diameter()) / 2.0
    }

    /// Speed of the teeth along the pitch circle with the driver at `rpm`, in m/s.
    pub fn pitch_line_speed(&self, rpm: f64) -> f64 {
        PI * self.driver.pitch_diameter() * rpm / 60.0
    }
}

/// Gears in series from the wheelshaft to a stone spindle.
#[derive(Debug, Clone, PartialEq)]
pub struct Train {
    pub meshes: Vec<Mesh>,
}

/// One shaft in a train.
#[derive(Debug, Clone, PartialEq)]
pub struct Shaft {
    pub gear: String,
    pub rpm: f64,
}

impl Train {
    /// A train; it needs a mesh.
    pub fn new(meshes: Vec<Mesh>) -> Result<Train> {
        if meshes.is_empty() {
            return Err(Error::spec("a train needs at least one pair of gears"));
        }
        Ok(Train { meshes })
    }

    /// The usual corn mill train: pit wheel to wallower, great spur wheel to stone nut.
    pub fn corn_mill(
        pit: u32,
        wallower: u32,
        spur: u32,
        nut: u32,
        pitch: f64,
        spur_pitch: f64,
    ) -> Result<Train> {
        Train::new(vec![
            Mesh::new(
                Gear::new("pit wheel", pit, pitch)?,
                Gear::new("wallower", wallower, pitch)?,
            )?,
            Mesh::new(
                Gear::new("great spur wheel", spur, spur_pitch)?,
                Gear::new("stone nut", nut, spur_pitch)?,
            )?,
        ])
    }

    /// How many times faster the last shaft turns than the first.
    pub fn step_up(&self) -> f64 {
        self.meshes.iter().map(Mesh::step_up).product()
    }

    /// The speed of each driven gear's shaft with the first driver at `rpm`.
    pub fn speeds(&self, rpm: f64) -> Vec<Shaft> {
        let mut n = rpm;
        let mut out = vec![Shaft {
            gear: self.meshes[0].driver.name.clone(),
            rpm,
        }];
        for m in &self.meshes {
            n *= m.step_up();
            out.push(Shaft {
                gear: m.driven.name.clone(),
                rpm: n,
            });
        }
        out
    }

    /// The meshes that do not hunt.
    pub fn not_hunting(&self) -> Vec<&Mesh> {
        self.meshes.iter().filter(|m| !m.hunts()).collect()
    }
}

/// What teeth or cogs are made of, and the bending stress they may work at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub name: &'static str,
    /// Working bending stress in pascals, already allowing for knots, shakes and shocks.
    pub stress: f64,
    /// Density in kg/m3, for weights.
    pub density: f64,
    pub note: &'static str,
}

/// The materials of mill gearing, the cog woods first.
pub const MATERIALS: [Material; 7] = [
    Material {
        name: "hornbeam",
        stress: 7.0e6,
        density: 800.0,
        note: "the favourite cog wood: tough and slow to wear",
    },
    Material {
        name: "apple",
        stress: 6.5e6,
        density: 750.0,
        note: "close grained, used for cogs where hornbeam was scarce",
    },
    Material {
        name: "beech",
        stress: 6.0e6,
        density: 720.0,
        note: "cheap cogs that wear quickly when wet",
    },
    Material {
        name: "oak",
        stress: 5.0e6,
        density: 720.0,
        note: "for wheels and arms rather than cogs",
    },
    Material {
        name: "cast-iron",
        stress: 21.0e6,
        density: 7200.0,
        note: "cast teeth, brittle under shock",
    },
    Material {
        name: "wrought-iron",
        stress: 55.0e6,
        density: 7700.0,
        note: "forged work, rarely teeth",
    },
    Material {
        name: "steel",
        stress: 80.0e6,
        density: 7850.0,
        note: "modern replacement gearing",
    },
];

/// A material by name.
pub fn material(name: &str) -> Result<Material> {
    let key = name.trim().to_ascii_lowercase().replace(' ', "-");
    MATERIALS
        .iter()
        .find(|m| m.name == key)
        .copied()
        .ok_or_else(|| {
            let names: Vec<_> = MATERIALS.iter().map(|m| m.name).collect();
            Error::range(format!(
                "no material called {name:?}; the materials are {}",
                names.join(", ")
            ))
        })
}

/// Lewis's form factor for a tooth of a gear with `teeth` teeth, in its circular pitch form
/// for the stubby fourteen and a half degree profile old patterns come nearest to.
pub fn lewis_factor(teeth: u32) -> f64 {
    0.124 - 0.684 / teeth as f64
}

/// Barth's factor for the shock of teeth meeting at speed `v` m/s on cast or cut gearing.
pub fn speed_factor(v: f64) -> f64 {
    3.05 / (3.05 + v.max(0.0))
}

/// The load on one mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Load {
    /// Force along the pitch line, in newtons.
    pub force: f64,
    /// Pitch line speed, in m/s.
    pub speed: f64,
    /// Bending stress at the root of the driver's and the driven gear's teeth.
    pub driver_stress: f64,
    pub driven_stress: f64,
}

impl Load {
    /// The share of their working stress the driver's and driven teeth reach, after the
    /// speed factor: under one is safe.
    pub fn usage(&self, driver: &Material, driven: &Material) -> (f64, f64) {
        let k = speed_factor(self.speed);
        (
            self.driver_stress / (driver.stress * k),
            self.driven_stress / (driven.stress * k),
        )
    }
}

impl Mesh {
    /// The load when the mesh carries `power` watts with the driver at `rpm` and teeth `face`
    /// wide.
    pub fn load(&self, power: f64, rpm: f64, face: f64) -> Result<Load> {
        positive("a face width", face)?;
        positive("a turning speed", rpm)?;
        crate::error::not_negative("the power carried", power)?;
        let speed = self.pitch_line_speed(rpm);
        let force = power / speed;
        let stress = |g: &Gear| force / (face * g.pitch * lewis_factor(g.teeth));
        Ok(Load {
            force,
            speed,
            driver_stress: stress(&self.driver),
            driven_stress: stress(&self.driven),
        })
    }
}

/// The tooth counts each gear of a corn mill train may take in a search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ranges {
    pub pit: (u32, u32),
    pub wallower: (u32, u32),
    pub spur: (u32, u32),
    pub nut: (u32, u32),
}

impl Default for Ranges {
    /// The sizes found in English corn mills of the eighteenth and nineteenth centuries.
    fn default() -> Ranges {
        Ranges {
            pit: (60, 130),
            wallower: (20, 48),
            spur: (80, 160),
            nut: (14, 30),
        }
    }
}

/// A set of tooth counts for a corn mill train.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Counts {
    pub pit: u32,
    pub wallower: u32,
    pub spur: u32,
    pub nut: u32,
}

impl Counts {
    /// How many times faster the stone turns than the wheel.
    pub fn step_up(&self) -> f64 {
        self.pit as f64 / self.wallower as f64 * self.spur as f64 / self.nut as f64
    }
}

/// Tooth counts that bring a wheel at `wheel_rpm` to stones at `stone_rpm` within `tolerance`
/// (a share, such as 0.01), every pair hunting, nearest first and smallest gears first among
/// equals; at most `count` of them.
pub fn search(
    wheel_rpm: f64,
    stone_rpm: f64,
    tolerance: f64,
    ranges: &Ranges,
    count: usize,
) -> Result<Vec<Counts>> {
    positive("the wheel's speed", wheel_rpm)?;
    positive("the stones' speed", stone_rpm)?;
    positive("the tolerance", tolerance)?;
    let want = stone_rpm / wheel_rpm;
    let hunts = |a: u32, b: u32| gcd(a as u64, b as u64) == 1;
    let mut found: Vec<(f64, u32, Counts)> = Vec::new();
    for pit in ranges.pit.0..=ranges.pit.1 {
        for wallower in ranges.wallower.0..=ranges.wallower.1 {
            if !hunts(pit, wallower) {
                continue;
            }
            let first = pit as f64 / wallower as f64;
            for nut in ranges.nut.0..=ranges.nut.1 {
                let ideal = want / first * nut as f64;
                let centre = ideal.round() as i64;
                for spur in (centre - 1)..=(centre + 1) {
                    if spur < ranges.spur.0 as i64 || spur > ranges.spur.1 as i64 {
                        continue;
                    }
                    let spur = spur as u32;
                    if !hunts(spur, nut) {
                        continue;
                    }
                    let c = Counts {
                        pit,
                        wallower,
                        spur,
                        nut,
                    };
                    let error = (c.step_up() / want - 1.0).abs();
                    if error <= tolerance {
                        found.push((error, pit + wallower + spur + nut, c));
                    }
                }
            }
        }
    }
    if found.is_empty() {
        return Err(Error::range(format!(
            "no hunting train within {:.1}% of {want:.2} to 1 in those tooth ranges",
            tolerance * 100.0
        )));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    found.dedup_by(|a, b| a.2 == b.2);
    Ok(found.into_iter().take(count.max(1)).map(|f| f.2).collect())
}
