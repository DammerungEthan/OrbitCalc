//! Independent verification: the library against Newton's laws integrated
//! numerically, and against geometry written here from scratch. Nothing here
//! uses a library formula to judge another one.

use std::f64::consts::{PI, TAU};

use orbitcalc::models::with_j2;
use orbitcalc::models::{CentralChoice, OrbitInput, SizeKind};
use orbitcalc::models::{EventKind, crossings, predict, upcoming_events};
use orbitcalc::physics::anomalies::{solve_kepler_elliptic, solve_kepler_hyperbolic};
use orbitcalc::physics::atmosphere;
use orbitcalc::physics::ephemeris::{Date, planet_state};
use orbitcalc::physics::ground_track::{elevation, sub_point};
use orbitcalc::physics::lambert::lambert;
use orbitcalc::physics::oblateness::drift;
use orbitcalc::physics::orbital_energy::{specific_angular_momentum, specific_energy};
use orbitcalc::physics::orbital_period::{period, time_from_periapsis, true_anomaly_at};
use orbitcalc::physics::orbital_velocity::velocity_perifocal;
use orbitcalc::physics::representations::{effective_potential, equal_times, hodograph};
use orbitcalc::physics::rocket;
use orbitcalc::physics::state_vector::StateVector;
use orbitcalc::physics::three_body::{jacobi, lagrange_points, propagate};
use orbitcalc::physics::time::{Calendar, unix_to_julian_day};
use orbitcalc::physics::transfers::{bielliptic, hohmann};
use orbitcalc::physics::{BodyId, KeplerianElements, OrbitShape};

const MU: f64 = 3.986_004_418e14;

type V = [f64; 3];

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
/// Length of the difference over the length of the second.
fn off(a: V, b: V) -> f64 {
    norm(sub(a, b)) / norm(b)
}

/// Repeatable pseudo-random numbers (xorshift64*).
struct Random(u64);

impl Random {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }
    /// An eccentricity of every kind of conic.
    fn eccentricity(&mut self, case: usize) -> f64 {
        match case % 6 {
            0 => 0.0,
            1 => self.between(0.001, 0.7),
            2 => self.between(0.7, 0.97),
            3 => 1.0,
            4 => self.between(1.001, 1.5),
            _ => self.between(1.5, 5.0),
        }
    }
}

/// One step of the classical Runge-Kutta method for `r'' = acceleration(r, v)`.
fn rk4(r: V, v: V, h: f64, acceleration: &impl Fn(V, V) -> V) -> (V, V) {
    let add = |x: V, k: V, s: f64| -> V { std::array::from_fn(|i| x[i] + s * k[i]) };
    let (k1r, k1v) = (v, acceleration(r, v));
    let (r2, v2) = (add(r, k1r, h / 2.0), add(v, k1v, h / 2.0));
    let (k2r, k2v) = (v2, acceleration(r2, v2));
    let (r3, v3) = (add(r, k2r, h / 2.0), add(v, k2v, h / 2.0));
    let (k3r, k3v) = (v3, acceleration(r3, v3));
    let (r4, v4) = (add(r, k3r, h), add(v, k3v, h));
    let (k4r, k4v) = (v4, acceleration(r4, v4));
    let mix = |x: V, a: V, b: V, c: V, d: V| -> V {
        std::array::from_fn(|i| x[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]))
    };
    (mix(r, k1r, k2r, k3r, k4r), mix(v, k1v, k2v, k3v, k4v))
}

fn gravity(mu: f64) -> impl Fn(V, V) -> V {
    move |r, _| {
        let d = norm(r);
        std::array::from_fn(|i| -mu * r[i] / (d * d * d))
    }
}

/// Newton's second law for `duration` seconds (either sign), with steps that
/// shrink near the body. `each` sees every state.
fn integrate(
    mu: f64,
    mut r: V,
    mut v: V,
    duration: f64,
    mut each: impl FnMut(f64, V, V),
) -> (V, V) {
    let force = gravity(mu);
    let mut time = 0.0;
    while time != duration {
        let d = norm(r);
        let mut h = 0.002 * (d * d * d / mu).sqrt();
        h = h.min((duration - time).abs()).copysign(duration);
        (r, v) = rk4(r, v, h, &force);
        time = if (duration - time - h).abs() <= 1e-12 * duration.abs() {
            duration
        } else {
            time + h
        };
        each(time, r, v);
    }
    (r, v)
}

/// Rotation about an axis (0 = x, 2 = z).
fn turn(axis: usize, angle: f64, p: V) -> V {
    let (s, c) = angle.sin_cos();
    match axis {
        0 => [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]],
        _ => [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]],
    }
}

/// Perifocal to reference: `Rz(Ω)·Rx(i)·Rz(ω)`.
fn place(i: f64, raan: f64, argument: f64, p: V) -> V {
    turn(2, raan, turn(0, i, turn(2, argument, p)))
}

/// The state at periapsis, from the conservation of angular momentum.
fn at_periapsis(mu: f64, rp: f64, e: f64) -> (V, V) {
    ([rp, 0.0, 0.0], [0.0, (mu * (1.0 + e) / rp).sqrt(), 0.0])
}

