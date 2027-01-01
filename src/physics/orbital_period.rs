//! Period, mean motion and time of flight.

use std::f64::consts::TAU;

use super::anomalies::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    solve_kepler_elliptic, solve_kepler_hyperbolic, true_from_eccentric, true_from_hyperbolic,
};
use super::error::{OrbitError, checked, finite, positive};
use super::orbital_elements::{OrbitShape, wrap_pi};

/// Period `T = 2π√(a³/μ)`, s. Elliptic orbits only.
pub fn period(mu: f64, shape: OrbitShape) -> Result<f64, OrbitError> {
    if shape.eccentricity() >= 1.0 {
        return Err(OrbitError::EllipticOnly("the orbital period"));
    }
    checked("period", TAU / mean_motion(mu, shape)?)
}

/// Mean motion, rad/s: `√(μ/|a|³)` for ellipses and hyperbolas, and
/// `2√(μ/p³)` for parabolas (the rate of Barker's mean anomaly).
pub fn mean_motion(mu: f64, shape: OrbitShape) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    let n = match shape.semi_major_axis() {
        // Written as √(μ/a)/a so that a³ cannot overflow.
        Some(a) => (mu / a.abs()).sqrt() / a.abs(),
        None => {
            let p = shape.semi_latus_rectum();
            2.0 * (mu / p).sqrt() / p
        }
    };
    let n = checked("mean motion", n)?;
    positive("mean motion", n)
}

/// Signed time from the nearest periapsis passage, s: negative before it.
/// Ellipses give a value in `(−T/2, T/2]`.
///
/// Unlike [`time_since_periapsis`], this keeps full precision just before
/// periapsis on very eccentric ellipses.
pub fn time_from_periapsis(mu: f64, shape: OrbitShape, nu: f64) -> Result<f64, OrbitError> {
    let nu = wrap_pi(shape.normalize_true_anomaly(nu)?);
    let n = mean_motion(mu, shape)?;
    let e = shape.eccentricity();
    let mean = if e < 1.0 {
        mean_from_eccentric(eccentric_from_true(nu, e), e)
    } else if e == 1.0 {
        // Barker's equation: M = D + D³/3, D = tan(ν/2).
        let d = (nu / 2.0).tan();
        d + d * d * d / 3.0
    } else {
        mean_from_hyperbolic(hyperbolic_from_true(nu, e), e)
    };
    checked("time from periapsis", mean / n)
}

/// Time since the last periapsis passage, s.
///
/// Ellipses give a value in `[0, T)`. Open orbits pass periapsis only once, so
/// they give the signed value of [`time_from_periapsis`].
pub fn time_since_periapsis(mu: f64, shape: OrbitShape, nu: f64) -> Result<f64, OrbitError> {
    let time = time_from_periapsis(mu, shape, nu)?;
    if shape.eccentricity() < 1.0 && time < 0.0 {
        checked("time since periapsis", time + period(mu, shape)?)
    } else {
        Ok(time)
    }
}

/// Inverse of [`time_from_periapsis`] and [`time_since_periapsis`]: true anomaly after `seconds` from
/// periapsis passage. `seconds` may be negative or exceed one period.
pub fn true_anomaly_at(mu: f64, shape: OrbitShape, seconds: f64) -> Result<f64, OrbitError> {
    finite("time", seconds)?;
    let mean = checked("mean anomaly", mean_motion(mu, shape)? * seconds)?;
    let e = shape.eccentricity();
    let nu = if e < 1.0 {
        true_from_eccentric(solve_kepler_elliptic(mean, e)?, e)
    } else if e == 1.0 {
        // Closed-form root of D³ + 3D − 3M = 0.
        let d = 2.0 * ((1.5 * mean).asinh() / 3.0).sinh();
        2.0 * d.atan()
    } else {
        true_from_hyperbolic(solve_kepler_hyperbolic(mean, e)?, e)
    };
    shape.normalize_true_anomaly(nu)
}
