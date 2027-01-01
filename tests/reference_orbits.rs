//! Reference scenarios. Expected values were computed separately from the
//! library, with 50-digit arithmetic from the textbook formulas, or are taken
//! from worked examples in H. Curtis, "Orbital Mechanics for Engineering
//! Students" (examples 3.1 and 3.2).

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::physics::celestial_bodies::BODIES;
use orbitcalc::physics::orbital_energy::*;
use orbitcalc::physics::orbital_period::*;
use orbitcalc::physics::orbital_velocity::*;
use orbitcalc::physics::{BodyId, ConicKind, OrbitShape};

const TOL: f64 = 1e-12;

fn earth() -> f64 {
    BodyId::Earth.data().mu
}

#[test]
fn low_earth_circular_orbit() {
    let r = BodyId::Earth.data().radius + 400e3;
    let shape = OrbitShape::from_semi_major_axis(r, 0.0).unwrap();
    assert_eq!(shape.kind(), ConicKind::Circular);
    assert_relative_eq!(shape.periapsis(), 6_778_136.6, max_relative = TOL);
    assert_relative_eq!(shape.apoapsis().unwrap(), r, max_relative = TOL);
    assert_relative_eq!(shape.semi_minor_axis().unwrap(), r, max_relative = TOL);
    let v = circular_velocity(earth(), r).unwrap();
    assert_relative_eq!(v, 7_668.558_341_145_794, max_relative = TOL);
    assert_relative_eq!(
        speed_at(earth(), shape, 2.0).unwrap(),
        v,
        max_relative = TOL
    );
    assert_relative_eq!(
        vis_viva(earth(), r, Some(r)).unwrap(),
        v,
        max_relative = TOL
    );
    assert_relative_eq!(
        period(earth(), shape).unwrap(),
        5_553.623_823_485_562,
        max_relative = TOL
    );
    assert_relative_eq!(
        specific_energy(earth(), shape).unwrap(),
        -29_403_393.515_778_36,
        max_relative = TOL
    );
}

#[test]
fn geostationary_orbit() {
    let shape = OrbitShape::from_semi_major_axis(42_164_169.402_193_81, 0.0).unwrap();
    // One sidereal day.
    assert_relative_eq!(
        period(earth(), shape).unwrap(),
        86_164.090_5,
        max_relative = TOL
    );
    assert_relative_eq!(
        speed_at(earth(), shape, 0.0).unwrap(),
        3_074.660_083_335_938,
        max_relative = TOL
    );
}

#[test]
fn elliptic_orbit_from_apsides() {
    let shape = OrbitShape::from_apsides(7_000e3, 42_000e3).unwrap();
    let mu = earth();
    assert_relative_eq!(shape.periapsis(), 7_000e3, max_relative = TOL);
    assert_relative_eq!(shape.apoapsis().unwrap(), 42_000e3, max_relative = TOL);
    assert_relative_eq!(
        shape.semi_major_axis().unwrap(),
        24_500e3,
        max_relative = TOL
    );
    assert_relative_eq!(shape.eccentricity(), 5.0 / 7.0, max_relative = TOL);
    assert_relative_eq!(
        speed_at(mu, shape, 0.0).unwrap(),
        9_880.102_893_461_573,
        max_relative = TOL
    );
    assert_relative_eq!(
        speed_at(mu, shape, std::f64::consts::PI).unwrap(),
        1_646.683_815_576_929,
        max_relative = TOL
    );
    assert_relative_eq!(
        period(mu, shape).unwrap(),
        38_164.546_881_098_18,
        max_relative = TOL
    );
    assert_relative_eq!(
        specific_angular_momentum(mu, shape).unwrap(),
        69_160_720_254.231_02,
        max_relative = TOL
    );
    assert_relative_eq!(
        angular_momentum(mu, shape, 500.0).unwrap(),
        500.0 * 69_160_720_254.231_02,
        max_relative = TOL
    );
}