#[test]
fn position_and_time_agree_with_newtons_laws() {
    let mut random = Random(0x1234_5678_9abc_def1);
    let mut worst = (0.0_f64, 0.0_f64, 0.0_f64);
    for case in 0..600 {
        let e = random.eccentricity(case);
        let rp = random.between(6.6e6, 5e7);
        let shape = OrbitShape::from_periapsis(rp, e).unwrap();
        // Up to a revolution and a half of the circle at periapsis distance.
        let unit = (rp * rp * rp / MU).sqrt();
        let span = match period(MU, shape) {
            Ok(t) => 1.5 * t.min(60.0 * unit),
            Err(_) => 30.0 * unit,
        };
        let t = random.between(-span, span);
        let (r0, v0) = at_periapsis(MU, rp, e);
        let (r, v) = integrate(MU, r0, v0, t, |_, _, _| ());

        let nu = true_anomaly_at(MU, shape, t).unwrap();
        let [x, y] = shape.position_perifocal(nu).unwrap();
        let [vx, vy] = velocity_perifocal(MU, shape, nu).unwrap();
        let (dr, dv) = (off([x, y, 0.0], r), off([vx, vy, 0.0], v));

        // The inverse: the time of the integrated position.
        let mut back = time_from_periapsis(MU, shape, r[1].atan2(r[0])).unwrap();
        if let Ok(whole) = period(MU, shape) {
            back += ((t - back) / whole).round() * whole;
        }
        let dt = (back - t).abs() / unit;
        worst = (worst.0.max(dr), worst.1.max(dv), worst.2.max(dt));
        assert!(
            dr < 1e-7 && dv < 1e-7 && dt < 1e-6,
            "case {case}: e={e} rp={rp} t={t}: r {dr:e} v {dv:e} time {dt:e}"
        );
    }
    println!("position, velocity, time: {worst:?}");
}

#[test]
fn conserved_quantities_and_period_agree_with_newtons_laws() {
    let mut random = Random(77);
    for case in 0..120 {
        let e = random.eccentricity(case);
        let rp = random.between(6.6e6, 5e7);
        let shape = OrbitShape::from_periapsis(rp, e).unwrap();
        let (r0, v0) = at_periapsis(MU, rp, e);
        let unit = (rp * rp * rp / MU).sqrt();
        let (r, v) = integrate(MU, r0, v0, 5.0 * unit, |_, _, _| ());
        let energy = 0.5 * dot(v, v) - MU / norm(r);
        let scale = MU / rp;
        assert!(
            (specific_energy(MU, shape).unwrap() - energy).abs() < 1e-7 * scale,
            "energy, e={e}"
        );
        let h = norm(cross(r, v));
        assert!((specific_angular_momentum(MU, shape).unwrap() / h - 1.0).abs() < 1e-8);
        // The hodograph: every velocity is on the circle.
        let circle = hodograph(MU, shape).unwrap();
        let from_centre = v[0].hypot(v[1] - circle.center_y);
        assert!(
            (from_centre / circle.radius - 1.0).abs() < 1e-7,
            "hodograph, e={e}"
        );
        // Effective potential plus radial energy is the total.
        let d = norm(r);
        let radial = dot(r, v) / d;
        let total = effective_potential(MU, h, d).unwrap() + 0.5 * radial * radial;
        assert!((total - energy).abs() < 1e-7 * scale);
        // After one period the body is back, and half-way it is at apoapsis.
        if let Ok(whole) = period(MU, shape)
            && e < 0.97
        {
            let (end, _) = integrate(MU, r0, v0, whole, |_, _, _| ());
            assert!(off(end, r0) < 1e-6, "period, e={e}: {:e}", off(end, r0));
            let (far, _) = integrate(MU, r0, v0, whole / 2.0, |_, _, _| ());
            assert!((shape.apoapsis().unwrap() / norm(far) - 1.0).abs() < 1e-7);
        }
    }
}

#[test]
fn equal_times_sweep_equal_areas() {
    for e in [0.0, 0.3, 0.9, 1.0, 2.5] {
        let rp = 7e6;
        let shape = OrbitShape::from_periapsis(rp, e).unwrap();
        let sectors = equal_times(MU, shape, 8).unwrap();
        let (r0, v0) = at_periapsis(MU, rp, e);
        let mut start = integrate(MU, r0, v0, sectors.start, |_, _, _| ());
        for k in 0..8 {
            // Area as the integral of |r × dr|/2 along the integrated path.
            let mut area = 0.0;
            let mut last = start.0;
            let end = integrate(MU, start.0, start.1, sectors.step, |_, r, _| {
                area += 0.5 * norm(cross(last, r));
                last = r;
            });
            assert!((area / sectors.area - 1.0).abs() < 1e-5, "e={e} sector {k}");
            let nu = sectors.anomalies[k + 1];
            let [x, y] = shape.position_perifocal(nu).unwrap();
            assert!(off([x, y, 0.0], end.0) < 1e-6, "boundary, e={e} sector {k}");
            start = end;
        }
    }
}

