//! Differences against a pinned orbit and the rules that explain them. Factors
//! were computed outside the library.

use approx::assert_relative_eq;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{CentralChoice, OrbitInput, Reason, SizeKind, Solution, compare, explain};
use orbitcalc::physics::BodyId;

fn solve(change: impl FnOnce(&mut OrbitInput)) -> Solution {
    let mut input = OrbitInput::default();
    change(&mut input);
    input.solve().unwrap()
}

/// a = 12 000 km, e = 0.3 around the Earth.
fn pinned() -> Solution {
    solve(|_| {})
}

/// Each reason has a sentence in both languages, holding the given pieces.
fn says(reason: Reason, english: &[&str], spanish: &[&str]) {
    for (lang, pieces) in [(Lang::En, english), (Lang::Es, spanish)] {
        let text = reason.message(lang);
        for piece in pieces {
            assert!(text.contains(piece), "{piece:?} not in {text:?}");
        }
    }
}

#[test]
fn nothing_changed() {
    let reasons = explain(&pinned(), &pinned());
    assert_eq!(reasons, [Reason::Identical]);
    says(reasons[0], &["Nothing differs"], &["ninguna diferencia"]);
}

#[test]
fn doubling_the_axis() {
    let now = solve(|i| i.size_km = 24_000.0);
    let reasons = explain(&pinned(), &now);
    let Reason::Period { period_factor, .. } = reasons[0] else {
        panic!("{reasons:?}");
    };
    assert_relative_eq!(period_factor, 2.828_427_124_746, max_relative = 1e-12);
    says(
        reasons[0],
        &["a is ×2.00", "×2.83"],
        &["a es ×2.00", "×2.83"],
    );
    says(
        reasons[1],
        &["rose from −16.61 to −8.30"],
        &["subió de −16.61 a −8.30"],
    );

    let delta = compare(&pinned(), &now);
    assert_relative_eq!(delta.period.unwrap(), 23_919.963_269, max_relative = 1e-6);
    assert_relative_eq!(delta.periapsis, 8_400e3, max_relative = 1e-12);
    assert_relative_eq!(delta.apoapsis.unwrap(), 15_600e3, max_relative = 1e-12);
    assert_relative_eq!(delta.specific_energy, 8.304_175_74e6, max_relative = 1e-8);
}

#[test]
fn another_central_body() {
    let mars = solve(|i| i.central = CentralChoice::Body(BodyId::Mars));
    let reasons = explain(&pinned(), &mars);
    assert!(matches!(
        reasons[0],
        Reason::Period {
            axis_factor: 1.0,
            ..
        }
    ));
    says(reasons[0], &["μ is ×0.11", "1 / 0.11^0.5"], &["μ es ×0.11"]);

    let open = |i: &mut OrbitInput| {
        i.size_kind = SizeKind::Periapsis;
        i.size_km = 7_000.0;
        i.eccentricity = 2.0;
    };
    let heavy = solve(|i| {
        open(i);
        i.central = CentralChoice::CustomMu(4.0 * 398_600.435_507);
    });
    let reasons = explain(&solve(open), &heavy);
    says(
        reasons[0],
        &["μ is ×4.00", "×2.00"],
        &["μ es ×4.00", "×2.00"],
    );
}

#[test]
fn eccentricity_with_the_axis_or_the_periapsis_held() {
    let reasons = explain(&pinned(), &solve(|i| i.eccentricity = 0.6));
    assert_eq!(reasons, [Reason::SameAxis { raised: true }]);
    says(
        reasons[0],
        &["lowers the periapsis"],
        &["el periapsis a(1−e) baja"],
    );
    let lower = explain(&pinned(), &solve(|i| i.eccentricity = 0.1));
    says(lower[0], &["smaller e"], &["Al bajar e"]);

    let by_periapsis = |e: f64| {
        solve(|i| {
            i.size_kind = SizeKind::Periapsis;
            i.size_km = 8_400.0;
            i.eccentricity = e;
        })
    };
    let reasons = explain(&by_periapsis(0.3), &by_periapsis(0.6));
    assert_eq!(reasons[0], Reason::PeriapsisHeld { raised: true });
    assert!(matches!(reasons[1], Reason::Period { .. }));
    says(reasons[0], &["stretches"], &["se estira"]);
    let back = explain(&by_periapsis(0.6), &by_periapsis(0.3));
    says(back[0], &["draws in"], &["se acerca"]);
}

#[test]
fn opening_and_closing() {
    let escape = solve(|i| {
        i.size_kind = SizeKind::Periapsis;
        i.size_km = 8_400.0;
        i.eccentricity = 1.0;
    });
    let reasons = explain(&pinned(), &escape);
    assert_eq!(reasons[0], Reason::Opened { eccentricity: 1.0 });
    says(reasons[0], &["orbit is open"], &["órbita es abierta"]);
    assert!(compare(&pinned(), &escape).period.is_none());

    let reasons = explain(&escape, &pinned());
    says(reasons[0], &["bound"], &["ligada"]);
    says(
        *reasons.last().unwrap(),
        &["fell from 0 to"],
        &["bajó de 0 a"],
    );
}

#[test]
fn orientation_and_position() {
    let tilted = solve(|i| i.inclination_deg = 58.5);
    let reasons = explain(&pinned(), &tilted);
    assert_eq!(reasons, [Reason::OnlyOrientation]);
    says(reasons[0], &["Only the orientation"], &["Solo cambió"]);
    let delta = compare(&pinned(), &tilted);
    assert_relative_eq!(delta.plane_angle.to_degrees(), 30.0, max_relative = 1e-9);

    let both = solve(|i| {
        i.inclination_deg = 58.5;
        i.size_km = 24_000.0;
    });
    let reasons = explain(&pinned(), &both);
    assert_eq!(*reasons.last().unwrap(), Reason::AlsoOrientation);
    says(
        Reason::AlsoOrientation,
        &["changed too"],
        &["También cambió"],
    );

    // From ν = 0 to ν = 180°: r goes from a(1−e) to a(1+e).
    let low = solve(|i| i.true_anomaly_deg = 0.0);
    let high = solve(|i| i.true_anomaly_deg = 180.0);
    let reasons = explain(&low, &high);
    assert_eq!(reasons.len(), 1);
    says(
        reasons[0],
        &["r is ×1.86", "×0.54"],
        &["r es ×1.86", "×0.54"],
    );
}
