//! Hodograph, effective potential and equal-time sectors. Numbers were computed outside the library
//! for a = 12 000 km, e = 0.3 and μ = 398600.435507 km³/s².

use approx::assert_relative_eq;
use orbitcalc::physics::orbital_velocity::velocity_perifocal;
use orbitcalc::physics::representations::{effective_potential, equal_times, hodograph};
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
fn equal_times_of_known_orbits() {
    let ellipse = OrbitShape::from_semi_major_axis(12_000e3, 0.3).unwrap();
    let parts = equal_times(mu(), ellipse, 12).unwrap();
    assert_relative_eq!(parts.step, 1_090.188_526_218, max_relative = 1e-10);
    // πab/12.
    assert_relative_eq!(parts.area, 3.596_266_064_571e13, max_relative = 1e-10);
    assert_eq!(parts.anomalies.len(), 13);
    for (k, nu) in [
        (1, 0.950_156_850_130),
        (3, 2.138_780_521_795),
        (6, std::f64::consts::PI),
    ] {
        assert_relative_eq!(parts.anomalies[k].abs(), nu, max_relative = 1e-10);
    }

    let hyperbola = OrbitShape::from_periapsis(7_000e3, 2.5).unwrap();
    let parts = equal_times(mu(), hyperbola, 12).unwrap();
    assert_relative_eq!(parts.start, -3_145.524_270_214, max_relative = 1e-9);
    assert_relative_eq!(parts.area, 2.590_381_447_849e13, max_relative = 1e-9);
}

#[test]
fn every_sector_has_the_same_area() {
    for e in [0.0, 0.3, 0.95, 1.0, 2.5] {
        let shape = OrbitShape::from_periapsis(7_000e3, e).unwrap();
        let parts = equal_times(mu(), shape, 12).unwrap();
        for pair in parts.anomalies.windows(2) {
            // ∫ r²/2 dν by Simpson's rule, without using h.
            let sweep = (pair[1] - pair[0]).rem_euclid(std::f64::consts::TAU);
            let n = 2_000;
            let sum: f64 = (0..=n)
                .map(|i| {
                    let weight = match i {
                        0 => 1.0,
                        i if i == n => 1.0,
                        i if i % 2 == 1 => 4.0,
                        _ => 2.0,
                    };
                    let nu = pair[0] + sweep * f64::from(i) / f64::from(n);
                    let r = shape.radius(nu).unwrap();
                    weight * 0.5 * r * r
                })
                .sum();
            let area = sum * sweep / f64::from(n) / 3.0;
            assert_relative_eq!(area, parts.area, max_relative = 1e-8);
        }
    }
}

#[test]
fn rejects_meaningless_input() {
    assert!(effective_potential(mu(), 1.0, 0.0).is_err());
    assert!(effective_potential(-1.0, 1.0, 1.0).is_err());
    let shape = OrbitShape::from_periapsis(7_000e3, 0.1).unwrap();
    assert!(equal_times(mu(), shape, 0).is_err());
}
