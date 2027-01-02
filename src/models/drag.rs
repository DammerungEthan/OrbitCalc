//! Reshaping an orbit by moving one of its points.

use crate::physics::OrbitShape;

use super::orbit::{ErrorKind, Field, InputError, OrbitInput, SizeKind};

/// How close to the focus, as a fraction of the other apsis, and how far, as a
/// multiple of the periapsis, a dragged apsis can go.
const REACH: f64 = 1e4;

/// The point being moved, with where to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Drag {
    /// Distance from the focus, m. An ellipse keeps its apoapsis; an open orbit
    /// keeps its eccentricity.
    Periapsis(f64),
    /// Distance from the focus, m. The periapsis stays.
    Apoapsis(f64),
    /// True anomaly, radians. The orbit stays.
    Spacecraft(f64),
}

/// The input after moving a point. Targets out of reach stop at the limit.
pub fn drag(input: &OrbitInput, to: Drag) -> Result<OrbitInput, InputError> {
    let solution = input.solve()?;
    let shape = solution.shape();
    let fail = |error| InputError {
        field: Field::Size,
        kind: ErrorKind::Physics(error),
    };
    let reshaped = |shape: OrbitShape| {
        let (size_kind, size) = match (input.size_kind, shape.semi_major_axis()) {
            (SizeKind::SemiMajorAxis, Some(a)) => (SizeKind::SemiMajorAxis, a),
            _ => (SizeKind::Periapsis, shape.periapsis()),
        };
        OrbitInput {
            size_kind,
            size_km: size / 1e3,
            eccentricity: shape.eccentricity(),
            ..*input
        }
    };
    let new = match to {
        Drag::Spacecraft(nu) => {
            let nu = match shape.true_anomaly_limit() {
                Some(limit) => nu.clamp(-0.98 * limit, 0.98 * limit),
                None => nu.rem_euclid(std::f64::consts::TAU),
            };
            OrbitInput {
                true_anomaly_deg: nu.to_degrees(),
                ..*input
            }
        }
        Drag::Periapsis(distance) => match shape.apoapsis() {
            Some(apoapsis) => {
                let periapsis = distance.clamp(apoapsis / REACH, apoapsis);
                reshaped(OrbitShape::from_apsides(periapsis, apoapsis).map_err(fail)?)
            }
            None => {
                let now = shape.periapsis();
                let periapsis = distance.clamp(now / REACH, now * REACH);
                reshaped(OrbitShape::from_periapsis(periapsis, shape.eccentricity()).map_err(fail)?)
            }
        },
        Drag::Apoapsis(distance) => {
            let periapsis = shape.periapsis();
            let apoapsis = distance.clamp(periapsis, periapsis * REACH);
            reshaped(OrbitShape::from_apsides(periapsis, apoapsis).map_err(fail)?)
        }
    };
    new.solve()?;
    Ok(new)
}
