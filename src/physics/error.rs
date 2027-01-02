//! Error type and input checks shared by the physics modules.

use thiserror::Error;

/// Why a calculation could not be performed.
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum OrbitError {
    #[error("{name} must be a finite number")]
    NotFinite { name: &'static str },

    #[error("{name} must be greater than zero (got {value})")]
    NotPositive { name: &'static str, value: f64 },

    #[error("eccentricity must not be negative (got {0})")]
    NegativeEccentricity(f64),

    #[error(
        "semi-major axis {a} m has the wrong sign for eccentricity {e}: it must be positive for ellipses and negative for hyperbolas"
    )]
    SemiMajorAxisSign { a: f64, e: f64 },

    #[error("a parabola has no finite semi-major axis: define it by its periapsis distance")]
    ParabolaNeedsPeriapsis,

    #[error(
        "eccentricity {0} is too close to 1 to be computed reliably: use exactly 1 for a parabola"
    )]
    NearParabolic(f64),

    #[error("apoapsis ({apoapsis} m) must not be smaller than periapsis ({periapsis} m)")]
    ApsidesOrder { periapsis: f64, apoapsis: f64 },

    #[error("inclination must be between 0 and 180 degrees (got {0} rad)")]
    InclinationOutOfRange(f64),

    #[error(
        "true anomaly {nu} rad is not reached by this open orbit (|ν| must be below {limit} rad)"
    )]
    UnreachableTrueAnomaly { nu: f64, limit: f64 },

    #[error("{0} is only defined for elliptic orbits")]
    EllipticOnly(&'static str),

    #[error("motion along a line through the central body does not define an orbit")]
    Rectilinear,

    #[error("no single orbit joins these two positions in that time")]
    NoTransfer,

    #[error("{name} is outside the range of double-precision numbers")]
    Overflow { name: &'static str },

    #[error("Kepler's equation did not converge")]
    NoConvergence,
}

pub(crate) fn finite(name: &'static str, value: f64) -> Result<f64, OrbitError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(OrbitError::NotFinite { name })
    }
}

pub(crate) fn positive(name: &'static str, value: f64) -> Result<f64, OrbitError> {
    finite(name, value)?;
    if value > 0.0 {
        Ok(value)
    } else {
        Err(OrbitError::NotPositive { name, value })
    }
}

/// Rejects results that overflowed to infinity or became NaN.
pub(crate) fn checked(name: &'static str, value: f64) -> Result<f64, OrbitError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(OrbitError::Overflow { name })
    }
}
