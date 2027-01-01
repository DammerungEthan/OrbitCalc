//! The orbit seen in velocity space and in energy.

use super::error::{OrbitError, checked, positive};
use super::orbital_elements::OrbitShape;

/// The circle traced by the tip of the velocity vector, in the perifocal frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hodograph {
    /// The centre is at `(0, center_y)`: `eμ/h`.
    pub center_y: f64,
    /// `μ/h`.
    pub radius: f64,
}

/// Hodograph of an orbit. Open orbits only use part of the circle.
pub fn hodograph(mu: f64, shape: OrbitShape) -> Result<Hodograph, OrbitError> {
    positive("gravitational parameter", mu)?;
    // μ/h = √(μ/p).
    let radius = checked("velocity", (mu / shape.semi_latus_rectum()).sqrt())?;
    Ok(Hodograph {
        center_y: checked("velocity", shape.eccentricity() * radius)?,
        radius,
    })
}

/// Effective potential per unit mass, `h²/2r² − μ/r`. The radial motion happens
/// where it is not above the specific energy.
pub fn effective_potential(mu: f64, h: f64, r: f64) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("specific angular momentum", h)?;
    positive("radius", r)?;
    let ratio = h / r;
    checked("specific energy", 0.5 * ratio * ratio - mu / r)
}