#[test]
fn state_vectors_match_rotations_and_come_back() {
    let mut random = Random(4242);
    for case in 0..6000 {
        let e = random.eccentricity(case);
        let rp = random.between(6.6e6, 5e8);
        // Every sixth inclination is one of the singular or extreme ones.
        let i = match case / 6 % 6 {
            0 => 0.0,
            1 => PI,
            2 => PI / 2.0,
            _ => random.between(0.0, PI),
        };
        let (raan, argument) = (random.between(0.0, TAU), random.between(0.0, TAU));
        let limit = if e < 1.0 {
            PI
        } else {
            0.95 * (-1.0 / e).acos()
        };
        let nu = random.between(-limit, limit);
        let p = rp * (1.0 + e);
        let r = p / (1.0 + e * nu.cos());
        let k = (MU / p).sqrt();
        let want_r = place(i, raan, argument, [r * nu.cos(), r * nu.sin(), 0.0]);
        let want_v = place(i, raan, argument, [-k * nu.sin(), k * (e + nu.cos()), 0.0]);

        let shape = OrbitShape::from_periapsis(rp, e).unwrap();
        let elements = KeplerianElements::new(shape, i, raan, argument, nu).unwrap();
        let state = elements.state_vector(MU).unwrap();
        assert!(off(state.position, want_r) < 1e-12, "case {case}");
        assert!(off(state.velocity, want_v) < 1e-12, "case {case}");

        let found = KeplerianElements::from_state_vector(
            MU,
            StateVector {
                position: want_r,
                velocity: want_v,
            },
        )
        .unwrap_or_else(|error| panic!("case {case} e={e} i={i} nu={nu}: {error:?}"));
        let again = found.state_vector(MU).unwrap();
        assert!(
            off(again.position, want_r) < 1e-9,
            "case {case} e={e} i={i}"
        );
        assert!(
            off(again.velocity, want_v) < 1e-9,
            "case {case} e={e} i={i}"
        );
        assert!(
            (found.shape().eccentricity() - e).abs() < 1e-9,
            "case {case}"
        );
        assert!(
            (found.shape().periapsis() / rp - 1.0).abs() < 1e-9,
            "case {case}"
        );
        assert!((found.inclination() - i).abs() < 1e-7, "case {case}");
    }
}

#[test]
fn kepler_solvers_solve_their_equations() {
    let eccentricities = [0.0, 1e-8, 0.1, 0.5, 0.9, 0.99, 0.999_999, 1.0 - 2e-8];
    let mut means = vec![1e-40, 1e-20, 1e-12, 1e-6, 1e-3, PI, PI - 1e-9];
    means.extend((1..2000).map(|k| PI * f64::from(k) / 2000.0));
    for e in eccentricities {
        for &m in &means {
            for m in [m, -m] {
                let x = solve_kepler_elliptic(m, e).unwrap();
                let residual = (x - e * x.sin() - m).abs();
                assert!(
                    residual <= 4.0 * f64::EPSILON * (x.abs() + m.abs()),
                    "e={e} M={m}"
                );
            }
        }
    }
    for e in [1.0 + 2e-8, 1.000_001, 1.1, 2.0, 10.0, 1e3] {
        for m in [1e-30, 1e-9, 0.01, 0.5, 1.0, 10.0, 1e3, 1e8, 1e15] {
            for m in [m, -m] {
                let x = solve_kepler_hyperbolic(m, e).unwrap();
                let residual = (e * x.sinh() - x - m).abs();
                let scale = e * x.sinh().abs() + x.abs() * e * x.cosh();
                assert!(
                    residual <= 8.0 * f64::EPSILON * scale,
                    "e={e} M={m}: {residual:e}"
                );
            }
        }
    }
}

#[test]
fn lambert_recovers_integrated_arcs() {
    let mut random = Random(99);
    let mut done = 0;
    let mut worst = 0.0_f64;
    while done < 300 {
        let e = random.eccentricity(done);
        let rp = random.between(6.6e6, 5e7);
        let shape = OrbitShape::from_periapsis(rp, e).unwrap();
        let limit = if e < 1.0 { PI } else { 0.9 * (-1.0 / e).acos() };
        let nu1 = random.between(-limit, limit);
        let sweep = match period(MU, shape) {
            Ok(_) => random.between(0.1, TAU - 0.1),
            Err(_) => random.between(0.1, (limit - nu1).max(0.11)),
        };
        // Lambert is not defined for opposite positions.
        if (sweep - PI).abs() < 0.05 || (e >= 1.0 && nu1 + sweep > limit) {
            continue;
        }
        let i = random.between(0.0, 1.4);
        let (raan, argument) = (random.between(0.0, TAU), random.between(0.0, TAU));
        let start = time_from_periapsis(MU, shape, nu1).unwrap();
        let mut duration = time_from_periapsis(MU, shape, nu1 + sweep).unwrap() - start;
        if let Ok(whole) = period(MU, shape) {
            duration = duration.rem_euclid(whole);
        }
        let (p, k) = (rp * (1.0 + e), (MU / (rp * (1.0 + e))).sqrt());
        let r = p / (1.0 + e * nu1.cos());
        let r1 = place(i, raan, argument, [r * nu1.cos(), r * nu1.sin(), 0.0]);
        let v1 = place(
            i,
            raan,
            argument,
            [-k * nu1.sin(), k * (e + nu1.cos()), 0.0],
        );
        let (r2, v2) = integrate(MU, r1, v1, duration, |_, _, _| ());
        let arc = lambert(MU, r1, r2, duration).unwrap_or_else(|error| {
            panic!("e={e} nu1={nu1} sweep={sweep}: {error:?}");
        });
        let (a, b) = (off(arc.departure, v1), off(arc.arrival, v2));
        worst = worst.max(a).max(b);
        assert!(
            a < 1e-6 && b < 1e-6,
            "e={e} nu1={nu1} sweep={sweep}: {a:e} {b:e}"
        );
        done += 1;
    }
    println!("lambert: {worst:e}");
}

