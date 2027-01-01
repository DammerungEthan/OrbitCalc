//! Physical constants and numerical thresholds.

/// Newtonian constant of gravitation, m³·kg⁻¹·s⁻² (CODATA 2018, ±0.00015e-11).
pub const GRAVITATIONAL_CONSTANT: f64 = 6.674_30e-11;

/// Seconds in a Julian day.
pub const SECONDS_PER_DAY: f64 = 86_400.0;

/// Orbits with `|e − 1|` below this, but not exactly zero, are rejected.
pub const NEAR_PARABOLIC_TOLERANCE: f64 = 1e-8;

/// Eccentricity (or `sin i`) below which an orbit is treated as circular
/// (or equatorial).
pub const SINGULARITY_TOLERANCE: f64 = 1e-8;
