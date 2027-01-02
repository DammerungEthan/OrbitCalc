//! Reference values: Curtis, "Orbital Mechanics for Engineering Students"
//! (examples 5.2 and 8.8), the usual Earth–Moon collinear points, and figures
//! computed outside the library from the textbook formulas.

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::models::{
    CentralChoice, Example, ModelError, OrbitInput, Trip, TripError, fly, ground_track, j2_drift,
    with_j2,
};
use orbitcalc::physics::BodyId;
use orbitcalc::physics::atmosphere::{decay, density};
use orbitcalc::physics::ephemeris::{AU, Date, planet_state};
use orbitcalc::physics::lambert::lambert;
use orbitcalc::physics::three_body::{jacobi, lagrange_points, propagate};

const DAY: f64 = 86_400.0;

#[test]
fn j2_drift_of_the_classic_orbits() {
    let per_day = |input: OrbitInput| {
        let rates = j2_drift(&input, &input.solve().unwrap()).unwrap();
        [rates.raan, rates.argument].map(|r| (r * DAY).to_degrees())
    };
    // Sun-synchronous: the node turns once a year.
    let [raan, argument] = per_day(Example::SunSynchronous.input());
    assert_relative_eq!(raan, 0.985_891_727_7, max_relative = 1e-6);
    assert_relative_eq!(argument, -3.109_217_299_2, max_relative = 1e-6);
    // Molniya: the periapsis hardly moves at 63.4°.
    let [raan, argument] = per_day(Example::Molniya.input());
    assert_relative_eq!(raan, -0.147_897_954_3, max_relative = 1e-6);
    assert_relative_eq!(argument, 0.000_403_140_3, max_relative = 1e-3);
}

#[test]
fn j2_needs_a_planet_and_an_ellipse() {
    let escape = Example::Escape.input();
    assert!(j2_drift(&escape, &escape.solve().unwrap()).is_err());
    let sun = OrbitInput {
        central: CentralChoice::Body(BodyId::Sun),
        size_km: 1.5e8,
        ..Default::default()
    };
    assert_eq!(with_j2(&sun, 10.0), Err(ModelError::UnknownBody));
}

#[test]
fn ground_track_of_geo_stays_and_of_leo_moves_west() {
    let geo = ground_track(&Example::Geo.input(), 3.0 * DAY, 100, false).unwrap();
    for point in &geo {
        assert_abs_diff_eq!(point.longitude, geo[0].longitude, epsilon = 0.01);
        assert_abs_diff_eq!(point.latitude, 0.0, epsilon = 1e-9);
    }
    let leo = Example::Leo.input();
    let period = leo.solve().unwrap().period.unwrap();
    let track = ground_track(&leo, period, 1, false).unwrap();
    // Westwards by what the Earth turns in one period (sidereal day).
    let turned = 360.0 * period / (0.997_269_68 * DAY);
    assert_abs_diff_eq!(
        track[1].longitude - track[0].longitude,
        -turned,
        epsilon = 1e-6
    );
    assert_abs_diff_eq!(track[1].latitude, track[0].latitude, epsilon = 1e-9);
}

#[test]
fn density_and_decay() {
    assert_relative_eq!(density(400e3), 3.725e-12, max_relative = 1e-12);
    assert_relative_eq!(density(0.0), 1.225, max_relative = 1e-12);
    let earth = BodyId::Earth.data();
    // Cd = 2.2, 1 m², 100 kg, from a 400 km circle.
    let found = decay(earth.mu, earth.radius, 0.022, earth.radius + 400e3, 0.0).unwrap();
    assert_relative_eq!(
        found.reentry.unwrap() / DAY,
        140.661_791,
        max_relative = 0.02
    );
    // An ellipse loses its apoapsis first.
    let a = earth.radius + 900e3;
    let found = decay(earth.mu, earth.radius, 0.022, a, 600e3 / a).unwrap();
    let (first, later) = (found.samples[0], found.samples[found.samples.len() / 2]);
    assert!(first.apoapsis - later.apoapsis > 10.0 * (first.periapsis - later.periapsis));
    // Far up it outlasts the model.
    let high = decay(earth.mu, earth.radius, 0.022, earth.radius + 2000e3, 0.0).unwrap();
    assert_eq!(high.reentry, None);
}

