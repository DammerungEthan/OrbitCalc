//! A simple model of orbital decay by air drag around the Earth.
//!
//! The density is the static exponential model of Vallado, "Fundamentals of
//! Astrodynamics and Applications", table 8-4, as reproduced in
//! SatelliteToolboxAtmosphericModels.jl (retrieved 2027-01-01). Real density
//! changes several-fold with solar activity, so decay times are only an order
//! of magnitude. The air does not rotate, and only drag acts.

use std::f64::consts::TAU;

use super::error::{OrbitError, positive};

/// Base altitude (km), density there (kg/m³) and scale height (km).
const TABLE: [(f64, f64, f64); 28] = [
    (0.0, 1.225, 7.249),
    (25.0, 3.899e-2, 6.349),
    (30.0, 1.774e-2, 6.682),
    (40.0, 3.972e-3, 7.554),
    (50.0, 1.057e-3, 8.382),
    (60.0, 3.206e-4, 7.714),
    (70.0, 8.770e-5, 6.549),
    (80.0, 1.905e-5, 5.799),
    (90.0, 3.396e-6, 5.382),
    (100.0, 5.297e-7, 5.877),
    (110.0, 9.661e-8, 7.263),
    (120.0, 2.438e-8, 9.473),
    (130.0, 8.484e-9, 12.636),
    (140.0, 3.845e-9, 16.149),
    (150.0, 2.070e-9, 22.523),
    (180.0, 5.464e-10, 29.740),
    (200.0, 2.789e-10, 37.105),
    (250.0, 7.248e-11, 45.546),
    (300.0, 2.418e-11, 53.628),
    (350.0, 9.518e-12, 53.298),
    (400.0, 3.725e-12, 58.515),
    (450.0, 1.585e-12, 60.828),
    (500.0, 6.967e-13, 63.822),
    (600.0, 1.454e-13, 71.835),
    (700.0, 3.614e-14, 88.667),
    (800.0, 1.170e-14, 124.64),
    (900.0, 5.245e-15, 181.05),
    (1000.0, 3.019e-15, 268.00),
];

/// Below this periapsis altitude the satellite is taken to have come down, m.
pub const REENTRY_ALTITUDE: f64 = 100e3;

/// Longest stretch followed, s: 200 years.
const HORIZON: f64 = 200.0 * 365.25 * 86_400.0;

/// Air density at `altitude` metres above the surface, kg/m³.
pub fn density(altitude: f64) -> f64 {
    let km = (altitude / 1e3).max(0.0);
    let (base, rho, scale) = TABLE
        .iter()
        .rev()
        .find(|(base, ..)| km >= *base)
        .copied()
        .unwrap_or(TABLE[0]);
    rho * (-(km - base) / scale).exp()
}

/// One moment of a decaying orbit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Seconds from the start.
    pub time: f64,
    /// Altitudes, m.
    pub periapsis: f64,
    pub apoapsis: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decay {
    /// When it comes down, s; `None` if not within 200 years.
    pub reentry: Option<f64>,
    pub samples: Vec<Sample>,
}

/// Rates of `a` and `e`, averaged over a revolution (King-Hele).
fn rates(mu: f64, body: f64, ballistic: f64, a: f64, e: f64) -> (f64, f64) {
    const POINTS: u32 = 180;
    let (mut da, mut de) = (0.0, 0.0);
    // Periodic integrand: equally spaced points converge very fast.
    for k in 0..POINTS {
        let cos = (TAU * f64::from(k) / f64::from(POINTS)).cos();
        let (up, down) = (1.0 + e * cos, 1.0 - e * cos);
        let rho = density(a * down - body);
        da += rho * up * (up / down).sqrt();
        de += rho * (up / down).sqrt() * cos;
    }
    let step = TAU / f64::from(POINTS);
    let period = TAU * a * (a / mu).sqrt();
    (
        -ballistic * a * a * da * step / period,
        -ballistic * a * (1.0 - e * e) * de * step / period,
    )
}

/// Follows an elliptic orbit until it comes down. `ballistic` is `Cd·A/m`,
/// m²/kg; `body` is the radius of the central body.
pub fn decay(mu: f64, body: f64, ballistic: f64, a: f64, e: f64) -> Result<Decay, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", body)?;
    positive("drag coefficient", ballistic)?;
    positive("semi-major axis", a)?;
    if !(0.0..1.0).contains(&e) {
        return Err(OrbitError::EllipticOnly("orbital decay"));
    }
    let (mut a, mut e, mut time) = (a, e, 0.0);
    let mut samples = Vec::new();
    loop {
        let periapsis = a * (1.0 - e) - body;
        samples.push(Sample {
            time,
            periapsis,
            apoapsis: a * (1.0 + e) - body,
        });
        if periapsis <= REENTRY_ALTITUDE {
            return Ok(Decay {
                reentry: Some(time),
                samples,
            });
        }
        if time >= HORIZON || samples.len() > 100_000 {
            return Ok(Decay {
                reentry: None,
                samples,
            });
        }
        let (da, de) = rates(mu, body, ballistic, a, e);
        // Small enough that the density barely changes within a step.
        let by_a = 1e3 / da.abs();
        let by_e = 2e-3 / de.abs();
        let dt = by_a
            .min(by_e)
            .min(HORIZON / 400.0)
            .min(HORIZON - time + 1.0);
        a += da * dt;
        e = (e + de * dt).max(0.0);
        time += dt;
    }
}
