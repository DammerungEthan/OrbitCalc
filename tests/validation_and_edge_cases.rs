//! Input validation, singular cases and numerical round trips.

use std::f64::consts::{PI, TAU};

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::physics::anomalies::*;
use orbitcalc::physics::celestial_bodies::mu_from_mass;
use orbitcalc::physics::orbital_period::*;
use orbitcalc::physics::orbital_velocity::*;
use orbitcalc::physics::{KeplerianElements, OrbitError, OrbitShape, Singularity};

const MU: f64 = 398_600.435_507e9;

#[test]
fn rejects_invalid_shapes() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(OrbitShape::from_semi_major_axis(bad, 0.1).is_err());
        assert!(OrbitShape::from_semi_major_axis(7e6, bad).is_err());
        assert!(OrbitShape::from_periapsis(bad, 0.1).is_err());
        assert!(OrbitShape::from_apsides(7e6, bad).is_err());
    }
    for (a, e) in [(0.0, 0.1), (-7e6, 0.1), (7e6, 1.5), (0.0, 1.5)] {
        assert!(matches!(
            OrbitShape::from_semi_major_axis(a, e),
            Err(OrbitError::SemiMajorAxisSign { .. })
        ));
    }
    assert_eq!(
        OrbitShape::from_semi_major_axis(7e6, 1.0),
        Err(OrbitError::ParabolaNeedsPeriapsis)
    );
    assert!(matches!(
        OrbitShape::from_periapsis(7e6, -0.1),
        Err(OrbitError::NegativeEccentricity(_))
    ));
    for e in [1.0 - 1e-10, 1.0 + 1e-10] {
        assert_eq!(
            OrbitShape::from_periapsis(7e6, e),
            Err(OrbitError::NearParabolic(e))
        );
    }
    assert!(OrbitShape::from_periapsis(0.0, 0.5).is_err());
    assert!(OrbitShape::from_periapsis(f64::MAX, 1.5).is_err());
    assert!(OrbitShape::from_apsides(8e6, 7e6).is_err());
}

#[test]
fn rejects_invalid_gravity_mass_and_radius() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(circular_velocity(bad, 7e6).is_err());
        assert!(circular_velocity(MU, bad).is_err());
        assert!(escape_velocity(MU, bad).is_err());
        assert!(mu_from_mass(bad).is_err());
    }
    // r beyond 2a cannot be reached on that ellipse.
    assert!(vis_viva(MU, 3e7, Some(1e7)).is_err());
    assert_relative_eq!(
        mu_from_mass(1e24).unwrap(),
        6.674_30e13,
        max_relative = 1e-15
    );
}

#[test]
fn validates_elements() {
    let shape = OrbitShape::from_semi_major_axis(7e6, 0.1).unwrap();
    assert!(KeplerianElements::new(shape, -0.1, 0.0, 0.0, 0.0).is_err());
    assert!(KeplerianElements::new(shape, PI + 0.1, 0.0, 0.0, 0.0).is_err());
    assert!(KeplerianElements::new(shape, 0.5, f64::NAN, 0.0, 0.0).is_err());
    let el = KeplerianElements::new(shape, 0.5, -1.0, TAU + 1.0, -0.5).unwrap();
    assert_relative_eq!(el.raan(), TAU - 1.0);
    assert_relative_eq!(el.argument_of_periapsis(), 1.0);
    assert_relative_eq!(el.true_anomaly(), TAU - 0.5);
    assert!(el.singularities().is_empty());
}

#[test]
fn reports_singular_combinations() {
    let circle = OrbitShape::from_semi_major_axis(7e6, 0.0).unwrap();
    for i in [0.0, PI] {
        let el = KeplerianElements::new(circle, i, 0.0, 0.0, 0.0).unwrap();
        assert_eq!(
            el.singularities(),
            [
                Singularity::PeriapsisUndefined,
                Singularity::AscendingNodeUndefined
            ]
        );
    }
}

#[test]
fn open_orbits_reject_anomalies_beyond_asymptote() {
    let hyperbola = OrbitShape::from_periapsis(7e6, 1.5).unwrap();
    let limit = hyperbola.true_anomaly_limit().unwrap();
    assert!(hyperbola.radius(limit - 1e-6).is_ok());
    assert!(hyperbola.radius(-limit + 1e-6).is_ok());
    assert!(hyperbola.radius(limit).is_err());
    assert!(hyperbola.radius(PI).is_err());
    let parabola = OrbitShape::from_periapsis(7e6, 1.0).unwrap();
    assert!(parabola.radius(PI).is_err());
}

#[test]
fn kepler_solvers_invert_their_equations() {
    for e in [0.0, 0.1, 0.5, 0.9, 0.999, 1.0 - 1e-8] {
        for m in [0.0, 1e-300, 1e-20, 1e-9, 0.01, 1.0, 3.0, PI, -2.0] {
            let ecc = solve_kepler_elliptic(m, e).unwrap();
            assert_abs_diff_eq!(mean_from_eccentric(ecc, e), m, epsilon = 1e-13);
        }
    }
    for e in [1.0 + 1e-8, 1.001, 1.5, 10.0, 1e3] {
        for m in [0.0, 1e-300, 1e-20, 1e-9, 0.5, 10.0, 1e6, -3.0] {
            let h = solve_kepler_hyperbolic(m, e).unwrap();
            let back = mean_from_hyperbolic(h, e);
            assert_abs_diff_eq!(back, m, epsilon = 1e-12 * m.abs().max(1.0));
        }
    }
}

#[test]
fn time_and_true_anomaly_round_trip() {
    for e in [0.0, 0.3, 0.9, 0.99999, 1.0, 1.00001, 2.5] {
        let shape = OrbitShape::from_periapsis(7e6, e).unwrap();
        for nu in [-1.5_f64, -0.2, 0.0, 0.001, 1.0, 1.9] {
            let t = time_since_periapsis(MU, shape, nu).unwrap();
            let back = true_anomaly_at(MU, shape, t).unwrap();
            // A time stored as f64 has finite resolution. On very eccentric
            // ellipses, ν < 0 is a time just short of a very long period, so
            // allow for the angle swept in one rounding step of `t`.
            let [_, vy] = velocity_perifocal(MU, shape, 0.0).unwrap();
            let periapsis_rate = vy / shape.periapsis();
            let epsilon = 1e-9 + 2.0 * periapsis_rate * t.abs() * f64::EPSILON;
            let expected = shape.normalize_true_anomaly(nu).unwrap();
            assert_abs_diff_eq!(back, expected, epsilon = epsilon);
        }
    }
}

#[test]
fn near_parabolic_times_approach_the_parabola() {
    let at = |e| {
        let shape = OrbitShape::from_periapsis(7e6, e).unwrap();
        time_since_periapsis(MU, shape, 1.0).unwrap()
    };
    assert_relative_eq!(at(1.0 - 2e-8), at(1.0), max_relative = 1e-6);
    assert_relative_eq!(at(1.0 + 2e-8), at(1.0), max_relative = 1e-6);
}
