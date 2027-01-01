//! Orbit files and example orbits. Expected figures were computed outside the
//! library, from μ = 398600.435507 km³/s² and R = 6378.1366 km.

use approx::assert_relative_eq;
use orbitcalc::i18n::{Lang, spanish};
use orbitcalc::models::*;
use orbitcalc::physics::BodyId;

#[test]
fn an_orbit_survives_export_and_import_exactly() {
    for central in [
        CentralChoice::Body(BodyId::Mars),
        CentralChoice::CustomMu(1234.5),
        CentralChoice::CustomMass(5.97e24),
    ] {
        let input = OrbitInput {
            central,
            size_kind: SizeKind::Periapsis,
            size_km: 7_000.123_456_789,
            eccentricity: 0.1 + 0.2,
            ..OrbitInput::default()
        };
        let text = export_orbit(&input).unwrap();
        assert_eq!(import_orbit(&text), Ok(input));
    }
}

#[test]
fn bad_files_give_a_clear_error() {
    let good = export_orbit(&OrbitInput::default()).unwrap();
    assert!(matches!(
        import_orbit("hello"),
        Err(FileError::Malformed { line: 1 })
    ));
    assert!(matches!(
        import_orbit("{}"),
        Err(FileError::Malformed { .. })
    ));
    let unknown = good.replace("\"size_km\"", "\"size_miles\"");
    assert!(matches!(
        import_orbit(&unknown),
        Err(FileError::Malformed { .. })
    ));
    let newer = good.replace("\"orbitcalc\": 1", "\"orbitcalc\": 2");
    assert_eq!(import_orbit(&newer), Err(FileError::Version(2)));
    let negative = good.replace("\"eccentricity\": 0.3", "\"eccentricity\": -1.0");
    let error = import_orbit(&negative).unwrap_err();
    assert!(matches!(error, FileError::Orbit(e) if e.field == Field::Eccentricity));
    assert!(error.message(Lang::En).contains("valid orbit"));
    assert!(error.message(Lang::Es).contains("órbita válida"));
}

#[test]
fn an_invalid_orbit_is_not_exported() {
    let input = OrbitInput {
        size_km: f64::NAN,
        ..OrbitInput::default()
    };
    assert!(matches!(export_orbit(&input), Err(FileError::Orbit(_))));
}

#[test]
fn examples_have_their_known_figures() {
    // (example, period s, periapsis altitude km, apoapsis altitude km)
    let closed = [
        (Example::Leo, 5_553.623_8, 400.0, 400.0),
        // One sidereal day.
        (Example::Geo, 86_164.092, 35_786.033, 35_786.033),
        // Half a sidereal day.
        (Example::Molniya, 43_082.137, 527.931_4, 39_839.395),
        (Example::SunSynchronous, 5_926.378_6, 700.0, 700.0),
    ];
    let radius = BodyId::Earth.data().radius;
    for (example, period, low, high) in closed {
        let s = example.input().solve().unwrap();
        assert_relative_eq!(s.period.unwrap(), period, max_relative = 1e-6);
        let altitude = |r: f64| (r - radius) / 1e3;
        assert_relative_eq!(altitude(s.shape().periapsis()), low, max_relative = 1e-6);
        assert_relative_eq!(
            altitude(s.shape().apoapsis().unwrap()),
            high,
            max_relative = 1e-6
        );
    }
    let escape = Example::Escape.input().solve().unwrap();
    assert_eq!(escape.period, None);
    assert_relative_eq!(escape.speed, 11_459.154_5, max_relative = 1e-7);
}

#[test]
fn every_example_name_is_translated() {
    for example in Example::ALL {
        assert!(spanish(example.name()).is_some(), "{}", example.name());
        assert!(!example.input().solve().unwrap().hits_surface());
    }
}
