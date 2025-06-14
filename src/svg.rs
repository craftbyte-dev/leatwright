//! Drawings as SVG text: a few primitives, and line charts with axes, ticks and a key.

use std::fmt::Write as _;

/// Colours for series, in the order they are used.
pub const COLOURS: [&str; 6] = [
    "#1f5f8b", "#c05621", "#2f855a", "#805ad5", "#b7791f", "#9b2c2c",
];

/// Make text safe inside SVG.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A number written briefly for coordinates.
fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// A drawing built element by element.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    pub width: f64,
    pub height: f64,
    body: String,
}

impl Drawing {
    /// An empty drawing on a white ground.
    pub fn new(width: f64, height: f64) -> Drawing {
        let mut d = Drawing {
            width,
            height,
            body: String::new(),
        };
        d.rect(0.0, 0.0, width, height, "#ffffff", "none");
        d
    }

    /// A rectangle.
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str, stroke: &str) {
        let _ = writeln!(
            self.body,
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fill}" stroke="{stroke}"/>"#,
            n(x),
            n(y),
            n(w),
            n(h)
        );
    }

    /// A straight line.
    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, stroke: &str, width: f64) {
        let _ = writeln!(
            self.body,
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{stroke}" stroke-width="{}"/>"#,
            n(x1),
            n(y1),
            n(x2),
            n(y2),
            n(width)
        );
    }

    /// An open line through points.
    pub fn polyline(&mut self, points: &[(f64, f64)], stroke: &str, width: f64) {
        if points.len() < 2 {
            return;
        }
        let pts: Vec<String> = points
            .iter()
            .map(|&(x, y)| format!("{},{}", n(x), n(y)))
            .collect();
        let _ = writeln!(
            self.body,
            r#"<polyline points="{}" fill="none" stroke="{stroke}" stroke-width="{}" stroke-linejoin="round"/>"#,
            pts.join(" "),
            n(width)
        );
    }

    /// A closed, filled shape.
    pub fn polygon(&mut self, points: &[(f64, f64)], fill: &str, stroke: &str) {
        if points.len() < 3 {
            return;
        }
        let pts: Vec<String> = points
            .iter()
            .map(|&(x, y)| format!("{},{}", n(x), n(y)))
            .collect();
        let _ = writeln!(
            self.body,
            r#"<polygon points="{}" fill="{fill}" stroke="{stroke}"/>"#,
            pts.join(" ")
        );
    }

    /// A circle.
    pub fn circle(&mut self, cx: f64, cy: f64, r: f64, fill: &str, stroke: &str) {
        let _ = writeln!(
            self.body,
            r#"<circle cx="{}" cy="{}" r="{}" fill="{fill}" stroke="{stroke}"/>"#,
            n(cx),
            n(cy),
            n(r)
        );
    }

    /// Text; `anchor` is start, middle or end.
    pub fn text(&mut self, x: f64, y: f64, text: &str, size: f64, anchor: &str) {
        let _ = writeln!(
            self.body,
            r##"<text x="{}" y="{}" font-family="sans-serif" font-size="{}" text-anchor="{anchor}" fill="#222222">{}</text>"##,
            n(x),
            n(y),
            n(size),
            escape(text)
        );
    }

    /// The finished SVG document.
    pub fn finish(&self) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n{}</svg>\n",
            self.body,
            w = n(self.width),
            h = n(self.height)
        )
    }
}

/// A tidy step for axis ticks: 1, 2 or 5 times a power of ten, giving about `count` ticks.
pub fn tick_step(span: f64, count: usize) -> f64 {
    if !(span.is_finite() && span > 0.0) {
        return 1.0;
    }
    let raw = span / count.max(1) as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let r = raw / mag;
    let nice = if r < 1.5 {
        1.0
    } else if r < 3.5 {
        2.0
    } else if r < 7.5 {
        5.0
    } else {
        10.0
    };
    nice * mag
}

/// One line on a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub name: String,
    pub points: Vec<(f64, f64)>,
}

/// A line chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub series: Vec<Series>,
    /// Start the y axis at zero rather than at the lowest value.
    pub y_from_zero: bool,
}

impl Chart {
    /// A chart with a title and axis labels and no series yet.
    pub fn new(title: &str, x_label: &str, y_label: &str) -> Chart {
        Chart {
            title: title.into(),
            x_label: x_label.into(),
            y_label: y_label.into(),
            series: Vec::new(),
            y_from_zero: true,
        }
    }

    /// Add a series.
    pub fn add(&mut self, name: &str, points: Vec<(f64, f64)>) {
        self.series.push(Series {
            name: name.into(),
            points,
        });
    }