#[test]
fn earth_moon_lagrange_points() {
    let mu = 0.012_150_585;
    let points = lagrange_points(mu).unwrap();
    assert_abs_diff_eq!(points[0][0], 0.836_915_129, epsilon = 1e-8);
    assert_abs_diff_eq!(points[1][0], 1.155_682_163, epsilon = 1e-8);
    assert_abs_diff_eq!(points[2][0], -1.005_062_646, epsilon = 1e-8);
    assert_abs_diff_eq!(points[3][1], 0.866_025_404, epsilon = 1e-8);
    // At rest on L4 it stays; nearby it keeps its Jacobi constant.
    let [x, y] = points[3];
    let still = propagate(mu, [x, y, 0.0, 0.0], 20.0).unwrap();
    let end = still.last().unwrap();
    assert!((end[0] - x).hypot(end[1] - y) < 1e-6);
    let path = propagate(mu, [x + 0.02, y, 0.0, 0.0], 30.0).unwrap();
    assert_relative_eq!(
        jacobi(mu, *path.last().unwrap()),
        jacobi(mu, path[0]),
        max_relative = 1e-7
    );
    assert!(lagrange_points(0.7).is_err());
}

#[test]
fn lambert_textbook_example() {
    let km = |v: [f64; 3]| v.map(|x| x * 1e3);
    let arc = lambert(
        398_600e9,
        km([5000.0, 10_000.0, 2100.0]),
        km([-14_600.0, 2500.0, 7000.0]),
        3600.0,
    )
    .unwrap();
    for (found, expected) in arc
        .departure
        .iter()
        .zip(km([-5.9925, 1.9254, 3.2456]))
        .chain(arc.arrival.iter().zip(km([-3.3125, -4.1966, -0.385_29])))
    {
        assert_abs_diff_eq!(*found, expected, epsilon = 0.1);
    }
    // Opposite positions leave the plane open.
    assert!(lambert(398_600e9, [7e6, 0.0, 0.0], [-8e6, 0.0, 0.0], 3000.0).is_err());
}

#[test]
fn planet_positions_and_a_trip_to_mars() {
    let sun = BodyId::Sun.data().mu;
    let noon = Date {
        year: 2000,
        month: 1,
        day: 1,
    }
    .julian_day()
        + 0.5;
    assert_eq!(noon, 2_451_545.0);
    for (planet, au) in [
        (
            BodyId::Earth,
            [-0.177_171_249, 0.967_214_485, -0.000_000_258],
        ),
        (
            BodyId::Mars,
            [1.390_667_748, -0.013_391_064, -0.034_461_259],
        ),
    ] {
        let state = planet_state(planet, noon, sun).unwrap();
        for i in 0..3 {
            assert_abs_diff_eq!(state.position[i] / AU, au[i], epsilon = 1e-8);
        }
    }
    let trip = Trip {
        from: BodyId::Earth,
        to: BodyId::Mars,
        departure: Date {
            year: 1996,
            month: 11,
            day: 7,
        },
        days: 309.0,
        parking_altitude: 300e3,
    };
    let flight = fly(trip).unwrap();
    assert_abs_diff_eq!(flight.departure_excess, 3165.66, epsilon = 0.5);
    assert_abs_diff_eq!(flight.arrival_excess, 2885.19, epsilon = 0.5);
    // The arc ends where Mars is.
    let end = flight.arc.last().unwrap();
    for i in 0..3 {
        assert_abs_diff_eq!(end[i] / AU, flight.to[i] / AU, epsilon = 1e-6);
    }
    assert!(flight.injection > 3500.0 && flight.injection < 3700.0);
    assert_eq!(
        fly(Trip {
            to: BodyId::Earth,
            ..trip
        }),
        Err(TripError::SamePlanet)
    );
    let wrong = Date {
        year: 2001,
        month: 2,
        day: 29,
    };
    assert_eq!(
        fly(Trip {
            departure: wrong,
            ..trip
        }),
        Err(TripError::BadDate)
    );
}
