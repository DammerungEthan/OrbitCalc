//! Reshaping an orbit by moving one of its points.

use crate::physics::OrbitShape;
use crate::physics::orbital_velocity::velocity_perifocal;

use super::launch::launch;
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

/// A small step of one of the draggable points, for the keyboard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Nudge {
    /// Change of the periapsis distance, as a fraction of it.
    Periapsis(f64),
    /// Change of the apoapsis distance, as a fraction of it.
    Apoapsis(f64),
    /// Change of the speed, as a fraction of it, keeping the direction.
    Speed(f64),
    /// Turn of the velocity in the orbital plane, radians, positive in the
    /// direction of motion.
    Turn(f64),
}

/// The input after one step. What stays is what stays when dragging the same
/// point. An open orbit has no apoapsis to move.
pub fn nudge(input: &OrbitInput, step: Nudge) -> Result<OrbitInput, InputError> {
    let solution = input.solve()?;
    let shape = solution.shape();
    let velocity = || {
        velocity_perifocal(solution.mu, shape, solution.elements.true_anomaly()).map_err(|error| {
            InputError {
                field: Field::Size,
                kind: ErrorKind::Physics(error),
            }
        })
    };
    match step {
        Nudge::Periapsis(fraction) => {
            drag(input, Drag::Periapsis(shape.periapsis() * (1.0 + fraction)))
        }
        Nudge::Apoapsis(fraction) => match shape.apoapsis() {
            Some(apoapsis) => drag(input, Drag::Apoapsis(apoapsis * (1.0 + fraction))),
            None => Ok(*input),
        },
        Nudge::Speed(fraction) => launch(input, velocity()?.map(|v| v * (1.0 + fraction))),
        Nudge::Turn(angle) => {
            let [x, y] = velocity()?;
            let (sin, cos) = angle.sin_cos();
            launch(input, [x * cos - y * sin, x * sin + y * cos])
        }
    }
}