#[test]
fn transfers_arrive_when_flown() {
    let mut random = Random(5);
    for case in 0..40 {
        let (r1, r2) = (random.between(6.6e6, 5e7), random.between(6.6e6, 5e7));
        let far = r1.max(r2) * random.between(1.0, 4.0);
        let flights = [
            (hohmann(MU, r1, r2).unwrap(), vec![r2]),
            (bielliptic(MU, r1, r2, far).unwrap(), vec![far, r2]),
        ];
        for (transfer, reaches) in flights {
            let mut r = [r1, 0.0, 0.0];
            let mut v = [0.0, (MU / r1).sqrt(), 0.0];
            let mut total_time = 0.0;
            for (k, &burn) in transfer.burns.iter().enumerate() {
                let speed = norm(v);
                v = v.map(|x| x * (1.0 + burn / speed));
                let Some(&target) = reaches.get(k) else {
                    break;
                };
                // Half a revolution of the ellipse between these distances.
                let a = (norm(r) + target) / 2.0;
                let half = PI * (a * a * a / MU).sqrt();
                (r, v) = integrate(MU, r, v, half, |_, _, _| ());
                total_time += half;
                assert!((norm(r) / target - 1.0).abs() < 1e-7, "case {case} leg {k}");
            }
            // It ends on the circle of radius r2.
            assert!(dot(r, v).abs() < 1e-6 * norm(r) * norm(v), "case {case}");
            assert!(
                (norm(v) / (MU / r2).sqrt() - 1.0).abs() < 1e-7,
                "case {case}"
            );
            assert!((transfer.time / total_time - 1.0).abs() < 1e-6);
        }
    }
}

#[test]
fn j2_drift_of_node_and_perigee_matches_integration() {
    const J2: f64 = 1.082_63e-3;
    const RADIUS: f64 = 6_378_136.6;
    let force = |r: V, _: V| -> V {
        let d = norm(r);
        let k = 1.5 * J2 * MU * RADIUS * RADIUS / d.powi(5);
        let s = 5.0 * r[2] * r[2] / (d * d);
        [
            -MU * r[0] / d.powi(3) + k * r[0] * (s - 1.0),
            -MU * r[1] / d.powi(3) + k * r[1] * (s - 1.0),
            -MU * r[2] / d.powi(3) + k * r[2] * (s - 3.0),
        ]
    };
    for (a, e, degrees) in [
        (7.0e6, 0.01, 51.6),
        (7.2e6, 0.02, 98.7),
        (8.0e6, 0.1, 28.5),
        (26.56e6, 0.72, 63.0),
        (1.2e7, 0.15, 120.0),
    ] {
        let i: f64 = f64::to_radians(degrees);
        let p = a * (1.0 - e * e);
        let k = (MU / p).sqrt();
        let mut r = place(i, 1.0, 1.0, [p / (1.0 + e), 0.0, 0.0]);
        let mut v = place(i, 1.0, 1.0, [0.0, k * (e + 1.0), 0.0]);
        // Least-squares slopes of Ω and ω over many revolutions.
        let mut samples: Vec<[f64; 4]> = Vec::new();
        let orbit_time = TAU * (a * a * a / MU).sqrt();
        let (mut time, mut revolutions) = (0.0, 0.0);
        while revolutions < 150.0 {
            let d = norm(r);
            let h = 0.01 * (d * d * d / MU).sqrt();
            (r, v) = rk4(r, v, h, &force);
            time += h;
            revolutions = time / orbit_time;
            let n = cross(r, v);
            let raan = n[0].atan2(-n[1]);
            let ev = sub(cross(v, n).map(|x| x / MU), r.map(|x| x / norm(r)));
            let node = [raan.cos(), raan.sin(), 0.0];
            let ahead = cross(n.map(|x| x / norm(n)), node);
            let argument = dot(ev, ahead).atan2(dot(ev, node));
            let semi_major = 1.0 / (2.0 / norm(r) - dot(v, v) / MU);
            samples.push([time, raan, argument, semi_major]);
        }
        let slope = |column: usize| {
            let mut last = samples[0][column];
            let mut wraps = 0.0;
            let values: Vec<(f64, f64)> = samples
                .iter()
                .map(|s| {
                    let x = s[column];
                    wraps += ((last - x) / TAU).round() * TAU;
                    last = x;
                    (s[0], x + wraps)
                })
                .collect();
            // Samples are uneven in time: weigh each by its step.
            let mut sums = [0.0; 5];
            for pair in values.windows(2) {
                let (t, y) = pair[1];
                let w = t - pair[0].0;
                for (sum, term) in sums.iter_mut().zip([1.0, t, y, t * t, t * y]) {
                    *sum += w * term;
                }
            }
            let [n, t, y, tt, ty] = sums;
            (n * ty - t * y) / (n * tt - t * t)
        };
        let mean_a = samples.iter().map(|s| s[3]).sum::<f64>() / samples.len() as f64;
        let shape = OrbitShape::from_semi_major_axis(mean_a, e).unwrap();
        let rates = drift(MU, J2, RADIUS, shape, i).unwrap();
        let scale = 1.5 * (MU / a.powi(3)).sqrt() * J2 * (RADIUS / p).powi(2);
        let (node, perigee) = (
            (slope(1) - rates.raan) / scale,
            (slope(2) - rates.argument) / scale,
        );
        println!("J2 a={a} e={e} i={degrees}: node off {node:.4}, perigee off {perigee:.4} of k");
        assert!(node.abs() < 0.02, "node, i={degrees}: {node}");
        assert!(perigee.abs() < 0.05, "perigee, i={degrees}: {perigee}");
    }
}

