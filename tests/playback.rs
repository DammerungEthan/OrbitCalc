//! Animation of the spacecraft along its orbit.

use approx::assert_abs_diff_eq;
use orbitcalc::models::{OrbitInput, Playback, SizeKind};

fn at_periapsis(e: f64) -> OrbitInput {
    OrbitInput {
        size_kind: SizeKind::Periapsis,
        size_km: 8_000.0,
        eccentricity: e,
        true_anomaly_deg: 0.0,
        ..OrbitInput::default()
    }
}

fn start(input: &OrbitInput) -> Playback {
    Playback::start(input, &input.solve().unwrap()).unwrap()
}

#[test]
fn follows_keplers_laws_on_an_ellipse() {
    let mut input = at_periapsis(0.5);
    let period = input.solve().unwrap().period.unwrap();
    let mut clock = start(&input);

    assert!(clock.advance(&mut input, period / 2.0));
    assert_abs_diff_eq!(input.true_anomaly_deg, 180.0, epsilon = 1e-6);
    // A whole revolution, in many small frames, ends where it began.
    for _ in 0..1_000 {
        assert!(clock.advance(&mut input, period / 1_000.0));
    }
    assert_abs_diff_eq!(input.true_anomaly_deg, 180.0, epsilon = 1e-6);

    // Second law: the same interval sweeps more angle at periapsis.
    let mut fast = at_periapsis(0.5);
    start(&fast).advance(&mut fast, period / 100.0);
    let mut slow = OrbitInput {
        true_anomaly_deg: 180.0,
        ..at_periapsis(0.5)
    };
    start(&slow).advance(&mut slow, period / 100.0);
    assert!(fast.true_anomaly_deg > 5.0 * (slow.true_anomaly_deg - 180.0));
}

#[test]
fn open_orbits_stop_and_can_be_replayed() {
    for e in [1.0, 1.6] {
        let mut input = at_periapsis(e);
        let mut clock = start(&input);
        assert!(!clock.advance(&mut input, 1e12), "should reach the end");
        let end = input.solve().unwrap();
        assert_abs_diff_eq!(end.radius / 8_000e3, 20.0, epsilon = 1e-6);
        // Playing again starts from the incoming side.
        let mut replay = start(&input);
        assert!(replay.advance(&mut input, 1.0));
        assert!(input.true_anomaly_deg < 0.0);
    }
}

#[test]
fn carries_on_from_an_edit_made_while_playing() {
    let mut input = at_periapsis(0.0);
    let period = input.solve().unwrap().period.unwrap();
    let mut clock = start(&input);
    clock.advance(&mut input, period / 4.0);
    input.true_anomaly_deg = 10.0;
    clock.advance(&mut input, period / 4.0);
    assert_abs_diff_eq!(input.true_anomaly_deg, 100.0, epsilon = 1e-6);
    // An invalid edit stops the animation.
    input.eccentricity = -1.0;
    assert!(!clock.advance(&mut input, 1.0));
}