#[test]
fn curtis_examples_time_of_flight() {
    let mu = 398_600e9; // value used by the book
    let shape = OrbitShape::from_apsides(9_600e3, 21_000e3).unwrap();
    assert_abs_diff_eq!(period(mu, shape).unwrap(), 18_834.0, epsilon = 1.0);
    let t = time_since_periapsis(mu, shape, 120_f64.to_radians()).unwrap();
    assert_abs_diff_eq!(t, 4_077.0, epsilon = 1.0);
    let nu = true_anomaly_at(mu, shape, 3.0 * 3600.0).unwrap();
    assert_abs_diff_eq!(nu.to_degrees(), 193.2, epsilon = 0.05);
}

#[test]
fn escape_velocity_from_earth_surface() {
    let v = escape_velocity(earth(), BodyId::Earth.data().radius).unwrap();
    assert_relative_eq!(v, 11_179.875_677_665_64, max_relative = TOL);
}

#[test]
fn hyperbolic_trajectory() {
    let mu = earth();
    let shape = OrbitShape::from_periapsis(7_000e3, 1.5).unwrap();
    assert_eq!(shape.kind(), ConicKind::Hyperbolic);
    let a = shape.semi_major_axis().unwrap();
    assert_relative_eq!(a, -14_000e3, max_relative = TOL);
    assert_eq!(shape.apoapsis(), None);
    assert!(period(mu, shape).is_err());
    assert_relative_eq!(
        speed_at(mu, shape, 0.0).unwrap(),
        11_931.357_776_689,
        max_relative = TOL
    );
    assert_relative_eq!(
        vis_viva(mu, 7_000e3, Some(a)).unwrap(),
        11_931.357_776_689,
        max_relative = TOL
    );
    assert_relative_eq!(
        specific_energy(mu, shape).unwrap(),
        14_235_729.839_535_72,
        max_relative = TOL
    );
    // Far away the speed approaches v∞ = √(−μ/a).
    assert_relative_eq!(
        vis_viva(mu, 1e18, Some(a)).unwrap(),
        5_335.865_410_509_473,
        max_relative = 1e-9
    );
}

#[test]
fn parabolic_trajectory() {
    let mu = earth();
    let shape = OrbitShape::from_periapsis(7_000e3, 1.0).unwrap();
    assert_eq!(shape.kind(), ConicKind::Parabolic);
    assert_eq!(shape.semi_major_axis(), None);
    assert_eq!(specific_energy(mu, shape).unwrap(), 0.0);
    assert_relative_eq!(
        speed_at(mu, shape, 1.0).unwrap(),
        escape_velocity(mu, shape.radius(1.0).unwrap()).unwrap(),
        max_relative = TOL
    );
    // Barker: at ν = 90°, t = (2/3)·√(p³/μ).
    let p = shape.semi_latus_rectum();
    let t = time_since_periapsis(mu, shape, std::f64::consts::FRAC_PI_2).unwrap();
    assert_relative_eq!(t, 2.0 / 3.0 * (p.powi(3) / mu).sqrt(), max_relative = TOL);
}

#[test]
fn other_central_bodies() {
    let au = 149_597_870_700.0;
    let year = OrbitShape::from_semi_major_axis(au, 0.0).unwrap();
    let days = period(BodyId::Sun.data().mu, year).unwrap() / 86_400.0;
    assert_relative_eq!(days, 365.256_898_327_236_4, max_relative = TOL);
    let v = circular_velocity(BodyId::Mars.data().mu, 3_796_190.0).unwrap();
    assert_relative_eq!(v, 3_358.859_369_251_781, max_relative = TOL);
}

#[test]
fn body_table_is_consistent() {
    assert_eq!(BODIES.len(), 10);
    for body in &BODIES {
        assert_eq!(body.id.data(), body, "table order must match BodyId");
        assert!(body.mu > 0.0 && body.radius > 0.0 && body.mass() > 0.0);
    }
    assert_relative_eq!(
        BodyId::Earth.data().mass(),
        5.972_17e24,
        max_relative = 1e-4
    );
    assert_relative_eq!(
        BodyId::Jupiter.data().mass(),
        1_898.125e24,
        max_relative = 1e-4
    );
}
