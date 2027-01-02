//! Expected values come from Curtis, "Orbital Mechanics for Engineering
//! Students", example 4.3, and from its algorithm 4.2 evaluated outside the
//! library (which takes angles with `acos` and quadrant checks).

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::physics::state_vector::StateVector;
use orbitcalc::physics::{KeplerianElements, OrbitError, OrbitShape, Singularity};

/// The value Curtis uses, m³/s².
const MU: f64 = 398_600e9;

fn from_km(position: [f64; 3], velocity: [f64; 3]) -> Result<KeplerianElements, OrbitError> {
    KeplerianElements::from_state_vector(
        MU,
        StateVector {
            position: position.map(|x| x * 1e3),
            velocity: velocity.map(|x| x * 1e3),
        },
    )
}

/// `[p, e, i, Ω, ω, ν]`.
fn assert_elements(found: KeplerianElements, expected: [f64; 6]) {
    let shape = found.shape();
    assert_relative_eq!(shape.semi_latus_rectum(), expected[0], max_relative = 1e-10);
    assert_abs_diff_eq!(shape.eccentricity(), expected[1], epsilon = 1e-10);
    let angles = [
        found.inclination(),
        found.raan(),
        found.argument_of_periapsis(),
        found.true_anomaly(),
    ];
    for (index, (angle, expected)) in angles.into_iter().zip(&expected[2..]).enumerate() {
        // Compared around the circle, so that 2π − δ matches 0.
        let difference = (angle - expected + PI).rem_euclid(TAU) - PI;
        assert!(
            difference.abs() < 1e-9,
            "angle {index}: {angle} != {expected}"
        );
    }
}

#[test]
fn textbook_example() {
    let found = from_km([-6045.0, -3490.0, 2500.0], [-3.457, 6.618, 2.533]).unwrap();
    assert_elements(
        found,
        [
            8_530_483.818_970_708,
            0.171_212_346_284_453_5,
            2.674_703_613_784_609_4,
            4.455_464_041_223_287,
            0.350_258_200_885_464_44,
            0.496_469_871_748_930_54,
        ],
    );
}

#[test]
fn hyperbola_before_periapsis() {
    let found = from_km([7000.0, -2000.0, -3000.0], [3.0, 11.0, 4.0]).unwrap();
    assert_elements(
        found,
        [
            22_285_499.247_365_776,
            1.871_431_130_241_875_6,
            0.493_585_623_997_189_75,
            0.594_213_703_800_433_7,
            5.559_067_915_841_629,
            // 6.073… rad, given in (−π, π] for open orbits.
            6.073_041_129_258_389 - TAU,
        ],
    );
}

#[test]
fn equatorial_circular_orbit() {
    let v = (MU / 7e6).sqrt() / 1e3;
    // A quarter of a turn past +X, in both directions of travel.
    let direct = from_km([0.0, 7000.0, 0.0], [-v, 0.0, 0.0]).unwrap();
    assert_elements(direct, [7e6, 0.0, 0.0, 0.0, 0.0, FRAC_PI_2]);
    assert_eq!(
        direct.singularities(),
        [
            Singularity::PeriapsisUndefined,
            Singularity::AscendingNodeUndefined
        ]
    );
    let retrograde = from_km([0.0, -7000.0, 0.0], [-v, 0.0, 0.0]).unwrap();
    assert_elements(retrograde, [7e6, 0.0, PI, 0.0, 0.0, FRAC_PI_2]);
}

#[test]
fn parabola_at_periapsis() {
    // Escape speed at 7000 km, over the pole.
    let v = (2.0 * MU / 7e6).sqrt() / 1e3;
    let found = from_km([7000.0, 0.0, 0.0], [0.0, 0.0, v]).unwrap();
    assert_eq!(found.shape().eccentricity(), 1.0);
    assert_elements(found, [14e6, 1.0, FRAC_PI_2, 0.0, 0.0, 0.0]);
}

#[test]
fn round_trip_in_every_kind_of_orbit() {
    // Circular, elliptic, parabolic and hyperbolic; direct, polar, retrograde
    // and both equatorial planes.
    for e in [0.0, 1e-6, 0.3, 0.97, 1.0, 1.8] {
        for inclination in [0.0, 1e-6, 0.5, FRAC_PI_2, 2.8, PI] {
            for nu in [-1.9, 0.0, 0.7, 2.0] {
                let shape = OrbitShape::from_periapsis(8e6, e).unwrap();
                let start = KeplerianElements::new(shape, inclination, 4.0, 5.5, nu).unwrap();
                let state = start.state_vector(MU).unwrap();
                let found = KeplerianElements::from_state_vector(MU, state).unwrap();
                let back = found.state_vector(MU).unwrap();
                for i in 0..3 {
                    assert_abs_diff_eq!(back.position[i], state.position[i], epsilon = 0.05);
                    assert_abs_diff_eq!(back.velocity[i], state.velocity[i], epsilon = 5e-5);
                }
            }
        }
    }
}

#[test]
fn motion_through_the_centre_has_no_orbit() {
    for velocity in [[1.0, 0.0, 0.0], [-9.0, 0.0, 0.0], [0.0; 3]] {
        assert_eq!(
            from_km([7000.0, 0.0, 0.0], velocity),
            Err(OrbitError::Rectilinear)
        );
    }
    // Almost straight up, well below and above escape speed: not a parabola.
    for speed in [5.0, 20.0] {
        assert_eq!(
            from_km([7000.0, 0.0, 0.0], [speed, 1e-4, 0.0]),
            Err(OrbitError::Rectilinear)
        );
    }
    assert!(from_km([0.0; 3], [0.0, 7.0, 0.0]).is_err());
    assert!(from_km([f64::NAN, 0.0, 0.0], [0.0, 7.0, 0.0]).is_err());
}
