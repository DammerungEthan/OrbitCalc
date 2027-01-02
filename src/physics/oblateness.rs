//! Secular drift of an orbit around a flattened body (first order in `J2`).
//!
//! Only the mean rates: short-period wobbles, higher harmonics and any other
//! perturbation are ignored. `i`, `a` and `e` do not drift at this order.

use super::celestial_bodies::BodyId;
use super::error::{OrbitError, checked, positive};
use super::orbital_elements::OrbitShape;

/// `J2` of the bodies whose reference plane here is their equator, from the
/// NASA NSSDC planetary fact sheets
/// (<https://nssdc.gsfc.nasa.gov/planetary/factsheet/>, retrieved 2027-01-01).
/// The Sun is left out: its reference plane here is the ecliptic.
pub fn j2(body: BodyId) -> Option<f64> {
    let millionths = match body {
        BodyId::Sun => return None,
        BodyId::Mercury => 50.3,
        BodyId::Venus => 4.458,
        BodyId::Earth => 1082.63,
        BodyId::Moon => 202.7,
        BodyId::Mars => 1960.45,
        BodyId::Jupiter => 14_736.0,
        BodyId::Saturn => 16_298.0,
        BodyId::Uranus => 3343.43,
        BodyId::Neptune => 3411.0,
    };
    Some(millionths * 1e-6)
}

/// Mean rates, rad/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drift {
    /// Of the longitude of the ascending node `Ω`.
    pub raan: f64,
    /// Of the argument of periapsis `ω`.
    pub argument: f64,
    /// Of the mean anomaly, on top of the Keplerian mean motion.
    pub mean_anomaly: f64,
}

/// `radius` is the equatorial radius of the central body, m. Elliptic orbits
/// only.
pub fn drift(
    mu: f64,
    j2: f64,
    radius: f64,
    shape: OrbitShape,
    inclination: f64,
) -> Result<Drift, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("radius", radius)?;
    let e = shape.eccentricity();
    let Some(a) = shape.semi_major_axis().filter(|_| e < 1.0) else {
        return Err(OrbitError::EllipticOnly("the J2 drift"));
    };
    let n = (mu / a).sqrt() / a;
    let ratio = radius / shape.semi_latus_rectum();
    let k = checked("mean motion", 1.5 * n * j2 * ratio * ratio)?;
    let sin2 = inclination.sin().powi(2);
    Ok(Drift {
        raan: -k * inclination.cos(),
        argument: k * (2.0 - 2.5 * sin2),
        mean_anomaly: k * ((1.0 - e) * (1.0 + e)).sqrt() * (1.0 - 1.5 * sin2),
    })
}
