//! A written report on a mill in Markdown, for a restoration file or a grant application.

use crate::error::Result;
use crate::machine::Machine;
use crate::mill::Mill;
use crate::units::{fixed, Dimension, System};

/// A Markdown table from a header and rows.
pub fn markdown_table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut s = format!("| {} |\n", header.join(" | "));
    s.push_str(&format!(
        "|{}|\n",
        header.iter().map(|_| " --- ").collect::<Vec<_>>().join("|")
    ));
    for r in rows {
        s.push_str(&format!("| {} |\n", r.join(" | ")));
    }
    s
}

/// The whole report.
pub fn report(mill: &Mill, sys: System) -> Result<String> {
    let mut s = format!("# {}\n\n", mill.name);
    let p = mill.working_point()?;
    s.push_str(&format!(
        "{} under a fall of {}, set for {}. At {} it makes {} at the shaft, {}% of the power in the water.\n\n",
        capitalise(&mill.wheel.describe()),
        sys.show(Dimension::Length, mill.wheel.head()),
        sys.show(Dimension::Flow, mill.flow),
        sys.show(Dimension::Rotation, p.rpm),
        sys.show(Dimension::Power, p.shaft_power),
        fixed(100.0 * p.efficiency, 0)
    ));
    if let Some(d) = &mill.datum {
        s.push_str(&format!("Levels are given above {d}.\n\n"));
    }
    if let Some(series) = &mill.series {
        let sum = series.summary()?;
        s.push_str("## The water\n\n");
        s.push_str(&format!(
            "The record runs from {} to {} ({} days, {}% gauged). The mean flow is {}.\n\n",
            series.start,
            series.end(),
            sum.days,
            fixed(100.0 * series.completeness(), 0),
            sys.show(Dimension::Flow, sum.mean)
        ));
        let rows: Vec<Vec<String>> = sum
            .duration
            .iter()
            .filter(|(p, _)| [5.0, 20.0, 50.0, 80.0, 95.0].contains(p))
            .map(|(p, q)| vec![format!("Q{p}"), sys.show(Dimension::Flow, *q)])
            .collect();
        s.push_str(&markdown_table(&["exceeded", "flow"], &rows));
        if let Some(l) = &mill.licence {
            s.push_str(&format!(
                "\nThe licence leaves {} in the river and allows {}% of the flow above it, up to {}.\n",
                sys.show(Dimension::Flow, l.hands_off),
                fixed(100.0 * l.share, 0),
                sys.show(Dimension::Flow, l.max_rate)
            ));
        }
        s.push('\n');
    }
    if let Some(leat) = &mill.leat {
        s.push_str("## The leat\n\n");
        let rows: Vec<Vec<String>> = leat
            .uniform(mill.flow)?
            .iter()
            .map(|r| {
                vec![
                    r.name.clone(),
                    sys.show(Dimension::Length, r.depth),
                    sys.show(Dimension::Speed, r.velocity),
                    r.freeboard
                        .map_or("-".into(), |f| sys.show(Dimension::Length, f)),
                ]
            })
            .collect();
        s.push_str(&markdown_table(
            &["reach", "depth", "velocity", "freeboard"],
            &rows,
        ));
        s.push('\n');
    }
    s.push_str("## The wheel\n\n");
    let mut rows = vec![
        vec!["rim speed".into(), sys.show(Dimension::Speed, p.rim_speed)],
        vec![
            "shaft power".into(),
            sys.show(Dimension::Power, p.shaft_power),
        ],
        vec!["torque".into(), sys.show(Dimension::Torque, p.torque)],
        vec![
            "efficiency".into(),
            format!("{}%", fixed(100.0 * p.efficiency, 1)),
        ],
    ];
    if let Machine::Overshot(_) = mill.wheel {
        rows.push(vec![
            "buckets filled".into(),
            format!("{}%", fixed(100.0 * p.fill_ratio, 0)),
        ]);
        if let Some(a) = p.spill_start {
            rows.push(vec![
                "spilling from".into(),
                format!("{} degrees", fixed(a.to_degrees(), 0)),
            ]);
        }
    }
    s.push_str(&markdown_table(&["", ""], &rows));
    if !mill.stones.is_empty() {
        s.push_str("\n## The stones\n\n");
        let rows: Vec<Vec<String>> = mill
            .stone_work(p.shaft_power, p.rpm, mill.gear_loss())
            .iter()
            .zip(&mill.stones)
            .map(|(w, st)| {
                vec![
                    w.name.clone(),
                    format!("{} {}", sys.mark(st.pair.diameter), st.pair.kind.name),
                    sys.show(Dimension::Rotation, w.rpm),
                    format!("{} an hour", sys.show(Dimension::Mass, w.rate)),
                    st.product.name.into(),
                ]
            })
            .collect();
        s.push_str(&markdown_table(
            &["pair", "stones", "speed", "grinds", "making"],
            &rows,
        ));
    }
    if mill.series.is_some() {
        let y = crate::year::work(mill, 10.0)?;
        s.push_str(&format!(
            "\n## A year's work\n\nWorked ten hours a day through the record, the wheel does {} of work at the shaft in an average year.\n",
            sys.show(Dimension::Energy, y.yearly_energy())
        ));
    }
    let findings = crate::check::check(mill)?;
    s.push_str("\n## Findings\n\n");
    if findings.is_empty() {
        s.push_str("Nothing was found wrong.\n");
    } else {
        for f in &findings {
            s.push_str(&format!(
                "- **{}**, {}: {}\n",
                f.severity.word(),
                f.part,
                f.message
            ));
        }
    }
    Ok(s)
}

