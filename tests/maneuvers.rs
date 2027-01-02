//! Transfer figures are Vallado, "Fundamentals of Astrodynamics", examples 6-1
//! and 6-2, also evaluated outside the library. Circular-orbit burns follow
//! from the vis-viva equation.

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::models::{
    Burn, BurnAt, Drag, ManeuverError, OrbitInput, Plan, drag, perform, run, total_delta_v,
    transfer_burns,
};
use orbitcalc::physics::transfers::{bielliptic, hohmann};

/// Vallado's values, m³/s² and m.
const MU: f64 = 398_600.441_8e9;
const RE: f64 = 6_378_136.3;

#[test]
fn hohmann_against_a_published_example() {
    let found = hohmann(MU, RE + 191_344.11, RE + 35_781_348.57).unwrap();
    assert_relative_eq!(found.burns[0], 2_457.037_757, max_relative = 1e-8);
    assert_relative_eq!(found.burns[1], 1_478.186_700, max_relative = 1e-8);
    assert_relative_eq!(found.total(), 3_935.224, max_relative = 1e-6);
    assert_relative_eq!(found.time, 18_924.167_166, max_relative = 1e-9);
}

#[test]
fn bielliptic_against_a_published_example() {
    let found = bielliptic(MU, RE + 191_344.11, RE + 376_310_000.0, RE + 503_873_000.0).unwrap();
    assert_relative_eq!(found.total(), 3_904.057, max_relative = 1e-6);
    assert!(found.burns[2] < 0.0);
    assert_relative_eq!(found.time, 2_138_112.000_489, max_relative = 1e-9);
    assert!(bielliptic(MU, 7e6, 9e6, 8e6).is_err());
}

fn circle(size_km: f64) -> OrbitInput {
    OrbitInput {
        size_km,
        eccentricity: 0.0,
        inclination_deg: 28.5,
        true_anomaly_deg: 10.0,
        argument_of_periapsis_deg: 0.0,
        ..Default::default()
    }
}

#[test]
fn flying_a_transfer_ends_on_the_target_circle() {
    let mu = orbitcalc::physics::BodyId::Earth.data().mu;
    for (from, to, far) in [
        (7000.0, 42_000.0, None),
        (42_000.0, 7000.0, None),
        (7000.0, 105_000.0, Some(210_000.0)),
        (105_000.0, 7000.0, Some(210_000.0)),
    ] {
        let transfer = match far {
            None => hohmann(mu, from * 1e3, to * 1e3),
            Some(rb) => bielliptic(mu, from * 1e3, to * 1e3, rb * 1e3),
        }
        .unwrap();
        let burns = transfer_burns(&transfer);
        let steps = run(&circle(from), &burns).unwrap();
        let last = steps.last().unwrap().after;
        assert_relative_eq!(last.size_km, to, max_relative = 1e-9);
        assert!(last.eccentricity < 1e-9);
        assert_abs_diff_eq!(last.inclination_deg, 28.5, epsilon = 1e-9);
        assert_relative_eq!(
            total_delta_v(&burns),
            transfer.total(),
            max_relative = 1e-12
        );
        let coasted: f64 = steps.iter().map(|step| step.coast).sum();
        assert_relative_eq!(coasted, transfer.time, max_relative = 1e-9);
    }
}

#[test]
fn normal_and_radial_burns() {
    // Turning the velocity of a circular orbit by 10°, at the ascending node.
    let mut start = circle(42_164.17);
    start.true_anomaly_deg = 0.0;
    let v = (orbitcalc::physics::BodyId::Earth.data().mu / 42_164_170.0).sqrt();
    let angle = 10.0_f64.to_radians();
    let burn = Burn {
        at: BurnAt::Now,
        prograde: v * (angle.cos() - 1.0),
        normal: -v * angle.sin(),
        radial: 0.0,
    };
    let after = perform(&start, burn).unwrap().after;
    assert_abs_diff_eq!(after.inclination_deg, 18.5, epsilon = 1e-9);
    assert!(after.eccentricity < 1e-9);
    // An outward kick leaves h, and so p = r, unchanged and gives e = Δv/v.
    let kick = Burn {
        at: BurnAt::Now,
        prograde: 0.0,
        normal: 0.0,
        radial: 0.1 * v,
    };
    let after = perform(&start, kick).unwrap().after;
    assert_abs_diff_eq!(after.eccentricity, 0.1, epsilon = 1e-12);
    // Moving outwards at ν = p/r − 1 = 0 means a quarter turn past periapsis.
    assert_abs_diff_eq!(after.true_anomaly_deg, 90.0, epsilon = 1e-9);
}

