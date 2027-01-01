//! Predictions of future positions and events.

use std::f64::consts::PI;

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::models::*;

fn solve(input: OrbitInput) -> Solution {
    input.solve().unwrap()
}

fn at_periapsis(periapsis_km: f64, e: f64) -> OrbitInput {
    OrbitInput {
        size_kind: SizeKind::Periapsis,
        size_km: periapsis_km,
        eccentricity: e,
        true_anomaly_deg: 0.0,
        ..OrbitInput::default()
    }
}

/// H. Curtis, example 3.2: rp = 9600 km, ra = 21 000 km. Three hours after
/// periapsis the true anomaly is 193.2°.
#[test]
fn matches_curtis_position_after_three_hours() {
    let e = (21_000.0 - 9_600.0) / (21_000.0 + 9_600.0);
    let s = solve(at_periapsis(9_600.0, e));
    let p = predict(&s, 3.0 * 3600.0).unwrap();
    assert_abs_diff_eq!(p.true_anomaly.to_degrees(), 193.2, epsilon = 0.05);
    assert!(!p.after_impact);
}

#[test]
fn one_period_later_is_the_same_place() {
    let s = solve(OrbitInput::default());
    let period = s.period.unwrap();
    let p = predict(&s, 3.0 * period).unwrap();
    assert_relative_eq!(p.radius, s.radius, max_relative = 1e-9);
    assert_relative_eq!(p.speed, s.speed, max_relative = 1e-9);
    assert_relative_eq!(
        p.true_anomaly,
        s.elements.true_anomaly(),
        max_relative = 1e-9
    );
    assert_eq!(predict(&s, 3.5 * period).unwrap().revolutions, Some(3.0));
}

#[test]
fn events_happen_where_and_when_they_say() {
    let s = solve(OrbitInput::default());
    let events = upcoming_events(&s);
    assert_eq!(events.len(), 4);
    assert!(events.windows(2).all(|w| w[0].after <= w[1].after));
    for event in events {
        let p = predict(&s, event.after).unwrap();
        assert_relative_eq!(p.radius, event.radius, max_relative = 1e-9);
        match event.kind {
            EventKind::Periapsis => assert_relative_eq!(p.radius, s.shape().periapsis()),
            EventKind::Apoapsis => assert_relative_eq!(p.radius, s.shape().apoapsis().unwrap()),
            EventKind::AscendingNode | EventKind::DescendingNode => {
                assert_abs_diff_eq!(p.latitude, 0.0, epsilon = 1e-9);
                let later = predict(&s, event.after + 1.0).unwrap().latitude;
                assert_eq!(later > 0.0, event.kind == EventKind::AscendingNode);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    // From periapsis, apoapsis is half a period away.
    let s = solve(at_periapsis(8_000.0, 0.3));
    let half = time_until(&s, PI).unwrap();
    assert_relative_eq!(half, s.period.unwrap() / 2.0, max_relative = 1e-9);
}

#[test]
fn finds_when_a_distance_is_reached() {
    let s = solve(at_periapsis(8_000.0, 0.3));
    let events = crossings(&s, 10_000e3);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].kind, EventKind::Climbing);
    assert_eq!(events[1].kind, EventKind::Descending);
    for e in events {
        assert_relative_eq!(
            predict(&s, e.after).unwrap().radius,
            10_000e3,
            max_relative = 1e-9
        );
    }
    assert!(crossings(&s, 7_000e3).is_empty());
    assert!(crossings(&s, 1e9).is_empty());
    assert!(crossings(&solve(at_periapsis(8_000.0, 0.0)), 8_000e3).is_empty());
}

#[test]
fn warns_about_impact_and_what_comes_after_it() {
    // Starts at apoapsis, falls into the Earth.
    let input = OrbitInput {
        true_anomaly_deg: 180.0,
        ..at_periapsis(3_000.0, 0.5)
    };
    let s = solve(input);
    let hit = impact(&s).unwrap();
    assert!(hit.after > 0.0);
    let at_hit = predict(&s, hit.after).unwrap();
    assert_abs_diff_eq!(at_hit.altitude.unwrap(), 0.0, epsilon = 1e-3);
    assert!(!predict(&s, hit.after - 1.0).unwrap().after_impact);
    assert!(predict(&s, hit.after + 1.0).unwrap().after_impact);

    // Nothing is announced for after the crash.
    let events = upcoming_events(&s);
    assert_eq!(events.last().unwrap().kind, EventKind::Impact);
    assert!(events.iter().all(|e| e.after <= hit.after));
    // The 1000 km altitude is crossed on the way down only.
    let down = crossings(&s, s.body_radius.unwrap() + 1_000e3);
    assert_eq!(down.len(), 1);
    assert_eq!(down[0].kind, EventKind::Descending);
}

#[test]
fn open_orbits_do_not_come_back() {
    let past = OrbitInput {
        true_anomaly_deg: 30.0,
        ..at_periapsis(8_000.0, 1.5)
    };
    let s = solve(past);
    assert_eq!(time_until(&s, 0.0), None);
    assert!(
        upcoming_events(&s)
            .iter()
            .all(|e| e.kind != EventKind::Periapsis)
    );
    assert_eq!(predict(&s, 100.0).unwrap().revolutions, None);
    assert!(predict(&s, f64::NAN).is_err());
}
