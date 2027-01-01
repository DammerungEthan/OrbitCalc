//! The application model: display units in, SI results and messages out.

use approx::assert_relative_eq;
use orbitcalc::i18n::{Lang, spanish};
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
        assert_eq!(error.field, field, "{:?}", error.kind);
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

/// Recomputes a result from nothing but the "values used" shown with it.
fn from_listed_inputs(c: &Calculation) -> Option<f64> {
    let get = |symbol: &str| {
        c.inputs
            .iter()
            .find(|q| q.symbol == symbol)
            .map(|q| q.value)
    };
    let (mu, r, a, e, p, nu) = (get("μ"), get("r"), get("a"), get("e"), get("p"), get("ν"));
    let cos_nu = || nu.map(|nu| nu.to_radians().cos());
    Some(match c.formula {
        "p = a(1 − e²)" => a? * (1.0 - e? * e?),
        "p = rp(1 + e)" => get("rp")? * (1.0 + e?),
        "a = p / (1 − e²)" => p? / (1.0 - e? * e?),
        "b = p / √|1 − e²|" => p? / (1.0 - e? * e?).abs().sqrt(),
        "rp = p / (1 + e)" => p? / (1.0 + e?),
        "ra = p / (1 − e)" => p? / (1.0 - e?),
        "r = p / (1 + e cos ν)" => p? / (1.0 + e? * cos_nu()?),
        "v² = μ(2/r − 1/a)" => (mu? * (2.0 / r? - 1.0 / a?)).sqrt(),
        "vc = √(μ/r)" => (mu? / r?).sqrt(),
        "vesc = √(2μ/r)" => (2.0 * mu? / r?).sqrt(),
        // km³/s² over km is km²/s², which is MJ/kg.
        "ε = −μ / (2a)" => -mu? / (2.0 * a?),
        "h = √(μp)" => (mu? * p?).sqrt(),
        "E = mε" => get("m")? * get("ε")? * 1e6,
        "L = mh" => get("m")? * get("h")? * 1e6,
        "T = 2π√(a³/μ)" if a? > 0.0 => std::f64::consts::TAU * (a?.powi(3) / mu?).sqrt(),
        "t = M / n" => get("M")? / get("n")?,
        _ => return None,
    })
}

#[test]
fn listed_inputs_reproduce_each_result() {
    for (e, size_km) in [(0.3, 12_000.0), (1.0, 8_000.0), (1.6, 9_000.0)] {
        let input = OrbitInput {
            size_kind: SizeKind::Periapsis,
            size_km,
            eccentricity: e,
            ..OrbitInput::default()
        };
        let mut checked = 0;
        for group in calculations(&input.solve().unwrap()) {
            for c in &group.entries {
                if let (Some(shown), Some(again)) = (c.result, from_listed_inputs(c)) {
                    assert_relative_eq!(again, shown, max_relative = 1e-9, epsilon = 1e-9);
                    checked += 1;
                }
            }
        }
        assert!(checked >= 10, "only {checked} formulas checked for e = {e}");
    }
}

#[test]
fn only_true_angles_are_shown_in_degrees() {
    for (e, names) in [
        (1.6, ["Hyperbolic anomaly", "Mean anomaly"]),
        (1.0, ["Eccentric anomaly", "Mean anomaly"]),
    ] {
        let input = OrbitInput {
            size_kind: SizeKind::Periapsis,
            eccentricity: e,
            ..OrbitInput::default()
        };
        let groups = calculations(&input.solve().unwrap());
        for c in groups.iter().flat_map(|g| &g.entries) {
            if names.contains(&c.name) {
                assert_eq!(c.unit, "", "{} for e = {e}", c.name);
            }
        }
    }
}

#[test]
fn messages_use_display_units_and_start_with_a_capital() {
    let base = OrbitInput::default();
    let bad = [
        OrbitInput {
            size_kind: SizeKind::Periapsis,
            size_km: -1.0,
            ..base
        },
        OrbitInput {
            eccentricity: -1.0,
            ..base
        },
        OrbitInput {
            spacecraft_mass_kg: -5.0,
            ..base
        },
        OrbitInput {
            central: CentralChoice::CustomMass(0.0),
            ..base
        },
    ];
    for input in bad {
        let error = input.solve().unwrap_err();
        for lang in Lang::ALL {
            let message = error.message(lang);
            assert!(message.starts_with(char::is_uppercase), "{message}");
            assert!(!message.contains("-1000"), "metres leaked: {message}");
        }
        assert_ne!(error.message(Lang::En), error.message(Lang::Es));
    }
}

#[test]
fn every_model_name_has_a_spanish_translation() {
    for body in &orbitcalc::physics::celestial_bodies::BODIES {
        assert!(spanish(body.name).is_some(), "{}", body.name);
    }
    for (e, size_kind) in [
        (0.3, SizeKind::Periapsis),
        (1.0, SizeKind::Periapsis),
        (1.6, SizeKind::Periapsis),
    ] {
        let input = OrbitInput {
            size_kind,
            eccentricity: e,
            ..OrbitInput::default()
        };
        for group in calculations(&input.solve().unwrap()) {
            assert!(spanish(group.title).is_some(), "{}", group.title);
            for c in &group.entries {
                assert!(spanish(c.name).is_some(), "{}", c.name);
                if c.formula.contains("not defined") {
                    assert!(spanish(c.formula).is_some(), "{}", c.formula);
                }
            }
        }
    }
}

#[test]
fn language_is_chosen_from_the_locale() {
    assert_eq!(Lang::from_locale("es_PE.UTF-8"), Some(Lang::Es));
    assert_eq!(Lang::from_locale("en_US"), Some(Lang::En));
    assert_eq!(Lang::from_locale("fr_FR"), None);
    for lang in Lang::ALL {
        assert_eq!(Lang::from_locale(lang.code()), Some(lang));
    }
}
