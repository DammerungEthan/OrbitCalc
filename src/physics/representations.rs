//! The orbit seen in velocity space, in energy and in time.

use super::error::{OrbitError, checked, positive};
use super::orbital_elements::OrbitShape;
use super::orbital_period::{period, time_from_periapsis, true_anomaly_at};

/// Open orbits have no period: their passage is split out to this distance, in
/// periapsis radii.
const OPEN_PASSAGE_REACH: f64 = 5.0;

/// Consecutive stretches of an orbit that take the same time. By Kepler's
/// second law the radius vector sweeps the same area in each.
#[derive(Debug, Clone, PartialEq)]
pub struct EqualTimes {
    /// Time from periapsis at the first boundary, s.
    pub start: f64,
    /// Duration of each stretch, s.
    pub step: f64,
    /// Area swept in each stretch, `h·Δt/2`, m².
    pub area: f64,
    /// True anomaly at each boundary, one more than there are stretches.
    pub anomalies: Vec<f64>,
}

/// Splits one revolution of an ellipse, starting at periapsis, into `count`
/// equal times. An open orbit splits the passage centred on periapsis.
pub fn equal_times(mu: f64, shape: OrbitShape, count: u32) -> Result<EqualTimes, OrbitError> {
    positive("gravitational parameter", mu)?;
    positive("number of sectors", f64::from(count))?;
    let (start, span) = match shape.true_anomaly_limit() {
        None => (0.0, period(mu, shape)?),
        Some(_) => {
            let reach = OPEN_PASSAGE_REACH * shape.periapsis();
            let cos = (shape.semi_latus_rectum() / reach - 1.0) / shape.eccentricity();
            let end = time_from_periapsis(mu, shape, cos.clamp(-1.0, 1.0).acos())?;
            (-end, 2.0 * end)
        }
    };
    let step = span / f64::from(count);
    let h = (mu * shape.semi_latus_rectum()).sqrt();
    let anomalies = (0..=count)
        .map(|k| true_anomaly_at(mu, shape, start + step * f64::from(k)))
        .collect::<Result<_, _>>()?;
    Ok(EqualTimes {
        start,
        step,
        area: checked("swept area", 0.5 * h * step)?,
        anomalies,
    })
}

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
