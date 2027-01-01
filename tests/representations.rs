//! Hodograph and effective potential. Numbers were computed outside the library
//! for a = 12 000 km, e = 0.3 and μ = 398600.435507 km³/s².

use approx::assert_relative_eq;
use orbitcalc::physics::orbital_velocity::velocity_perifocal;
use orbitcalc::physics::representations::{effective_potential, hodograph};
use orbitcalc::physics::{BodyId, OrbitShape};

fn mu() -> f64 {
    BodyId::Earth.data().mu
}

#[test]
fn hodograph_of_a_known_ellipse() {
    let shape = OrbitShape::from_semi_major_axis(12_000e3, 0.3).unwrap();
    let circle = hodograph(mu(), shape).unwrap();
    assert_relative_eq!(circle.radius, 6_041.677_861_6, max_relative = 1e-10);
    assert_relative_eq!(circle.center_y, 1_812.503_358_5, max_relative = 1e-10);
}

#[test]
fn velocities_lie_on_the_circle_for_every_conic() {
    for e in [0.0, 0.3, 1.0, 2.5] {
        let shape = OrbitShape::from_periapsis(7_000e3, e).unwrap();
        let circle = hodograph(mu(), shape).unwrap();
        let limit = shape.true_anomaly_limit().unwrap_or(std::f64::consts::PI);
        for k in -9..=9 {
            let nu = 0.99 * limit * f64::from(k) / 9.0;
            let [x, y] = velocity_perifocal(mu(), shape, nu).unwrap();
            assert_relative_eq!(
                x.hypot(y - circle.center_y),
                circle.radius,
                max_relative = 1e-12
            );
        }
        // Where the origin lies tells the kind of conic.
        assert_eq!(circle.center_y > circle.radius, e > 1.0);
    }
}

#[test]
fn potential_meets_the_energy_at_the_apsides() {
    let shape = OrbitShape::from_semi_major_axis(12_000e3, 0.3).unwrap();
    let h = (mu() * shape.semi_latus_rectum()).sqrt();
    let energy = -16.608_351_479e6;
    for r in [8_400e3, 15_600e3] {
        assert_relative_eq!(
            effective_potential(mu(), h, r).unwrap(),
            energy,
            max_relative = 1e-9
        );
    }
    // The bottom of the valley is at r = p.
    let bottom = effective_potential(mu(), h, shape.semi_latus_rectum()).unwrap();
    assert_relative_eq!(bottom, -18.250_935_692e6, max_relative = 1e-9);
    for r in [0.99, 1.01] {
        let near = effective_potential(mu(), h, r * shape.semi_latus_rectum()).unwrap();
        assert!(near > bottom);
    }
}

#[test]
fn rejects_meaningless_input() {
    assert!(effective_potential(mu(), 1.0, 0.0).is_err());
    assert!(effective_potential(-1.0, 1.0, 1.0).is_err());
}
