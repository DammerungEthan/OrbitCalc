//! Conversions between true, eccentric, hyperbolic and mean anomaly.
//!
//! Functions here take `e` as already validated: `0 ≤ e < 1` for the elliptic
//! ones and `e > 1` for the hyperbolic ones.

use std::f64::consts::{PI, TAU};

use super::error::{OrbitError, finite};

/// `E = 2·atan2(√(1−e)·sin(ν/2), √(1+e)·cos(ν/2))`.
pub fn eccentric_from_true(nu: f64, e: f64) -> f64 {
    let (s, c) = (nu / 2.0).sin_cos();
    2.0 * ((1.0 - e).sqrt() * s).atan2((1.0 + e).sqrt() * c)
}

/// `ν = 2·atan2(√(1+e)·sin(E/2), √(1−e)·cos(E/2))`.
pub fn true_from_eccentric(ecc: f64, e: f64) -> f64 {
    let (s, c) = (ecc / 2.0).sin_cos();
    2.0 * ((1.0 + e).sqrt() * s).atan2((1.0 - e).sqrt() * c)
}

/// Kepler's equation `M = E − e·sin E`, rearranged as
/// `(1−e)E + e(E − sin E)` to stay accurate when `e → 1` and `E → 0`.
pub fn mean_from_eccentric(ecc: f64, e: f64) -> f64 {
    (1.0 - e) * ecc + e * x_minus_sin(ecc)
}

/// `H = 2·atanh(√((e−1)/(e+1))·tan(ν/2))`.
pub fn hyperbolic_from_true(nu: f64, e: f64) -> f64 {
    2.0 * (((e - 1.0) / (e + 1.0)).sqrt() * (nu / 2.0).tan()).atanh()
}

/// `ν = 2·atan(√((e+1)/(e−1))·tanh(H/2))`.
pub fn true_from_hyperbolic(h: f64, e: f64) -> f64 {
    2.0 * (((e + 1.0) / (e - 1.0)).sqrt() * (h / 2.0).tanh()).atan()
}

/// Hyperbolic Kepler equation `M = e·sinh H − H`, rearranged as
/// `(e−1)H + e(sinh H − H)`.
pub fn mean_from_hyperbolic(h: f64, e: f64) -> f64 {
    (e - 1.0) * h + e * sinh_minus_x(h)
}

/// Solves `M = E − e·sin E` for `E` in `(−π, π]`; `M` may be any angle.
pub fn solve_kepler_elliptic(mean: f64, e: f64) -> Result<f64, OrbitError> {
    finite("mean anomaly", mean)?;
    // Only reduce angles outside (−π, π]: the round trip through rem_euclid
    // would destroy the low digits of a small negative M.
    let mut m = mean;
    if m.abs() > PI {
        m = m.rem_euclid(TAU);
        if m > PI {
            m -= TAU;
        }
    }
    // The equation is odd: solve for |M|, where E lies in [|M|, min(|M|+e, π)].
    let target = m.abs();
    // At and next to periapsis the cubic term is below rounding, so the linear
    // solution is exact. The iteration below converges badly this close to zero.
    if target < 1e-30 {
        return Ok(m / (1.0 - e));
    }
    let root = newton_bisect(
        target,
        (target + e).min(PI),
        |x| mean_from_eccentric(x, e) - target,
        |x| 1.0 - e * x.cos(),
    )?;
    Ok(root.copysign(m))
}

/// Solves `M = e·sinh H − H` for `H`.
pub fn solve_kepler_hyperbolic(mean: f64, e: f64) -> Result<f64, OrbitError> {
    finite("mean anomaly", mean)?;
    let target = mean.abs();
    // Since H ≤ sinh H: asinh(M/e) ≤ H ≤ asinh(M/(e−1)).
    let root = newton_bisect(
        (target / e).asinh(),
        (target / (e - 1.0)).asinh(),
        |x| mean_from_hyperbolic(x, e) - target,
        |x| e * x.cosh() - 1.0,
    )?;
    Ok(root.copysign(mean))
}

/// Newton's method for an increasing function, falling back to bisection when a
/// step leaves the bracket `[lo, hi]`.
fn newton_bisect(
    mut lo: f64,
    mut hi: f64,
    f: impl Fn(f64) -> f64,
    df: impl Fn(f64) -> f64,
) -> Result<f64, OrbitError> {
    let mut x = 0.5 * (lo + hi);
    for _ in 0..200 {
        let value = f(x);
        if value == 0.0 {
            return Ok(x);
        }
        if value > 0.0 {
            hi = x;
        } else {
            lo = x;
        }
        let mut next = x - value / df(x);
        if !(next > lo && next < hi) {
            next = 0.5 * (lo + hi);
        }
        if (next - x).abs() <= 2.0 * f64::EPSILON * x.abs() || next == x {
            return Ok(next);
        }
        x = next;
    }
    Err(OrbitError::NoConvergence)
}

/// `x − sin x`, by series for small `x` to avoid cancellation.
fn x_minus_sin(x: f64) -> f64 {
    if x.abs() < 0.5 {
        odd_series(x, -1.0)
    } else {
        x - x.sin()
    }
}

/// `sinh x − x`, by series for small `x` to avoid cancellation.
fn sinh_minus_x(x: f64) -> f64 {
    if x.abs() < 0.5 {
        odd_series(x, 1.0)
    } else {
        x.sinh() - x
    }
}

/// `x³/3! + s·x⁵/5! + x⁷/7! + …`, with `s = ±1` setting the alternation.
fn odd_series(x: f64, sign: f64) -> f64 {
    let x2 = x * x;
    let mut term = x * x2 / 6.0;
    let mut sum = term;
    for k in 2..10 {
        let n = f64::from(2 * k);
        term *= sign * x2 / (n * (n + 1.0));
        sum += term;
    }
    sum
}
