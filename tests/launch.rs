//! From a circular orbit of radius `r`, multiplying the speed by `k` along the
//! motion gives `e = |k² − 1|` and `a = r/(2 − k²)`, with the launch point at
//! periapsis (`k > 1`) or apoapsis (`k < 1`).

use approx::{assert_abs_diff_eq, assert_relative_eq};
use orbitcalc::models::{ErrorKind, OrbitInput, SizeKind, launch};
use orbitcalc::physics::{BodyId, OrbitError};

fn circle() -> OrbitInput {
    OrbitInput {
        size_km: 7000.0,
        eccentricity: 0.0,
        inclination_deg: 30.0,
        raan_deg: 40.0,
        argument_of_periapsis_deg: 0.0,
        true_anomaly_deg: 0.0,
        ..Default::default()
    }
}

fn speed() -> f64 {
    (BodyId::Earth.data().mu / 7e6).sqrt()
}

#[test]
fn faster_raises_the_other_side() {
    let found = launch(&circle(), [0.0, 1.1 * speed()]).unwrap();
    assert_eq!(found.size_kind, SizeKind::SemiMajorAxis);
    assert_relative_eq!(found.size_km, 8_860.759_493_670_886, max_relative = 1e-10);
    assert_abs_diff_eq!(found.eccentricity, 0.21, epsilon = 1e-12);
    assert_abs_diff_eq!(found.inclination_deg, 30.0, epsilon = 1e-9);
    assert_abs_diff_eq!(found.raan_deg, 40.0, epsilon = 1e-9);
    assert_abs_diff_eq!(found.true_anomaly_deg, 0.0, epsilon = 1e-6);
}

#[test]
fn slower_makes_the_launch_point_the_apoapsis() {
    let found = launch(&circle(), [0.0, 0.9 * speed()]).unwrap();
    assert_abs_diff_eq!(found.eccentricity, 0.19, epsilon = 1e-12);
    assert_relative_eq!(found.size_km, 7000.0 / 1.19, max_relative = 1e-10);
    assert_abs_diff_eq!(found.true_anomaly_deg, 180.0, epsilon = 1e-6);
    assert_abs_diff_eq!(found.argument_of_periapsis_deg, 180.0, epsilon = 1e-6);
}

#[test]
fn escape_speed_gives_a_parabola_sized_by_periapsis() {
    let found = launch(&circle(), [0.0, 2.0_f64.sqrt() * speed()]).unwrap();
    assert_eq!(found.eccentricity, 1.0);
    assert_eq!(found.size_kind, SizeKind::Periapsis);
    assert_relative_eq!(found.size_km, 7000.0, max_relative = 1e-10);
}

#[test]
fn reversing_the_velocity_reverses_the_plane() {
    let found = launch(&circle(), [0.0, -speed()]).unwrap();
    assert_abs_diff_eq!(found.inclination_deg, 150.0, epsilon = 1e-9);
    assert_abs_diff_eq!(found.raan_deg, 220.0, epsilon = 1e-9);
}

#[test]
fn the_same_velocity_keeps_the_orbit() {
    let input = OrbitInput::default();
    let solution = input.solve().unwrap();
    let velocity = orbitcalc::physics::orbital_velocity::velocity_perifocal(
        solution.mu,
        solution.shape(),
        solution.elements.true_anomaly(),
    )
    .unwrap();
    let found = launch(&input, velocity).unwrap();
    assert_relative_eq!(found.size_km, input.size_km, max_relative = 1e-10);
    assert_abs_diff_eq!(found.eccentricity, input.eccentricity, epsilon = 1e-12);
    assert_abs_diff_eq!(
        found.true_anomaly_deg,
        input.true_anomaly_deg,
        epsilon = 1e-9
    );
    assert_abs_diff_eq!(
        found.argument_of_periapsis_deg,
        input.argument_of_periapsis_deg,
        epsilon = 1e-9
    );
    assert_eq!(found.spacecraft_mass_kg, input.spacecraft_mass_kg);
}

#[test]
fn straight_up_has_no_orbit() {
    let error = launch(&circle(), [speed(), 0.0]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Physics(OrbitError::Rectilinear));
}

#[test]
fn keyboard_steps_keep_what_dragging_keeps() {
    use orbitcalc::models::{CentralChoice, Nudge, OrbitInput, SizeKind, nudge};
    use orbitcalc::physics::BodyId;

    let circle = OrbitInput {
        central: CentralChoice::Body(BodyId::Earth),
        size_kind: SizeKind::Periapsis,
        size_km: 7_000.0,
        eccentricity: 0.0,
        true_anomaly_deg: 0.0,
        ..Default::default()
    };
    let apsides = |input: OrbitInput| {
        let shape = input.solve().unwrap().shape();
        (shape.periapsis() / 1e3, shape.apoapsis().unwrap() / 1e3)
    };

    // 1 % faster than circular: this point stays the periapsis, and the
    // apoapsis is r·k²/(2 − k²) with k = 1.01, whatever μ.
    let (low, high) = apsides(nudge(&circle, Nudge::Speed(0.01)).unwrap());
    assert!((low - 7_000.0).abs() < 1e-6);
    assert!((high - 7_000.0 * 1.0201 / 0.9799).abs() < 1e-6);

    // Raising the apoapsis 10 % leaves the periapsis.
    let (low, high) = apsides(nudge(&circle, Nudge::Apoapsis(0.1)).unwrap());
    assert!((low - 7_000.0).abs() < 1e-6 && (high - 7_700.0).abs() < 1e-6);

    // Lowering the periapsis 10 % leaves the apoapsis.
    let (low, high) = apsides(nudge(&circle, Nudge::Periapsis(-0.1)).unwrap());
    assert!((low - 6_300.0).abs() < 1e-6 && (high - 7_000.0).abs() < 1e-6);

    // Turning the velocity keeps the energy, so the semi-major axis, and the
    // eccentricity of a circle's turned velocity is the sine of the angle.
    let turned = nudge(&circle, Nudge::Turn(10_f64.to_radians())).unwrap();
    let shape = turned.solve().unwrap().shape();
    assert!((shape.semi_major_axis().unwrap() / 1e3 - 7_000.0).abs() < 1e-6);
    assert!((shape.eccentricity() - 10_f64.to_radians().sin()).abs() < 1e-9);

    // An open orbit has no apoapsis: nothing changes.
    let open = OrbitInput {
        eccentricity: 1.5,
        ..circle
    };
    assert_eq!(nudge(&open, Nudge::Apoapsis(0.1)).unwrap(), open);
}
