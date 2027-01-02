//! Lambert's problem: the orbit that goes from one position to another in a
//! given time. Universal variables, less than one revolution (Curtis,
//! algorithm 5.2).

use std::f64::consts::{PI, TAU};

use super::error::{OrbitError, finite, positive};

/// Velocities at both ends, m/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub departure: [f64; 3],
    pub arrival: [f64; 3],
}

/// Stumpff functions `C(z)` and `S(z)`.
fn stumpff(z: f64) -> (f64, f64) {
    if z > 1e-3 {
        let s = z.sqrt();
        ((1.0 - s.cos()) / z, (s - s.sin()) / (s * s * s))
    } else if z < -1e-3 {
        let s = (-z).sqrt();
        ((s.cosh() - 1.0) / -z, (s.sinh() - s) / (s * s * s))
    } else {
        (
            0.5 - z / 24.0 + z * z / 720.0,
            1.0 / 6.0 - z / 120.0 + z * z / 5040.0,
        )
    }
}

/// The arc from `from` to `to` in `time` seconds, going anticlockwise as seen
/// from `+Z`.
pub fn lambert(mu: f64, from: [f64; 3], to: [f64; 3], time: f64) -> Result<Arc, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("time", time)?;
    for x in from.into_iter().chain(to) {
        finite("position", x)?;
    }
    let norm = |v: [f64; 3]| v[0].hypot(v[1]).hypot(v[2]);
    let (r1, r2) = (
        positive("radius", norm(from))?,
        positive("radius", norm(to))?,
    );
    let dot: f64 = (0..3).map(|i| from[i] * to[i]).sum();
    let mut angle = (dot / (r1 * r2)).clamp(-1.0, 1.0).acos();
    if from[0] * to[1] - from[1] * to[0] < 0.0 {
        angle = TAU - angle;
    }
    // At 0° and 180° the plane of the orbit is not defined.
    if (angle - PI).abs() < 1e-6 || angle.sin().abs() < 1e-9 {
        return Err(OrbitError::NoTransfer);
    }
    let a = angle.sin() * (r1 * r2 / (1.0 - angle.cos())).sqrt();
    let y = |z: f64| {
        let (c, s) = stumpff(z);
        r1 + r2 + a * (z * s - 1.0) / c.sqrt()
    };
    // Bisection: the flight time grows with z.
    let (mut lo, mut hi) = (-1e4, TAU * TAU - 1e-9);
    for _ in 0..200 {
        let z = 0.5 * (lo + hi);
        let (c, s) = stumpff(z);
        let y = y(z);
        let early = y <= 0.0 || (y / c).powf(1.5) * s + a * y.sqrt() < mu.sqrt() * time;
        if early {
            lo = z;
        } else {
            hi = z;
        }
    }
    let z = 0.5 * (lo + hi);
    let (c, s) = stumpff(z);
    let y = y(z);
    let reached = (y / c).powf(1.5) * s + a * y.sqrt();
    if y.is_nan() || y <= 0.0 || (reached / (mu.sqrt() * time) - 1.0).abs() > 1e-6 {
        return Err(OrbitError::NoTransfer);
    }
    let f = 1.0 - y / r1;
    let g = a * (y / mu).sqrt();
    let g_dot = 1.0 - y / r2;
    Ok(Arc {
        departure: std::array::from_fn(|i| (to[i] - f * from[i]) / g),
        arrival: std::array::from_fn(|i| (g_dot * to[i] - from[i]) / g),
    })
}
