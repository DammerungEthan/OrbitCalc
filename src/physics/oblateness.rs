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

/// The mean semi-major axis behind an osculating one, to first order in `J2`.
/// The secular rates apply to it: the osculating value swings within each
/// revolution, and taking it as the mean one builds up an error along the track.
///
/// The total energy is conserved, `−μ/2a − R = −μ/2ā − ⟨R⟩`, with the
/// disturbing potential `R = μ·J2·Re²/(2r³)·(1 − 3 sin²i sin²u)` and `⟨R⟩` its
/// average over a revolution. `latitude_argument` is `u = ω + ν`.
pub fn mean_semi_major_axis(
    j2: f64,
    radius: f64,
    shape: OrbitShape,
    inclination: f64,
    latitude_argument: f64,
    true_anomaly: f64,
) -> Result<f64, OrbitError> {
    positive("radius", radius)?;
    let e = shape.eccentricity();
    let Some(a) = shape.semi_major_axis().filter(|_| e < 1.0) else {
        return Err(OrbitError::EllipticOnly("the J2 drift"));
    };
    let r = shape.radius(true_anomaly)?;
    let sin2 = inclination.sin().powi(2);
    let level = 1.0 - 1.5 * sin2;
    let now = (a / r).powi(3) * (level + 1.5 * sin2 * (2.0 * latitude_argument).cos());
    let average = level / ((1.0 - e) * (1.0 + e)).powf(1.5);
    let mean = a - j2 * radius * radius / a * (now - average);
    positive("semi-major axis", checked("semi-major axis", mean)?)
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
