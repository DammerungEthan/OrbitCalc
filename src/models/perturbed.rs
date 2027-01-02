//! The optional effects beyond two bodies applied to an orbit: `J2` drift and
//! the track over the ground. Nothing here changes a Keplerian result.

use crate::i18n::Lang;
use crate::physics::anomalies::{
    eccentric_from_true, mean_from_eccentric, solve_kepler_elliptic, true_from_eccentric,
};
use crate::physics::ground_track::sub_point;
use crate::physics::oblateness::{Drift, drift, j2};
use crate::physics::orbital_period::{time_from_periapsis, true_anomaly_at};
use crate::physics::{BodyId, OrbitError};

use super::orbit::{CentralChoice, OrbitInput, Solution};

/// Why a model does not apply to an orbit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModelError {
    /// Custom bodies and the Sun have no equator and rotation to use here.
    UnknownBody,
    Physics(OrbitError),
}

impl ModelError {
    pub fn message(&self, lang: Lang) -> String {
        match self {
            Self::UnknownBody => lang
                .pick(
                    "This needs a planet or the Moon as the central body.",
                    "Hace falta un planeta o la Luna como cuerpo central.",
                )
                .into(),
            Self::Physics(OrbitError::EllipticOnly(_)) => lang
                .pick(
                    "This only applies to elliptic orbits.",
                    "Solo se aplica a órbitas elípticas.",
                )
                .into(),
            Self::Physics(error) => error.to_string(),
        }
    }
}

fn planet(input: &OrbitInput) -> Result<BodyId, ModelError> {
    match input.central {
        CentralChoice::Body(id) if id != BodyId::Sun => Ok(id),
        _ => Err(ModelError::UnknownBody),
    }
}

/// The mean `J2` rates of an orbit.
pub fn j2_drift(input: &OrbitInput, solution: &Solution) -> Result<Drift, ModelError> {
    let body = planet(input)?;
    let j2 = j2(body).ok_or(ModelError::UnknownBody)?;
    drift(
        solution.mu,
        j2,
        body.data().radius,
        solution.shape(),
        solution.elements.inclination(),
    )
    .map_err(ModelError::Physics)
}

/// The orbit `after` seconds from now with the mean drift of `Ω`, `ω` and the
/// mean anomaly. With no drift this is the Keplerian prediction.
pub fn with_j2(input: &OrbitInput, after: f64) -> Result<OrbitInput, ModelError> {
    let solution = input.solve().map_err(|_| ModelError::UnknownBody)?;
    let rates = j2_drift(input, &solution)?;
    let e = solution.shape().eccentricity();
    let ecc = eccentric_from_true(solution.elements.true_anomaly(), e);
    let mean = mean_from_eccentric(ecc, e) + (solution.mean_motion + rates.mean_anomaly) * after;
    let nu = true_from_eccentric(
        solve_kepler_elliptic(mean, e).map_err(ModelError::Physics)?,
        e,
    );
    let turned =
        |degrees: f64, rate: f64| (degrees + (rate * after).to_degrees()).rem_euclid(360.0);
    Ok(OrbitInput {
        raan_deg: turned(input.raan_deg, rates.raan),
        argument_of_periapsis_deg: turned(input.argument_of_periapsis_deg, rates.argument),
        true_anomaly_deg: nu.to_degrees().rem_euclid(360.0),
        ..*input
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundPoint {
    /// Seconds from now.
    pub time: f64,
    /// Degrees.
    pub latitude: f64,
    pub longitude: f64,
}

/// `count + 1` points under the spacecraft over the next `duration` seconds.
/// At time zero the prime meridian is taken to lie under the reference `+X`.
pub fn ground_track(
    input: &OrbitInput,
    duration: f64,
    count: u32,
    flattened: bool,
) -> Result<Vec<GroundPoint>, ModelError> {
    let body = planet(input)?.data();
    let solution = input.solve().map_err(|_| ModelError::UnknownBody)?;
    let (mu, shape) = (solution.mu, solution.shape());
    let start = time_from_periapsis(mu, shape, solution.elements.true_anomaly())
        .map_err(ModelError::Physics)?;
    (0..=count)
        .map(|k| {
            let time = duration * f64::from(k) / f64::from(count.max(1));
            let (orbit, nu) = if flattened {
                let orbit = with_j2(input, time)?
                    .solve()
                    .map_err(|_| ModelError::UnknownBody)?;
                (orbit, orbit.elements.true_anomaly())
            } else {
                let nu = true_anomaly_at(mu, shape, start + time).map_err(ModelError::Physics)?;
                (solution, nu)
            };
            let position = orbit.elements.orientation().to_reference(
                orbit
                    .shape()
                    .position_perifocal(nu)
                    .map_err(ModelError::Physics)?,
            );
            let (latitude, longitude) = sub_point(position, body.rotation_period, time);
            Ok(GroundPoint {
                time,
                latitude: latitude.to_degrees(),
                longitude: longitude.to_degrees(),
            })
        })
        .collect()
}
