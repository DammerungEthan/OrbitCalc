//! Orbital speeds.

use super::error::{OrbitError, checked, finite, positive};
use super::orbital_elements::OrbitShape;

/// Vis-viva equation `v² = μ(2/r − 1/a)`.
///
/// Pass `None` for `a` on a parabola (`1/a = 0`). Fails if `r` cannot be reached
/// on an orbit with this `a` (negative `v²`).
pub fn vis_viva(mu: f64, r: f64, a: Option<f64>) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", r)?;
    let inverse_a = match a {
        Some(a) => {
            finite("semi-major axis", a)?;
            checked("1/a", 1.0 / a)?
        }
        None => 0.0,
    };
    let v_squared = mu * (2.0 / r - inverse_a);
    let v_squared = checked("velocity", v_squared)?;
    if v_squared < 0.0 {
        return Err(OrbitError::NotPositive {
            name: "velocity squared",
            value: v_squared,
        });
    }
    Ok(v_squared.sqrt())
}

/// Circular orbit speed `v = √(μ/r)`.
pub fn circular_velocity(mu: f64, r: f64) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", r)?;
    checked("circular velocity", (mu / r).sqrt())
}

/// Escape speed `v = √(2μ/r)`.
pub fn escape_velocity(mu: f64, r: f64) -> Result<f64, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", r)?;
    checked("escape velocity", (2.0 * (mu / r)).sqrt())
}

/// Velocity `[vx, vy]` in the perifocal frame:
/// `√(μ/p) · [−sin ν, e + cos ν]`.
pub fn velocity_perifocal(mu: f64, shape: OrbitShape, nu: f64) -> Result<[f64; 2], OrbitError> {
    positive("gravitational parameter", mu)?;
    let nu = shape.normalize_true_anomaly(nu)?;
    let k = checked("velocity", (mu / shape.semi_latus_rectum()).sqrt())?;
    Ok([-k * nu.sin(), k * (shape.eccentricity() + nu.cos())])
}

/// Speed at true anomaly `ν`. Equivalent to vis-viva, but without the
/// cancellation of `2/r − 1/a` near the apoapsis of eccentric orbits.
pub fn speed_at(mu: f64, shape: OrbitShape, nu: f64) -> Result<f64, OrbitError> {
    let [vx, vy] = velocity_perifocal(mu, shape, nu)?;
    checked("speed", vx.hypot(vy))
}