fn capitalise(text: &str) -> String {
    let mut c = text.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Draw the mill into `dir` beside its report: the wheel with its water, the record's
/// duration curve and the leat's long section, as far as the mill has them. Returns the
/// Markdown that shows them, with paths relative to the report.
pub fn drawings(mill: &Mill, dir: &std::path::Path, prefix: &str) -> Result<String> {
    std::fs::create_dir_all(dir).map_err(|e| crate::error::Error::io(dir, e))?;
    let p = mill.working_point()?;
    let mut md = String::from("\n## Drawings\n\n");
    let mut save = |name: &str, title: &str, svg: String| -> Result<()> {
        let file = format!("{prefix}-{name}.svg");
        crate::svg::save(&dir.join(&file), &svg)?;
        let shown = dir
            .file_name()
            .map_or(file.clone(), |d| format!("{}/{file}", d.to_string_lossy()));
        md.push_str(&format!("![{title}]({shown})\n\n"));
        Ok(())
    };
    if let Machine::Overshot(o) = &mill.wheel {
        save(
            "wheel",
            "The wheel with the water in its buckets",
            crate::drawings::overshot(o, mill.flow, p.rpm)?,
        )?;
    }
    if let Some(series) = &mill.series {
        save(
            "duration",
            "The flow duration curve",
            crate::drawings::duration(&series.known(), mill.licence.as_ref())?,
        )?;
    }
    if let Some(leat) = &mill.leat {
        let end = mill.head_level.unwrap_or(f64::NEG_INFINITY);
        save(
            "leat",
            "The leat in long section",
            crate::drawings::long_section(leat, &leat.backwater(mill.flow, end)?),
        )?;
    }
    Ok(md)
}

/// The estimate and, with a generator of `rated` watts, a year's generation and the payback,
/// as Markdown sections to follow the report.
pub fn costs(mill: &Mill, rated: Option<f64>, sys: System) -> Result<String> {
    let items = crate::cost::estimate(mill, rated)?;
    let total = crate::cost::total(&items);
    let mut s = String::from("\n## A first estimate\n\n");
    let rows: Vec<Vec<String>> = items
        .iter()
        .map(|i| vec![i.what.clone(), fixed(i.pounds, 0)])
        .collect();
    s.push_str(&markdown_table(&["item", "pounds"], &rows));
    s.push_str(&format!(
        "\nIn all about {} pounds at 2025 rates, before a millwright's quotation.\n",
        fixed(total, 0)
    ));
    if let (Some(r), Some(_)) = (rated, &mill.series) {
        let year = crate::year::work(mill, 24.0)?;
        let g = crate::generate::Generator::new(r)?;
        let gen =
            crate::generate::generate(&year, &g, &crate::generate::Prices::new(0.06, 0.24, 0.3)?);
        s.push_str(&format!(
            "\n## Generating\n\nA generator of {} would make {} in an average year, a capacity factor of {}%, worth about {} pounds a year{}.\n",
            sys.show(Dimension::Power, r),
            sys.show(Dimension::Energy, gen.energy),
            fixed(100.0 * gen.capacity_factor, 0),
            fixed(gen.value, 0),
            crate::cost::payback(total, gen.value).map_or(String::new(), |y| format!(", paying back the estimate in {} years", fixed(y, 0)))
        ));
    }
    Ok(s)
}