#[test]
fn atmosphere_table_is_continuous() {
    // Each band starts where the one below ends: a mistyped figure breaks this.
    let bases = [
        25.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 140.0, 150.0,
        180.0, 200.0, 250.0, 300.0, 350.0, 400.0, 450.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0,
    ];
    for km in bases {
        let below = atmosphere::density(km * 1e3 - 1e-3);
        let above = atmosphere::density(km * 1e3);
        assert!(
            (below / above - 1.0).abs() < 2e-3,
            "{km} km: {below:e} {above:e}"
        );
    }
}

#[test]
fn orbital_decay_matches_integrated_drag() {
    const RADIUS: f64 = 6_378_136.6;
    for (altitude, e, ballistic) in [
        (250e3, 0.0, 0.02),
        (300e3, 0.0, 0.05),
        (350e3, 0.01, 0.1),
        (300e3, 0.02, 0.05),
    ] {
        let a = (RADIUS + altitude) / (1.0 - e);
        let predicted = atmosphere::decay(MU, RADIUS, ballistic, a, e)
            .unwrap()
            .reentry
            .unwrap();
        let force = |r: V, v: V| -> V {
            let d = norm(r);
            let drag = 0.5 * ballistic * atmosphere::density(d - RADIUS) * norm(v);
            std::array::from_fn(|i| -MU * r[i] / d.powi(3) - drag * v[i])
        };
        let mut r = [a * (1.0 - e), 0.0, 0.0];
        let mut v = [0.0, (MU * (1.0 + e) / (a * (1.0 - e))).sqrt(), 0.0];
        let mut time = 0.0;
        let start = time;
        // Until the osculating periapsis is at the altitude taken as the end.
        loop {
            let d = norm(r);
            (r, v) = rk4(r, v, 5.0, &force);
            time += 5.0;
            let energy = 0.5 * dot(v, v) - MU / norm(r);
            let h = norm(cross(r, v));
            let ecc = (1.0 + 2.0 * energy * h * h / (MU * MU)).max(0.0).sqrt();
            if h * h / MU / (1.0 + ecc) - RADIUS <= atmosphere::REENTRY_ALTITUDE || d < RADIUS {
                break;
            }
            assert!(time - start < 2e8, "did not come down");
        }
        let ratio = predicted / time;
        println!("decay {altitude} {e} {ballistic}: predicted/integrated = {ratio:.4}");
        assert!((ratio - 1.0).abs() < 0.05, "{altitude} {e}: {ratio}");
    }
}

#[test]
fn lagrange_points_are_equilibria_and_paths_keep_jacobi() {
    for mu in [3.0e-6, 9.5e-4, 0.012_150_6, 0.1, 0.5] {
        // The potential of the turning frame, differentiated numerically.
        let omega = |x: f64, y: f64| {
            0.5 * (x * x + y * y) + (1.0 - mu) / (x + mu).hypot(y) + mu / (x - 1.0 + mu).hypot(y)
        };
        for [x, y] in lagrange_points(mu).unwrap() {
            let h = 1e-7;
            let gx = (omega(x + h, y) - omega(x - h, y)) / (2.0 * h);
            let gy = (omega(x, y + h) - omega(x, y - h)) / (2.0 * h);
            assert!(gx.hypot(gy) < 1e-6, "mu={mu} at {x},{y}: {gx:e} {gy:e}");
        }
        let start = [0.3, 0.2, -0.1, 0.8];
        let path = propagate(mu, start, 10.0).unwrap();
        let c0 = jacobi(mu, start);
        for &state in &path {
            let [x, y, vx, vy] = state;
            let c = 2.0 * omega(x, y) - vx * vx - vy * vy;
            assert!((c - c0).abs() < 1e-5, "mu={mu}: {:e}", c - c0);
        }
    }
}

#[test]
fn rocket_equation_matches_integration() {
    let mut random = Random(31);
    for _ in 0..50 {
        let (ve, m0) = (random.between(1500.0, 4500.0), random.between(1e3, 1e6));
        let mf = m0 / random.between(1.1, 12.0);
        // dv = ve · dm/m, by the midpoint rule.
        let steps = 20_000;
        let dm = (m0 - mf) / f64::from(steps);
        let sum: f64 = (0..steps)
            .map(|k| ve * dm / (m0 - dm * (f64::from(k) + 0.5)))
            .sum();
        assert!((rocket::delta_v(ve, m0, mf) / sum - 1.0).abs() < 1e-6);
        assert!((rocket::propellant(ve, mf, sum) / (m0 - mf) - 1.0).abs() < 1e-5);
        let burn = random.between(10.0, 300.0);
        let up = rocket::vertical_delta_v(ve, m0, mf, 9.8, burn);
        assert!((up - (sum - 9.8 * burn)).abs() < 1e-2);
    }
}

