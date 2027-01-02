//! Changing the velocity of the spacecraft where it is.

use crate::physics::KeplerianElements;

use super::orbit::{ErrorKind, Field, InputError, OrbitInput, SizeKind, Solution};

/// The orbit that results from giving the spacecraft a new velocity, `[x, y]`
/// in m/s in the perifocal frame of its present orbit. The position, the
/// central body and the spacecraft mass stay as they are.
pub fn launch(input: &OrbitInput, velocity: [f64; 2]) -> Result<OrbitInput, InputError> {
    let solution = input.solve()?;
    let velocity = solution.elements.orientation().to_reference(velocity);
    with_velocity(input, &solution, velocity)
}

/// As [`launch`], with the velocity in the reference frame.
pub(super) fn with_velocity(
    input: &OrbitInput,
    solution: &Solution,
    velocity: [f64; 3],
) -> Result<OrbitInput, InputError> {
    let fail = |error| InputError {
        field: Field::Size,
        kind: ErrorKind::Physics(error),
    };
    let mut state = solution.elements.state_vector(solution.mu).map_err(fail)?;
    state.velocity = velocity;
    let elements = KeplerianElements::from_state_vector(solution.mu, state).map_err(fail)?;

    let shape = elements.shape();
    // A parabola can only be sized by its periapsis.
    let (size_kind, size) = match (input.size_kind, shape.semi_major_axis()) {
        (SizeKind::SemiMajorAxis, Some(a)) => (SizeKind::SemiMajorAxis, a),
        _ => (SizeKind::Periapsis, shape.periapsis()),
    };
    let launched = OrbitInput {
        size_kind,
        size_km: size / 1e3,
        eccentricity: shape.eccentricity(),
        inclination_deg: elements.inclination().to_degrees(),
        raan_deg: elements.raan().to_degrees(),
        argument_of_periapsis_deg: elements.argument_of_periapsis().to_degrees(),
        true_anomaly_deg: elements.true_anomaly().to_degrees(),
        ..*input
    };
    launched.solve()?;
    Ok(launched)
}
