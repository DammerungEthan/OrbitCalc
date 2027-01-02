//! Passes over a point of the ground.

use std::convert::Infallible;
use std::f64::consts::TAU;

use orbitcalc::models::{CentralChoice, OrbitInput, SizeKind, ground_passes};
use orbitcalc::physics::BodyId;
use orbitcalc::physics::ground_track::{elevation, passes};

/// Longest pass of a 1000 km circular orbit seen down to 5°, without the
/// rotation of the body: the worked geometry of Larson & Wertz, *Space Mission
/// Analysis and Design*, §5.3: T = 105.1 min, λmax = 25.55°, 14.9 min in view.
#[test]
fn overhead_pass_lasts_what_the_geometry_says() {
    let (radius, distance) = (6_378_137.0, 7_378_137.0);
    let period = 105.118_656_8 * 60.0;
    // Overhead half a period after the start.
    let seen = |t: f64| {
        let longitude = TAU * (t / period - 0.5);
        let under = [0.0, longitude];
        Ok::<_, Infallible>(elevation(under, distance, [0.0, 0.0], radius))
    };
    let found = passes(seen, period, 60.0, 5_f64.to_radians()).unwrap();
    assert_eq!(found.len(), 1);
    let pass = found[0];
    assert!(((pass.set - pass.rise) / 60.0 - 14.921_7).abs() < 1e-3);
    assert!((pass.peak - period / 2.0).abs() < 1e-2);
    assert!((pass.elevation.to_degrees() - 90.0).abs() < 1e-3);
    assert!(!pass.rises_before && !pass.sets_after);

    // A step longer than the pass still finds it.
    let coarse = passes(seen, period, 2_000.0, 5_f64.to_radians()).unwrap();
    assert_eq!(coarse.len(), 1);
    assert!((coarse[0].rise - pass.rise).abs() < 1e-3);
}

fn station() -> OrbitInput {
    OrbitInput {
        central: CentralChoice::Body(BodyId::Earth),
        size_kind: SizeKind::Periapsis,
        // 420 km above the 6 378 136.6 m radius.
        size_km: 6_798.136_6,
        eccentricity: 0.0,
        inclination_deg: 51.6,
        raan_deg: 0.0,
        argument_of_periapsis_deg: 0.0,
        true_anomaly_deg: 0.0,
        ..Default::default()
    }
}

/// One day over 40° N, 30° E, above 10°. Reference: a separate script that
/// steps the circular orbit and the turning Earth every 0.05 s.
#[test]
fn a_day_of_passes_over_a_point() {
    let expected = [
        (587.2, 967.9, 40.216),
        (6_415.7, 6_768.9, 27.557),
        (12_365.0, 12_542.3, 12.286),
        (18_210.6, 18_449.3, 14.684),
        (23_981.2, 24_372.9, 48.307),
        (29_826.0, 30_120.5, 18.961),
        (84_237.2, 84_487.2, 15.536),
    ];
    let found = ground_passes(&station(), [40.0, 30.0], 10.0, 86_400.0, false).unwrap();
    assert_eq!(found.len(), expected.len(), "{found:#?}");
    for (pass, (rise, set, highest)) in found.iter().zip(expected) {
        assert!((pass.rise - rise).abs() < 0.5, "{pass:?}");
        assert!((pass.set - set).abs() < 0.5, "{pass:?}");
        assert!((pass.elevation.to_degrees() - highest).abs() < 0.01);
    }
}

/// A geostationary satellite never sets; a point it does not see has no passes.
#[test]
fn a_still_satellite_is_one_endless_pass_or_none() {
    let geo = OrbitInput {
        size_km: 42_164.17,
        inclination_deg: 0.0,
        ..station()
    };
    let found = ground_passes(&geo, [0.0, 0.0], 10.0, 86_400.0, false).unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].rises_before && found[0].sets_after);
    let none = ground_passes(&geo, [0.0, 180.0], 10.0, 86_400.0, false).unwrap();
    assert!(none.is_empty());
}