#[test]
fn calendar_counts_days_one_by_one() {
    // 2000-01-01 00:00 is JD 2451544.5; walk the Gregorian calendar from there.
    let length = |y: i32, m: u32| match m {
        4 | 6 | 9 | 11 => 30,
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    };
    let mut expected = 2_451_544.5;
    for year in 2000..2101 {
        for month in 1..=12 {
            for day in 1..=length(year, month) {
                let jd = Calendar {
                    date: Date { year, month, day },
                    hour: 0,
                    minute: 0,
                    second: 0,
                }
                .julian_day();
                assert_eq!(jd, expected, "{year}-{month}-{day}");
                let back = Calendar::from_julian_day(jd);
                assert_eq!(back.date, Date { year, month, day });
                expected += 1.0;
            }
        }
    }
    // The Unix epoch, and 2027-01-01 counted in seconds.
    assert_eq!(unix_to_julian_day(0.0), 2_440_587.5);
    assert_eq!(unix_to_julian_day(1_798_761_600.0), 2_461_406.5);
}

#[test]
fn ground_geometry_matches_vectors() {
    let mut random = Random(8);
    let unit = |lat: f64, lon: f64| [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()];
    for _ in 0..3000 {
        let under = [random.between(-1.5, 1.5), random.between(-PI, PI)];
        let observer = [random.between(-1.5, 1.5), random.between(-PI, PI)];
        let (radius, distance) = (6.37e6, random.between(6.6e6, 5e7));
        // Angle between the line of sight and the observer's horizon plane.
        let up = unit(observer[0], observer[1]);
        let sight = sub(
            unit(under[0], under[1]).map(|x| x * distance),
            up.map(|x| x * radius),
        );
        let want = (dot(sight, up) / norm(sight)).asin();
        let got = elevation(under, distance, observer, radius);
        assert!((got - want).abs() < 1e-7, "{got} {want}");

        // A point of the turning body, seen from the reference frame.
        let (period, time) = (86_164.0, random.between(0.0, 5e5));
        let position = turn(2, TAU * time / period, unit(under[0], under[1])).map(|x| x * distance);
        let (lat, lon) = sub_point(position, period, time);
        assert!(off(unit(lat, lon), unit(under[0], under[1])) < 1e-9);
    }
}

/// An input as the user types it, and its state computed here from the numbers.
fn typed(random: &mut Random, case: usize) -> (OrbitInput, V, V, f64) {
    let e = random.eccentricity(case);
    let rp_km = random.between(7000.0, 30_000.0);
    let limit = if e < 1.0 {
        180.0
    } else {
        0.8 * (-1.0 / e).acos().to_degrees()
    };
    let input = OrbitInput {
        central: CentralChoice::Body(BodyId::Earth),
        size_kind: SizeKind::Periapsis,
        size_km: rp_km,
        eccentricity: e,
        inclination_deg: random.between(1.0, 179.0),
        raan_deg: random.between(0.0, 360.0),
        argument_of_periapsis_deg: random.between(0.0, 360.0),
        true_anomaly_deg: random.between(-limit, limit),
        spacecraft_mass_kg: 1000.0,
    };
    let mu = BodyId::Earth.data().mu;
    let (p, nu) = (rp_km * 1e3 * (1.0 + e), input.true_anomaly_deg.to_radians());
    let (r, k) = (p / (1.0 + e * nu.cos()), (mu / p).sqrt());
    let angles = [
        input.inclination_deg,
        input.raan_deg,
        input.argument_of_periapsis_deg,
    ]
    .map(f64::to_radians);
    let turned = |x: V| place(angles[0], angles[1], angles[2], x);
    (
        input,
        turned([r * nu.cos(), r * nu.sin(), 0.0]),
        turned([-k * nu.sin(), k * (e + nu.cos()), 0.0]),
        mu,
    )
}

#[test]
fn predictions_and_events_match_integration_from_the_typed_numbers() {
    let mut random = Random(2027);
    for case in 0..300 {
        let (input, r0, v0, mu) = typed(&mut random, case);
        let solution = input.solve().unwrap();
        assert!(
            (solution.radius / norm(r0) - 1.0).abs() < 1e-12,
            "radius, case {case}"
        );
        assert!(
            (solution.speed / norm(v0) - 1.0).abs() < 1e-12,
            "speed, case {case}"
        );

        let unit = (norm(r0).powi(3) / mu).sqrt();
        let after = random.between(-4.0, 4.0) * unit;
        let (r, v) = integrate(mu, r0, v0, after, |_, _, _| ());
        // A path that dives close to the centre is beyond this integrator.
        if input.size_km < 6400.0 {
            continue;
        }
        let found = predict(&solution, after).unwrap();
        assert!(
            off(found.position, r) < 1e-6,
            "case {case}: {:e}",
            off(found.position, r)
        );
        assert!((found.speed / norm(v) - 1.0).abs() < 1e-6, "case {case}");

        // Each event, flown to: the condition that names it holds there.
        let level = norm(r0) * random.between(0.7, 1.5);
        let events = upcoming_events(&solution)
            .into_iter()
            .chain(crossings(&solution, level));
        for event in events {
            if event.after > 60.0 * unit {
                continue;
            }
            let (r, v) = integrate(mu, r0, v0, event.after, |_, _, _| ());
            let (d, radial) = (norm(r), dot(r, v) / (norm(r) * norm(v)));
            let ground = BodyId::Earth.data().radius;
            let holds = match event.kind {
                EventKind::Periapsis | EventKind::Apoapsis => radial.abs() < 1e-5,
                EventKind::AscendingNode => (r[2] / d).abs() < 1e-5 && v[2] > 0.0,
                EventKind::DescendingNode => (r[2] / d).abs() < 1e-5 && v[2] < 0.0,
                EventKind::Climbing => (d / level - 1.0).abs() < 1e-5 && radial >= -1e-6,
                EventKind::Descending => (d / level - 1.0).abs() < 1e-5 && radial <= 1e-6,
                EventKind::Impact => (d / ground - 1.0).abs() < 1e-5 || norm(r0) <= ground,
            };
            assert!(
                holds,
                "case {case} {:?}: d={d} radial={radial} z={}",
                event.kind,
                r[2] / d
            );
        }
    }
}

