//! The application model: display units in, SI results and messages out.

use approx::assert_relative_eq;
use orbitcalc::models::*;
use orbitcalc::physics::BodyId;

#[test]
fn default_input_solves_in_si_units() {
    let s = OrbitInput::default().solve().unwrap();
    assert_relative_eq!(
        s.shape().semi_major_axis().unwrap(),
        12_000e3,
        max_relative = 1e-12
    );
    assert_relative_eq!(s.elements.true_anomaly(), 45_f64.to_radians());
    assert_eq!(s.body_name, "Earth");
    assert!(!s.hits_surface());
    assert_relative_eq!(s.spacecraft.total_energy, 1_000.0 * s.specific_energy);
}

#[test]
fn errors_point_at_the_offending_field() {
    let base = OrbitInput::default();
    let cases: [(OrbitInput, Field); 9] = [
        (
            OrbitInput {
                size_km: -1.0,
                ..base
            },
            Field::Size,
        ),
        (
            OrbitInput {
                size_km: f64::NAN,
                ..base
            },
            Field::Size,
        ),
        (
            OrbitInput {
                eccentricity: -0.1,
                ..base
            },
            Field::Eccentricity,
        ),
        (
            OrbitInput {
                eccentricity: 1.0,
                ..base
            },
            Field::Size,
        ),
        (
            OrbitInput {
                inclination_deg: 181.0,
                ..base
            },
            Field::Inclination,
        ),
        (
            OrbitInput {
                raan_deg: f64::INFINITY,
                ..base
            },
            Field::Raan,
        ),
        (
            OrbitInput {
                spacecraft_mass_kg: 0.0,
                ..base
            },
            Field::SpacecraftMass,
        ),
        (
            OrbitInput {
                central: CentralChoice::CustomMu(0.0),
                ..base
            },
            Field::CentralBody,
        ),
        (
            OrbitInput {
                eccentricity: 1.5,
                size_km: -20_000.0,
                true_anomaly_deg: 180.0,
                ..base
            },
            Field::TrueAnomaly,
        ),
    ];
    for (input, field) in cases {
        let error = input.solve().unwrap_err();
        assert_eq!(error.field, field, "{}", error.message);
    }
    let retrograde = OrbitInput {
        inclination_deg: 180.0,
        ..base
    };
    assert!(retrograde.solve().is_ok());
}

#[test]
fn switching_size_definition_keeps_the_orbit() {
    let mut input = OrbitInput::default();
    let before = input.solve().unwrap().shape();
    input.set_size_kind(SizeKind::Periapsis);
    assert_relative_eq!(input.size_km, 8_400.0, max_relative = 1e-12);
    let after = input.solve().unwrap().shape();
    assert_relative_eq!(
        before.semi_latus_rectum(),
        after.semi_latus_rectum(),
        max_relative = 1e-12
    );
    input.set_size_kind(SizeKind::SemiMajorAxis);
    assert_relative_eq!(input.size_km, 12_000.0, max_relative = 1e-12);
}

#[test]
fn custom_mass_and_mu_match_the_preset() {
    let earth = BodyId::Earth.data();
    for central in [
        CentralChoice::CustomMu(earth.mu / 1e9),
        CentralChoice::CustomMass(earth.mass()),
    ] {
        assert_relative_eq!(central.mu().unwrap(), earth.mu, max_relative = 1e-12);
    }
}

#[test]
fn calculations_mark_quantities_that_do_not_exist() {
    let parabola = OrbitInput {
        size_kind: SizeKind::Periapsis,
        size_km: 8_000.0,
        eccentricity: 1.0,
        ..OrbitInput::default()
    };
    let groups = calculations(&parabola.solve().unwrap());
    let missing: Vec<_> = groups
        .iter()
        .flat_map(|g| &g.entries)
        .filter(|c| c.result.is_none())
        .map(|c| c.name)
        .collect();
    assert_eq!(
        missing,
        [
            "Semi-major axis",
            "Semi-minor axis",
            "Apoapsis distance",
            "Orbital period",
            "Eccentric anomaly"
        ]
    );
}
