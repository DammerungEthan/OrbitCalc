//! Exercise answers and challenge solutions were computed outside the library,
//! from the textbook formulas with the Earth's μ and radius.

use approx::assert_relative_eq;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{
    Burn, BurnAt, CentralChoice, Challenge, CodeError, Example, OrbitInput, SizeKind, calculations,
    exercise, figure_svg, orbit_code, read_code, report_markdown,
};

#[test]
fn a_seed_always_gives_the_same_exercise() {
    let expected = [
        (1, "km/s", 9.062_512_684_704_59),
        (2, "km", 25_541.863_4),
        (3, "km/s", 7.866_046_544_568_013),
        (4, "km", 6_821.863_4),
        (6, "min", 109.421_679_806_445_34),
        (7, "km/s", 3.692_634_325_973_477),
        (9, "min", 107.262_971_613_640_52),
        (12, "km/s", 1.946_671_958_505_920_2),
    ];
    for (seed, unit, answer) in expected {
        let english = exercise(seed, Lang::En);
        let spanish = exercise(seed, Lang::Es);
        assert_eq!(english.unit, unit, "seed {seed}");
        assert_relative_eq!(english.answer, answer, max_relative = 1e-10);
        assert_eq!(english, exercise(seed, Lang::En));
        assert_eq!(english.answer, spanish.answer);
        assert_eq!(english.key, spanish.key);
        assert_ne!(english.question, spanish.question);
        assert!(english.accepts(answer * 1.004) && !english.accepts(answer * 1.01));
    }
}

fn burn(at: BurnAt, prograde: f64, normal: f64) -> Burn {
    Burn {
        at,
        prograde,
        normal,
        radial: 0.0,
    }
}

fn solution(challenge: Challenge) -> Vec<Burn> {
    match challenge {
        Challenge::Geostationary => vec![
            burn(BurnAt::Now, 2425.73, 0.0),
            burn(BurnAt::Apoapsis, 1466.82, 0.0),
        ],
        Challenge::Intercept => vec![burn(BurnAt::Now, 1677.66, 0.0)],
        Challenge::Escape => vec![burn(BurnAt::Now, 3200.2, 0.0)],
        Challenge::Equator => vec![burn(BurnAt::Now, -372.60, -1467.10)],
        Challenge::Home => vec![burn(BurnAt::Now, -196.5, 0.0)],
    }
}

#[test]
fn every_challenge_has_a_solution_and_starts_unsolved() {
    for challenge in Challenge::ALL {
        let nothing = challenge.check(&[]).unwrap();
        assert!(!nothing.goal_met, "{challenge:?}");
        let verdict = challenge.check(&solution(challenge)).unwrap();
        assert!(
            verdict.solved(),
            "{challenge:?}: {} {}",
            verdict.goal_met,
            verdict.delta_v
        );
        assert_ne!(challenge.title(Lang::En), challenge.title(Lang::Es));
        assert_ne!(
            challenge.description(Lang::En),
            challenge.description(Lang::Es)
        );
    }
}

#[test]
fn a_wasteful_solution_is_over_budget() {
    let mut burns = solution(Challenge::Escape);
    burns[0].prograde = 3400.0;
    let verdict = Challenge::Escape.check(&burns).unwrap();
    assert!(verdict.goal_met && !verdict.within_budget && !verdict.solved());
}

#[test]
fn orbit_codes_reproduce_the_orbit_exactly() {
    let odd = OrbitInput {
        central: CentralChoice::CustomMass(1.234_567_890_123e25),
        size_kind: SizeKind::Periapsis,
        size_km: 7000.0 + 1.0 / 3.0,
        eccentricity: 1.0,
        true_anomaly_deg: -12.345_678_901_234_5,
        ..Default::default()
    };
    let mut inputs = vec![OrbitInput::default(), odd];
    inputs.extend(Example::ALL.map(Example::input));
    for input in inputs {
        let code = orbit_code(&input).unwrap();
        assert!(code.len() < 160, "{code}");
        assert_eq!(read_code(&format!("  {code}\n")), Ok(input));
    }
    let code = orbit_code(&OrbitInput::default()).unwrap();
    let mistyped = code.replacen("12000", "13000", 1);
    assert_ne!(mistyped, code);
    for bad in [mistyped.as_str(), &code[..code.len() - 1], "", "hello"] {
        assert_eq!(read_code(bad), Err(CodeError::Damaged), "{bad}");
    }
}

#[test]
fn every_substitution_uses_all_its_values() {
    for input in Example::ALL
        .map(Example::input)
        .into_iter()
        .chain([OrbitInput::default()])
    {
        for group in calculations(&input.solve().unwrap()) {
            for c in group.entries {
                if let Some(line) = c.substituted(|x| x.to_string()) {
                    assert!(!line.contains(['{', '}']), "{}: {line}", c.name);
                    for value in &c.inputs {
                        assert!(
                            line.contains(&value.value.abs().to_string()),
                            "{}: {line} lacks {}",
                            c.name,
                            value.symbol
                        );
                    }
                } else {
                    assert!(c.result.is_none() || c.template.is_empty(), "{}", c.name);
                }
            }
        }
    }
}

#[test]
fn report_has_data_formulas_and_figure() {
    let input = OrbitInput::default();
    let solution = input.solve().unwrap();
    for lang in Lang::ALL {
        let text = report_markdown(&input, &solution, lang, |x| format!("{x:.3}"), "o.svg");
        for part in [
            "![",
            "](<o.svg>)",
            "12000.000 km",
            "r = p / (1 + e cos ν)",
            "OC1;Earth",
        ] {
            assert!(text.contains(part), "{part}");
        }
        let svg = figure_svg(&solution, lang);
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        assert!(svg.contains("Periapsis") && svg.contains("Apoapsis"));
        assert!(!svg.contains("NaN") && !svg.contains("inf"));
    }
    // An open orbit has no apoapsis, and still a finite drawing.
    let escape = Example::Escape.input().solve().unwrap();
    let svg = figure_svg(&escape, Lang::En);
    assert!(!svg.contains("Apoapsis") && !svg.contains("NaN"));
}