/// Where the satellite really is under `J2`, against the prediction with the
/// mean drift and against plain two bodies.
#[test]
fn j2_prediction_stays_close_to_the_truth() {
    let mu = BodyId::Earth.data().mu;
    let (j2, radius) = (1.082_63e-3, BodyId::Earth.data().radius);
    let force = |r: V, _: V| -> V {
        let d = norm(r);
        let k = 1.5 * j2 * mu * radius * radius / d.powi(5);
        let s = 5.0 * r[2] * r[2] / (d * d);
        std::array::from_fn(|i| {
            -mu * r[i] / d.powi(3) + k * r[i] * (s - if i == 2 { 3.0 } else { 1.0 })
        })
    };
    for (size_km, e, i, nu) in [
        (6778.0, 0.001, 51.6, 0.0),
        (6778.0, 0.001, 51.6, 90.0),
        (7178.0, 0.001, 98.6, 45.0),
        (7500.0, 0.05, 28.5, 10.0),
        (26_560.0, 0.72, 63.4, 180.0),
    ] {
        let input = OrbitInput {
            central: CentralChoice::Body(BodyId::Earth),
            size_kind: SizeKind::SemiMajorAxis,
            size_km,
            eccentricity: e,
            inclination_deg: i,
            raan_deg: 40.0,
            argument_of_periapsis_deg: 60.0,
            true_anomaly_deg: nu,
            spacecraft_mass_kg: 1000.0,
        };
        let state = input.solve().unwrap().elements.state_vector(mu).unwrap();
        let (mut r, mut v, mut time) = (state.position, state.velocity, 0.0);
        let place_of = |input: &OrbitInput| {
            input
                .solve()
                .unwrap()
                .elements
                .state_vector(mu)
                .unwrap()
                .position
        };
        for days in [1.0, 7.0] {
            let until = days * 86_400.0;
            while time < until {
                let h = (0.003 * (norm(r).powi(3) / mu).sqrt()).min(until - time);
                (r, v) = rk4(r, v, h, &force);
                time += h;
            }
            let km = |x: f64| x * norm(r) / 1e3;
            let modelled = km(off(place_of(&with_j2(&input, until).unwrap()), r));
            let plain = km(off(
                predict(&input.solve().unwrap(), until).unwrap().position,
                r,
            ));
            println!(
                "J2 after {days} d, a={size_km} e={e} i={i} nu={nu}: \
                 model {modelled:.1} km, two bodies {plain:.1} km"
            );
            assert!(modelled < plain / 3.0, "{modelled} {plain}");
            assert!(modelled < 20.0 * days.max(2.0), "{modelled}");
        }
    }
}