    fn bounds(&self) -> (f64, f64, f64, f64) {
        let pts = self
            .series
            .iter()
            .flat_map(|s| s.points.iter())
            .filter(|p| p.0.is_finite() && p.1.is_finite());
        let (mut x0, mut x1, mut y0, mut y1) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for &(x, y) in pts {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        if !x0.is_finite() {
            return (0.0, 1.0, 0.0, 1.0);
        }
        if self.y_from_zero {
            y0 = y0.min(0.0);
        }
        if x1 <= x0 {
            x1 = x0 + 1.0;
        }
        if y1 <= y0 {
            y1 = y0 + 1.0;
        }
        (x0, x1, y0, y1)
    }

    /// The chart as an SVG document.
    pub fn render(&self) -> String {
        let (w, h) = (720.0, 440.0);
        let (left, right, top, bottom) = (70.0, 160.0, 40.0, 50.0);
        let (x0, x1, y0, y1) = self.bounds();
        let ys = tick_step(y1 - y0, 6);
        let (y0, y1) = ((y0 / ys).floor() * ys, (y1 / ys).ceil() * ys);
        let px = |x: f64| left + (x - x0) / (x1 - x0) * (w - left - right);
        let py = |y: f64| h - bottom - (y - y0) / (y1 - y0) * (h - top - bottom);
        let mut d = Drawing::new(w, h);
        d.text(w / 2.0, 24.0, &self.title, 16.0, "middle");
        let xs = tick_step(x1 - x0, 8);
        let mut x = (x0 / xs).ceil() * xs;
        while x <= x1 + xs * 1e-9 {
            d.line(px(x), h - bottom, px(x), top, "#e2e2e2", 1.0);
            d.text(px(x), h - bottom + 16.0, &n(x), 11.0, "middle");
            x += xs;
        }
        let mut y = y0;
        while y <= y1 + ys * 1e-9 {
            d.line(left, py(y), w - right, py(y), "#e2e2e2", 1.0);
            d.text(left - 6.0, py(y) + 4.0, &n(y), 11.0, "end");
            y += ys;
        }
        d.line(left, h - bottom, w - right, h - bottom, "#444444", 1.0);
        d.line(left, h - bottom, left, top, "#444444", 1.0);
        d.text(
            (left + w - right) / 2.0,
            h - 12.0,
            &self.x_label,
            12.0,
            "middle",
        );
        d.text(16.0, top - 12.0, &self.y_label, 12.0, "start");
        for (i, s) in self.series.iter().enumerate() {
            let colour = COLOURS[i % COLOURS.len()];
            let pts: Vec<(f64, f64)> = s
                .points
                .iter()
                .filter(|p| p.0.is_finite() && p.1.is_finite())
                .map(|&(x, y)| (px(x), py(y)))
                .collect();
            d.polyline(&pts, colour, 2.0);
            let ky = top + 10.0 + 20.0 * i as f64;
            d.line(w - right + 12.0, ky, w - right + 36.0, ky, colour, 3.0);
            d.text(w - right + 42.0, ky + 4.0, &s.name, 12.0, "start");
        }
        d.finish()
    }
}

/// Write a drawing to a file, naming the file in any error.
pub fn save(path: &std::path::Path, svg: &str) -> crate::error::Result<()> {
    std::fs::write(path, svg).map_err(|e| crate::error::Error::io(path, e))
}

/// A bar chart of named values, bars of no value left out but named.
pub fn bars(title: &str, unit: &str, items: &[(String, Option<f64>)]) -> String {
    let (w, h) = (720.0, 420.0);
    let (left, right, top, bottom) = (70.0, 30.0, 50.0, 80.0);
    let most = items.iter().filter_map(|i| i.1).fold(0.0, f64::max);
    let step = tick_step(most.max(1e-9), 5);
    let ceiling = ((most / step).ceil() * step).max(step);
    let mut d = Drawing::new(w, h);
    d.text(w / 2.0, 26.0, title, 16.0, "middle");
    let plot_h = h - top - bottom;
    let py = |v: f64| h - bottom - v / ceiling * plot_h;
    let mut v = 0.0;
    while v <= ceiling + step * 1e-9 {
        d.line(left, py(v), w - right, py(v), "#e2e2e2", 1.0);
        d.text(left - 6.0, py(v) + 4.0, &n(v), 11.0, "end");
        v += step;
    }
    d.text(16.0, top - 14.0, unit, 12.0, "start");
    let slot = (w - left - right) / items.len().max(1) as f64;
    for (i, (name, value)) in items.iter().enumerate() {
        let x = left + slot * i as f64;
        match value {
            Some(v) => d.rect(
                x + slot * 0.15,
                py(*v),
                slot * 0.7,
                h - bottom - py(*v),
                COLOURS[i % COLOURS.len()],
                "none",
            ),
            None => d.text(x + slot / 2.0, h - bottom - 6.0, "none", 11.0, "middle"),
        }
        d.text(x + slot / 2.0, h - bottom + 18.0, name, 12.0, "middle");
    }
    d.line(left, h - bottom, w - right, h - bottom, "#444444", 1.0);
    d.finish()
}
