//! A first mill file for a site: the wheel that suits its head and flow best, sized, with
//! stones to match its power and a hunting train to bring them to speed.

use crate::error::{Error, Result};
use crate::gear::{search, Ranges};
use crate::sizing;
use crate::wheel::Kind;

/// The shaft power one pair of stones of this size makes good use of, in watts.
const POWER_PER_PAIR: f64 = 4500.0;

/// A mill file for a site, as TOML text. `kind` chooses the wheel; when it is `None` the
/// kind that makes most power and is in its usual range is taken.
pub fn mill_file(name: &str, head: f64, q: f64, kind: Option<Kind>) -> Result<String> {
    if name.trim().is_empty() || name.contains('"') {
        return Err(Error::spec(
            "a mill's name must be given, without quotation marks",
        ));
    }
    let candidates = sizing::candidates(head, q)?;
    let chosen = match kind {
        Some(k) => candidates
            .into_iter()
            .find(|c| c.kind == k)
            .ok_or_else(|| Error::spec(format!("{} cannot be sized here", k.name())))?,
        None => candidates
            .into_iter()
            .filter(|c| c.kind != Kind::Screw && c.result.is_ok())
            .max_by(|a, b| {
                let pa = a.result.as_ref().map_or(0.0, |p| p.shaft_power)
                    * if a.usual { 1.0 } else { 0.5 };
                let pb = b.result.as_ref().map_or(0.0, |p| p.shaft_power)
                    * if b.usual { 1.0 } else { 0.5 };
                pa.total_cmp(&pb)
            })
            .ok_or_else(|| Error::range("no wheel can be built for that head and flow"))?,
    };
    if chosen.kind == Kind::Screw {
        return Err(Error::spec(
            "a mill file describes a wheel: use the screw command for a screw",
        ));
    }
    let p = chosen.result.map_err(|e| {
        Error::range(format!(
            "a {} cannot be built here: {e}",
            chosen.kind.name()
        ))
    })?;
    let pairs = ((p.shaft_power / POWER_PER_PAIR).floor() as usize).clamp(1, 4);
    let stone = if p.shaft_power / pairs as f64 > 6000.0 {
        1.37
    } else {
        1.22
    };
    let stone_rpm = crate::stones::RIM_SPEED * 60.0 / (std::f64::consts::PI * stone);
    let train = search(p.rpm, stone_rpm, 0.02, &Ranges::default(), 1)?[0];
    let mut s = format!(
        "# {name}: a first description, sized for a fall of {head:.2} m and {q:.3} m3/s.\n\
         # Measure the site and change every figure that differs.\n\n\
         name = \"{name}\"\nunits = \"metric\"\n\n\
         [wheel]\nkind = \"{}\"\ndiameter = \"{:.2} m\"\nwidth = \"{:.2} m\"\nhead = \"{head:.2} m\"\nflow = \"{q:.3} m3/s\"\nrpm = \"{:.2} rpm\"\n",
        chosen.kind.name(),
        chosen.diameter,
        chosen.width,
        p.rpm
    );
    if chosen.kind == Kind::Overshot {
        s.push_str("buckets = 40\nshroud = \"0.3 m\"\nbuild = \"timber\"\n");
    }
    if matches!(chosen.kind, Kind::HighBreast | Kind::LowBreast) {
        s.push_str(&format!(
            "buckets = {}\nshroud = \"0.35 m\"\n",
            ((std::f64::consts::PI * chosen.diameter / 0.35).round() as usize).clamp(16, 120)
        ));
    }
    s.push_str(&format!(
        "\n[gearing]\npit = {}\nwallower = {}\nspur = {}\nnuts = [{}]\npitch = \"4 in\"\nspur_pitch = \"3 in\"\nface = \"6 in\"\n",
        train.pit,
        train.wallower,
        train.spur,
        vec![train.nut.to_string(); pairs].join(", ")
    ));
    for i in 0..pairs {
        s.push_str(&format!(
            "\n[[stones]]\nname = \"pair {}\"\nkind = \"french-burr\"\ndiameter = \"{stone:.2} m\"\nproduct = \"wholemeal\"\n",
            i + 1
        ));
    }
    // what is written must read back as a working mill
    check_back(&s)?;
    Ok(s)
}

/// The depth a new pond is dug to, in metres, and the width of bywash it is given for each
/// cubic metre a second the wheel takes.
const POND_DEPTH: f64 = 1.5;
const BYWASH_PER_FLOW: f64 = 6.0;

/// A mill file as `mill_file` gives, with a pond that feeds the wheel for `hours` with
/// nothing coming in, and the usual working hours to go with it.
pub fn mill_file_with_pond(
    name: &str,
    head: f64,
    q: f64,
    kind: Option<Kind>,
    hours: f64,
) -> Result<String> {
    if !(0.5..=24.0).contains(&hours) {
        return Err(Error::range(
            "a pond is sized for half an hour to a day of the wheel's flow",
        ));
    }
    let mut s = mill_file(name, head, q, kind)?;
    let area = q * hours * 3600.0 / POND_DEPTH;
    s.push_str(&format!(
        "\n[pond]\nfloor = \"{:.2} m\"\ndepth = \"{POND_DEPTH:.2} m\"\narea = \"{area:.0} m2\"\nbanks = 1.5\nbywash = \"{:.2} m\"\nhours = \"07:00-12:00,13:00-17:00\"\n",
        head - POND_DEPTH,
        (BYWASH_PER_FLOW * q).max(1.0)
    ));
    check_back(&s)?;
    Ok(s)
}

fn check_back(s: &str) -> Result<()> {
    let site = crate::site::Site::parse("the new mill file", s, std::path::Path::new("."))?;
    crate::mill::Mill::from_site(&site)?;
    Ok(())
}
