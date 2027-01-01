//! Rotation from the orbital plane into the reference frame.

use approx::assert_abs_diff_eq;
use orbitcalc::physics::orbital_velocity::velocity_perifocal;
use orbitcalc::physics::{KeplerianElements, OrbitShape};

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// H. Curtis, "Orbital Mechanics for Engineering Students", example 4.7:
/// h = 80 000 km²/s, e = 1.4, i = 30°, Ω = 40°, ω = 60°, ν = 30°.
#[test]
fn matches_curtis_state_vector() {
    let mu = 398_600e9;
    let p = 80_000e6_f64.powi(2) / mu;
    let shape = OrbitShape::from_periapsis(p / 2.4, 1.4).unwrap();
    let deg = f64::to_radians;
    let el = KeplerianElements::new(shape, deg(30.0), deg(40.0), deg(60.0), deg(30.0)).unwrap();
    let frame = el.orientation();

    let r = frame.to_reference(shape.position_perifocal(el.true_anomaly()).unwrap());
    let v = frame.to_reference(velocity_perifocal(mu, shape, el.true_anomaly()).unwrap());
    for (got, book) in r.into_iter().zip([-4_040.0, 4_815.0, 3_629.0]) {
        assert_abs_diff_eq!(got / 1e3, book, epsilon = 1.0);
    }
    for (got, book) in v.into_iter().zip([-10.39, -4.772, 1.744]) {
        assert_abs_diff_eq!(got / 1e3, book, epsilon = 0.005);
    }
}

#[test]
fn basis_is_orthonormal_and_right_handed() {
    let shape = OrbitShape::from_periapsis(7e6, 0.2).unwrap();
    for (i, raan, argp) in [(0.0, 0.0, 0.0), (0.5, 4.0, 2.0), (3.1, 1.0, 5.0)] {
        let el = KeplerianElements::new(shape, i, raan, argp, 0.0).unwrap();
        let f = el.orientation();
        for (k, a) in [f.periapsis, f.ahead, f.normal].into_iter().enumerate() {
            for (j, b) in [f.periapsis, f.ahead, f.normal].into_iter().enumerate() {
                let expected = if k == j { 1.0 } else { 0.0 };
                assert_abs_diff_eq!(dot(a, b), expected, epsilon = 1e-12);
            }
        }
        for (got, n) in cross(f.periapsis, f.ahead).into_iter().zip(f.normal) {
            assert_abs_diff_eq!(got, n, epsilon = 1e-12);
        }
    }
}

#[test]
fn spacecraft_crosses_the_reference_plane_at_the_node_going_north() {
    let shape = OrbitShape::from_periapsis(7e6, 0.3).unwrap();
    let (raan, argp) = (1.2, 0.7);
    let el = KeplerianElements::new(shape, 0.9, raan, argp, 0.0).unwrap();
    let frame = el.orientation();
    let at = |nu: f64| frame.to_reference(shape.position_perifocal(nu).unwrap());
    let node = at(-argp);
    assert_abs_diff_eq!(node[2], 0.0, epsilon = 1e-6);
    assert_abs_diff_eq!(node[1].atan2(node[0]), raan, epsilon = 1e-12);
    assert!(at(-argp + 0.01)[2] > 0.0);
}

#[test]
fn equatorial_orbit_only_turns_by_the_sum_of_angles() {
    let shape = OrbitShape::from_periapsis(7e6, 0.3).unwrap();
    let el = KeplerianElements::new(shape, 0.0, 0.4, 0.5, 0.0).unwrap();
    let x = el.orientation().periapsis;
    assert_abs_diff_eq!(x[0], 0.9_f64.cos(), epsilon = 1e-12);
    assert_abs_diff_eq!(x[1], 0.9_f64.sin(), epsilon = 1e-12);
    assert_abs_diff_eq!(x[2], 0.0);
}