/// Heliocentric ecliptic states (km, km/s) from JPL Horizons (DE441), asked for
/// the system barycentres on 2027-01-01 for JD (TDB) of 1950, 2027 and 2040.
#[rustfmt::skip]
const HORIZONS: [(BodyId, f64, [f64; 3], [f64; 3]); 24] = [
    (BodyId::Mercury, 2433282.5, [4.800319e+07, 1.483940e+07, -3.200875e+06], [-2.382480e+01, 4.872962e+01, 6.167254e+00]),
    (BodyId::Mercury, 2461406.5, [1.026865e+07, -6.751612e+07, -6.459504e+06], [3.838920e+01, 9.821367e+00, -2.718259e+00]),
    (BodyId::Mercury, 2466154.5, [2.449509e+06, -6.893611e+07, -5.859551e+06], [3.891136e+01, 4.224911e+00, -3.222089e+00]),
    (BodyId::Venus, 2433282.5, [1.410378e+07, 1.067962e+08, 6.296590e+05], [-3.483901e+01, 4.406535e+00, 2.071994e+00]),
    (BodyId::Venus, 2461406.5, [-8.397812e+07, 6.684837e+07, 5.764200e+06], [-2.194357e+01, -2.757769e+01, 8.871370e-01]),
    (BodyId::Venus, 2466154.5, [-1.063261e+08, -1.681814e+07, 5.901910e+06], [5.251364e+00, -3.474681e+01, -7.816332e-01]),
    (BodyId::Earth, 2433282.5, [-2.733183e+07, 1.445334e+08, 1.648299e+04], [-2.975661e+01, -5.645546e+00, -9.817197e-04]),
    (BodyId::Earth, 2461406.5, [-2.541047e+07, 1.448936e+08, -8.935287e+03], [-2.982545e+01, -5.258486e+00, 4.875344e-04]),
    (BodyId::Earth, 2466154.5, [-2.455382e+07, 1.450425e+08, -1.287090e+04], [-2.985515e+01, -5.084298e+00, 7.504992e-04]),
    (BodyId::Mars, 2433282.5, [-2.087719e+08, 1.352958e+08, 7.985337e+06], [-1.225776e+01, -1.827306e+01, -7.988813e-02]),
    (BodyId::Mars, 2461406.5, [-1.532446e+08, 1.927148e+08, 7.796053e+06], [-1.805050e+01, -1.301697e+01, 1.697758e-01]),
    (BodyId::Mars, 2466154.5, [-4.344261e+07, 2.344439e+08, 5.978982e+06], [-2.290842e+01, -2.353198e+00, 5.117097e-01]),
    (BodyId::Jupiter, 2433282.5, [5.096211e+08, -5.625673e+08, -9.109228e+06], [9.531092e+00, 9.401837e+00, -2.522067e-01]),
    (BodyId::Jupiter, 2461406.5, [-5.970975e+08, 5.296289e+08, 1.115921e+07], [-8.829344e+00, -9.173520e+00, 2.356549e-01]),
    (BodyId::Jupiter, 2466154.5, [-8.010092e+08, 1.328075e+08, 1.737019e+07], [-2.296629e+00, -1.229761e+01, 1.025670e-01]),
    (BodyId::Saturn, 2433282.5, [-1.347483e+09, 3.740589e+08, 4.697214e+07], [-3.092868e+00, -9.322776e+00, 2.863312e-01]),
    (BodyId::Saturn, 2461406.5, [1.364440e+09, 3.390837e+08, -6.021857e+07], [-2.863883e+00, 9.348797e+00, -4.884071e-02]),
    (BodyId::Saturn, 2466154.5, [-1.420686e+09, -1.289193e+08, 5.879420e+07], [3.484019e-01, -9.652324e+00, 1.536569e-01]),
    (BodyId::Uranus, 2433282.5, [-1.857175e+08, 2.828079e+09, 1.293715e+07], [-6.839486e+00, -7.583956e-01, 8.590188e-02]),
    (BodyId::Uranus, 2461406.5, [1.287234e+09, 2.605201e+09, -7.014754e+06], [-6.165006e+00, 2.693981e+00, 8.997493e-02]),
    (BodyId::Uranus, 2466154.5, [-1.413821e+09, 2.394921e+09, 2.720826e+07], [-5.918528e+00, -3.795222e+00, 6.270529e-02]),
    (BodyId::Neptune, 2433282.5, [-4.352195e+09, -1.257972e+09, 1.261679e+08], [1.485409e+00, -5.181918e+00, 7.263893e-02]),
    (BodyId::Neptune, 2461406.5, [4.461073e+09, 2.498320e+08, -1.079498e+08], [-3.484177e-01, 5.453287e+00, -1.044027e-01]),
    (BodyId::Neptune, 2466154.5, [3.778267e+09, 2.365616e+09, -1.357803e+08], [-2.919733e+00, 4.625810e+00, -2.819169e-02]),
];

#[test]
fn planet_positions_stay_close_to_horizons() {
    let sun = BodyId::Sun.data().mu;
    for (planet, day, r, v) in HORIZONS {
        // Bounds in arc seconds, as measured. JPL states smaller errors for
        // Uranus (50) and Neptune (10) than these elements show against
        // DE441; the same positions come out of the published method computed
        // apart, so it is the elements, not this code.
        let bound = match planet {
            BodyId::Mercury | BodyId::Venus | BodyId::Earth => 30.0,
            BodyId::Mars => 40.0,
            BodyId::Jupiter => 400.0,
            BodyId::Saturn => 600.0,
            BodyId::Uranus => 100.0,
            _ => 70.0,
        };
        let state = planet_state(planet, day, sun).unwrap();
        let place = off(state.position, r.map(|x| x * 1e3));
        let speed = off(state.velocity, v.map(|x| x * 1e3));
        let angle = place.to_degrees() * 3600.0;
        println!("{planet:?} {day}: position {angle:.0} arcsec (bound {bound}), speed {speed:.1e}");
        assert!(angle < bound, "{planet:?} {day}: {angle}");
        assert!(speed < 3e-3, "{planet:?} {day}: {speed}");
    }
}

#[test]
fn burning_in_parts_tends_to_the_rocket_equation() {
    let (ve, m0, mf) = (3000.0, 100.0, 10.0);
    let exact = rocket::delta_v(ve, m0, mf);
    let off_by = |parts| exact - rocket::burn_in_steps(ve, m0, mf, parts).last().unwrap()[1];
    for parts in [100, 1000, 10_000] {
        // From below, and halving the parts halves the error.
        assert!(off_by(parts) > 0.0);
        let ratio = off_by(parts) / off_by(2 * parts);
        assert!((ratio - 2.0).abs() < 0.1, "{parts}: {ratio}");
    }
}
