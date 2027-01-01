//! Energy and angular momentum.

use super::error::{OrbitError, checked, positive};
use super::orbital_elements::OrbitShape;

/// Specific orbital energy `ε = −μ/(2a) = −μ(1 − e²)/(2p)`, J/kg.
/// Negative for ellipses, zero for parabolas, positive for hyperbolas.
pub fn specific_energy(mu: f64, shape: OrbitShape) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    let e = shape.eccentricity();
    if e == 1.0 {
        return Ok(0.0);
    }
    let energy = -(mu / shape.semi_latus_rectum()) * ((1.0 - e) * (1.0 + e)) / 2.0;
    checked("specific energy", energy)
}

/// Specific angular momentum `h = √(μp)`, m²/s.
pub fn specific_angular_momentum(mu: f64, shape: OrbitShape) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    checked(
        "specific angular momentum",
        mu.sqrt() * shape.semi_latus_rectum().sqrt(),
    )
}

/// Total orbital energy `E = m·ε`, J. `m` is the mass of the orbiting body.
pub fn total_energy(mu: f64, shape: OrbitShape, mass: f64) -> Result<f64, OrbitError> {
    positive("spacecraft mass", mass)?;
    checked("orbital energy", mass * specific_energy(mu, shape)?)
}

/// Orbital angular momentum `L = m·h`, kg·m²/s. `m` is the mass of the
/// **orbiting** body.
pub fn angular_momentum(mu: f64, shape: OrbitShape, mass: f64) -> Result<f64, OrbitError> {
    positive("spacecraft mass", mass)?;
    checked(
        "angular momentum",
        mass * specific_angular_momentum(mu, shape)?,
    )
}
