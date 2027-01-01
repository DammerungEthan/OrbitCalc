//! Two-body Keplerian mechanics.
//!
//! # Conventions
//!
//! * All quantities are SI: metres, seconds, kilograms, joules, m³/s².
//! * All angles are radians.
//! * `μ = GM` of the central body. The orbiting body's mass is neglected in the
//!   dynamics (`m ≪ M`), so `μ` does not include it.
//! * The semi-major axis `a` is positive for ellipses, negative for hyperbolas
//!   and undefined (infinite) for parabolas. Orbits are therefore stored as
//!   semi-latus rectum `p` and eccentricity `e`, which are finite for all three.
//!
//! # Numerical limitations
//!
//! * Arithmetic is IEEE 754 double precision.
//! * Time since periapsis on an ellipse is in `[0, T)`. For very eccentric
//!   orbits `T` is so large that times just before periapsis are resolved less
//!   finely: about `1e-7` rad of true anomaly at `e = 0.99999`.
//! * `0 < |e − 1| < 1e-8` is rejected: use an exactly parabolic orbit instead.
//! * Below `e = 1e-8` the periapsis direction is treated as undefined, and below
//!   `sin i = 1e-8` the ascending node is treated as undefined.

pub mod anomalies;
pub mod celestial_bodies;
pub mod constants;
pub mod error;
pub mod orbital_elements;
pub mod orbital_energy;
pub mod orbital_geometry;
pub mod orbital_period;
pub mod orbital_velocity;

pub use celestial_bodies::{BodyId, CelestialBody};
pub use error::OrbitError;
pub use orbital_elements::{ConicKind, KeplerianElements, OrbitShape, Singularity};