#[test]
fn open_orbits_do_not_come_back() {
    let mut start = circle(7000.0);
    start.size_kind = orbitcalc::models::SizeKind::Periapsis;
    start.eccentricity = 1.5;
    start.true_anomaly_deg = 30.0;
    for at in [BurnAt::Periapsis, BurnAt::Apoapsis] {
        assert_eq!(
            perform(&start, Burn::along(at, 10.0)),
            Err(ManeuverError::Unreachable)
        );
    }
    let ahead = Burn::along(BurnAt::TrueAnomaly(60.0), 10.0);
    assert!(perform(&start, ahead).unwrap().coast > 0.0);
}

#[test]
fn plan_undoes_and_redoes() {
    let mut plan = Plan::default();
    let first = vec![Burn::along(BurnAt::Now, 100.0)];
    let mut second = first.clone();
    second.push(Burn::along(BurnAt::Apoapsis, -50.0));
    plan.set(first.clone());
    plan.set(second.clone());
    assert_eq!(total_delta_v(plan.burns()), 150.0);
    plan.undo();
    assert_eq!(plan.burns(), first);
    plan.redo();
    assert_eq!(plan.burns(), second);
    plan.undo();
    plan.undo();
    assert!(plan.burns().is_empty() && !plan.can_undo());
    plan.set(second);
    assert!(!plan.can_redo());
}

#[test]
fn dragging_an_apsis_keeps_the_other() {
    let start = OrbitInput::default(); // a = 12000 km, e = 0.3
    let far = drag(&start, Drag::Apoapsis(20e6)).unwrap();
    assert_relative_eq!(far.size_km, (8400.0 + 20_000.0) / 2.0, max_relative = 1e-12);
    assert_abs_diff_eq!(far.eccentricity, 11_600.0 / 28_400.0, epsilon = 1e-12);
    let near = drag(&start, Drag::Periapsis(7e6)).unwrap();
    assert_relative_eq!(
        near.size_km,
        (7000.0 + 15_600.0) / 2.0,
        max_relative = 1e-12
    );
    assert_abs_diff_eq!(near.eccentricity, 8600.0 / 22_600.0, epsilon = 1e-12);
    assert_eq!(near.true_anomaly_deg, start.true_anomaly_deg);
    // Past the other apsis it stops at a circle.
    let stopped = drag(&start, Drag::Periapsis(99e6)).unwrap();
    assert!(stopped.eccentricity < 1e-12);
    assert_relative_eq!(stopped.size_km, 15_600.0, max_relative = 1e-12);
}

#[test]
fn dragging_the_spacecraft_and_open_orbits() {
    let start = OrbitInput::default();
    let moved = drag(&start, Drag::Spacecraft(-std::f64::consts::FRAC_PI_2)).unwrap();
    assert_abs_diff_eq!(moved.true_anomaly_deg, 270.0, epsilon = 1e-9);
    assert_eq!(moved.size_km, start.size_km);

    let escape = orbitcalc::models::Example::Escape.input();
    let moved = drag(&escape, Drag::Periapsis(9e6)).unwrap();
    assert_eq!(moved.eccentricity, 1.2);
    assert_relative_eq!(moved.size_km, 9000.0, max_relative = 1e-12);
    // Never onto or past the asymptote.
    assert!(drag(&escape, Drag::Spacecraft(3.1)).is_ok());
}
