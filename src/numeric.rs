//! The few numerical methods the hydraulics need: bracketed roots, interpolation in a table
//! and integration of a smooth curve.

use crate::error::{Error, Result};

/// The most iterations any root search takes before it gives up.
pub const MAX_ITERATIONS: usize = 200;

/// A root of `f` between `lo` and `hi`, found by Brent's method. The ends must bracket a
/// change of sign. `what` names the search in the error when it fails.
pub fn root(what: &'static str, mut f: impl FnMut(f64) -> f64, lo: f64, hi: f64) -> Result<f64> {
    let (mut a, mut b) = (lo, hi);
    let (mut fa, mut fb) = (f(a), f(b));
    if !fa.is_finite() || !fb.is_finite() {
        return Err(Error::range(format!(
            "{what}: the search ends give no number"
        )));
    }
    if fa == 0.0 {
        return Ok(a);
    }
    if fb == 0.0 {
        return Ok(b);
    }
    if fa.signum() == fb.signum() {
        return Err(Error::range(format!(
            "{what}: no answer between {lo} and {hi}"
        )));
    }
    let (mut c, mut fc) = (a, fa);
    let mut d = b - a;
    let mut e = d;
    let tolerance = 1e-12;
    for _ in 0..MAX_ITERATIONS {
        if fb.signum() == fc.signum() {
            c = a;
            fc = fa;
            d = b - a;
            e = d;
        }
        if fc.abs() < fb.abs() {
            a = b;
            b = c;
            c = a;
            fa = fb;
            fb = fc;
            fc = fa;
        }
        let tol = 2.0 * f64::EPSILON * b.abs() + 0.5 * tolerance;
        let m = 0.5 * (c - b);
        if m.abs() <= tol || fb == 0.0 {
            return Ok(b);
        }
        if e.abs() >= tol && fa.abs() > fb.abs() {
            let s = fb / fa;
            let (mut p, mut q);
            if a == c {
                p = 2.0 * m * s;
                q = 1.0 - s;
            } else {
                let qa = fa / fc;
                let r = fb / fc;
                p = s * (2.0 * m * qa * (qa - r) - (b - a) * (r - 1.0));
                q = (qa - 1.0) * (r - 1.0) * (s - 1.0);
            }
            if p > 0.0 {
                q = -q;
            } else {
                p = -p;
            }
            if 2.0 * p < (3.0 * m * q - (tol * q).abs()).min((e * q).abs()) {
                e = d;
                d = p / q;
            } else {
                d = m;
                e = m;
            }
        } else {
            d = m;
            e = m;
        }
        a = b;
        fa = fb;
        b += if d.abs() > tol { d } else { tol.copysign(m) };
        fb = f(b);
        if !fb.is_finite() {
            return Err(Error::range(format!(
                "{what}: the search met a value with no number"
            )));
        }
    }
    Err(Error::NoConvergence {
        what,
        iterations: MAX_ITERATIONS,
    })
}

/// Widen `hi` by doubling until `f` changes sign between `lo` and it, then find the root.
/// For quantities like depths that start at zero and have no natural upper limit.
pub fn root_above(
    what: &'static str,
    mut f: impl FnMut(f64) -> f64,
    lo: f64,
    hi: f64,
) -> Result<f64> {
    let flo = f(lo);
    let mut top = hi;
    for _ in 0..60 {
        let ftop = f(top);
        if ftop.is_finite() && ftop.signum() != flo.signum() {
            return root(what, f, lo, top);
        }
        // widen away from the lower end, so a search over negative levels widens upwards too
        top = lo + 2.0 * (top - lo);
    }
    Err(Error::range(format!("{what}: no answer above {lo}")))
}

/// Straight-line interpolation in a table of rising `x`, held flat beyond the ends.
pub fn interpolate(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    assert_eq!(xs.len(), ys.len(), "a table needs one y for every x");
    assert!(!xs.is_empty(), "a table needs at least one row");
    if x <= xs[0] {
        return ys[0];
    }
    let last = xs.len() - 1;
    if x >= xs[last] {
        return ys[last];
    }
    let i = xs.partition_point(|&v| v <= x) - 1;
    let t = (x - xs[i]) / (xs[i + 1] - xs[i]);
    ys[i] + t * (ys[i + 1] - ys[i])
}

/// Check a table's `x` column rises strictly, naming the table in the error.
pub fn check_rising(what: &str, xs: &[f64]) -> Result<()> {
    if xs.is_empty() {
        return Err(Error::spec(format!("{what} has no rows")));
    }
    for w in xs.windows(2) {
        if w[1] <= w[0] || !w[1].is_finite() {
            return Err(Error::spec(format!(
                "{what} must rise from row to row, but {} follows {}",
                w[1], w[0]
            )));
        }
    }
    Ok(())
}

/// The integral of `f` from `a` to `b` by Simpson's rule over `n` panels (rounded up to even).
pub fn simpson(mut f: impl FnMut(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let n = (n.max(2) + 1) & !1;
    let h = (b - a) / n as f64;
    let mut sum = f(a) + f(b);
    for i in 1..n {
        let x = a + h * i as f64;
        sum += if i % 2 == 1 { 4.0 } else { 2.0 } * f(x);
    }
    sum * h / 3.0
}

/// The area under a table of points by the trapezium rule.
pub fn trapezium(xs: &[f64], ys: &[f64]) -> f64 {
    xs.windows(2)
        .zip(ys.windows(2))
        .map(|(x, y)| 0.5 * (y[0] + y[1]) * (x[1] - x[0]))
        .sum()
}

/// `n` evenly spaced values from `a` to `b` inclusive.
pub fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    match n {
        0 => Vec::new(),
        1 => vec![a],
        _ => (0..n)
            .map(|i| a + (b - a) * i as f64 / (n - 1) as f64)
            .collect(),
    }
}

/// The greatest common divisor, for counting teeth.
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The `x` between `lo` and `hi` where `f` is greatest: a coarse scan in `steps` first, since
/// wheel curves can be lumpy where buckets overfill, then golden section search about the best
/// point the scan found.
pub fn maximise(mut f: impl FnMut(f64) -> f64, lo: f64, hi: f64, steps: usize) -> f64 {
    let steps = steps.max(2);
    let mut best = lo;
    let mut top = f64::NEG_INFINITY;
    for i in 0..=steps {
        let x = lo + (hi - lo) * i as f64 / steps as f64;
        let v = f(x);
        if v > top {
            top = v;
            best = x;
        }
    }
    let step = (hi - lo) / steps as f64;
    let (mut a, mut b) = ((best - step).max(lo), (best + step).min(hi));
    let g = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..40 {
        let c = b - g * (b - a);
        let d = a + g * (b - a);
        if f(c) > f(d) {
            b = d;
        } else {
            a = c;
        }
    }
    0.5 * (a + b)
}
