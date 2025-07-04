//! leatwright: design and restoration calculations for watermills.
//!
//! The library holds the calculations and the command line in `cli` is a thin layer over it.
//! Internal units are SI throughout, with turning speeds in revolutions per minute (see
//! `units`).

pub mod auxiliary;
pub mod bom;
pub mod breast;
pub mod bucket;
pub mod channel;
pub mod check;
pub mod cli;
pub mod cost;
pub mod date;
pub mod day;
pub mod drawings;
pub mod dress;
pub mod error;
pub mod fit;
pub mod gauging;
pub mod gear;
pub mod generate;
pub mod geometry;
pub mod grain;
pub mod hydrology;
pub mod impulse;
pub mod inertia;
pub mod leat;
pub mod licence;
pub mod machine;
pub mod mill;
pub mod numeric;
pub mod overshot;
pub mod pond;
pub mod report;
pub mod screen;
pub mod screw;
pub mod shaft;
pub mod site;
pub mod sizing;
pub mod sluice;
pub mod stones;
pub mod summary;
pub mod survey;
pub mod svg;
pub mod table;
pub mod tail;
pub mod template;
pub mod topics;
pub mod units;
pub mod weir;
pub mod wheel;
pub mod year;

pub use error::{Error, Result};
