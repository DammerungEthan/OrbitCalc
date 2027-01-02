//! Impulsive transfers between coplanar circular orbits.

use std::f64::consts::PI;

use super::error::{OrbitError, checked, positive};

/// Burns of a transfer, along the motion (negative ones brake), and its time.
#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    /// m/s.
    pub burns: Vec<f64>,
    /// From the first burn to the last, s.
    pub time: f64,
}

impl Transfer {
    /// Sum of the magnitudes of the burns, m/s.
    pub fn total(&self) -> f64 {
        self.burns.iter().map(|dv| dv.abs()).sum()
    }
}

/// Speed at distance `r` on the ellipse whose other apsis is at `other`.
fn apsis_speed(mu: f64, r: f64, other: f64) -> f64 {
    (2.0 * mu / r * (other / (r + other))).sqrt()
}

/// Half a period of the ellipse with apsides `r1` and `r2`.
fn half_period(mu: f64, r1: f64, r2: f64) -> f64 {
    let a = 0.5 * (r1 + r2);
    PI * a * (a / mu).sqrt()
}

/// Two burns from a circle of radius `r1` to one of radius `r2`.
pub fn hohmann(mu: f64, r1: f64, r2: f64) -> Result<Transfer, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", r1)?;
    positive("radius", r2)?;
    let burns = vec![
        apsis_speed(mu, r1, r2) - (mu / r1).sqrt(),
        (mu / r2).sqrt() - apsis_speed(mu, r2, r1),
    ];
    for dv in &burns {
        checked("velocity", *dv)?;
    }
    Ok(Transfer {
        burns,
        time: checked("period", half_period(mu, r1, r2))?,
    })
}

/// Three burns through a far point `rb`, which must not be inside either circle.
pub fn bielliptic(mu: f64, r1: f64, r2: f64, rb: f64) -> Result<Transfer, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", r1)?;
    positive("radius", r2)?;
    positive("radius", rb)?;
    let outer = r1.max(r2);
    if rb < outer {
        return Err(OrbitError::ApsidesOrder {
            periapsis: outer,
            apoapsis: rb,
        });
    }
    let burns = vec![
        apsis_speed(mu, r1, rb) - (mu / r1).sqrt(),
        apsis_speed(mu, rb, r2) - apsis_speed(mu, rb, r1),
        (mu / r2).sqrt() - apsis_speed(mu, r2, rb),
    ];
    for dv in &burns {
        checked("velocity", *dv)?;
    }
    Ok(Transfer {
        burns,
        time: checked("period", half_period(mu, r1, rb) + half_period(mu, rb, r2))?,
    })
}
