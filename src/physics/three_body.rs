//! The planar circular restricted three-body problem: a body of negligible mass
//! near two others that circle their common centre.
//!
//! Units: the distance between the two bodies, and the time in which they turn
//! one radian. The frame turns with them: the larger body is at `(−μ, 0)` and
//! the smaller at `(1 − μ, 0)`.

use super::error::{OrbitError, finite};

/// Closer than this to either centre the integration stops.
const CONTACT: f64 = 2e-3;

fn check_ratio(mu: f64) -> Result<(), OrbitError> {
    finite("mass ratio", mu)?;
    if mu > 0.0 && mu <= 0.5 {
        Ok(())
    } else {
        Err(OrbitError::NotPositive {
            name: "mass ratio",
            value: mu,
        })
    }
}

/// `∂Ω/∂x` on the line of the two bodies: zero at L1, L2 and L3.
fn along_line(mu: f64, x: f64) -> f64 {
    let (d1, d2) = (x + mu, x - 1.0 + mu);
    x - (1.0 - mu) * d1 / d1.abs().powi(3) - mu * d2 / d2.abs().powi(3)
}

/// Bisection for a root of the increasing `along_line` between two poles.
fn root(mu: f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if along_line(mu, mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// L1 to L5, as `[x, y]`. `mu` is the smaller mass over the total.
pub fn lagrange_points(mu: f64) -> Result<[[f64; 2]; 5], OrbitError> {
    check_ratio(mu)?;
    const EDGE: f64 = 1e-12;
    let half = 3.0_f64.sqrt() / 2.0;
    Ok([
        [root(mu, -mu + EDGE, 1.0 - mu - EDGE), 0.0],
        [root(mu, 1.0 - mu + EDGE, 2.0), 0.0],
        [root(mu, -2.0, -mu - EDGE), 0.0],
        [0.5 - mu, half],
        [0.5 - mu, -half],
    ])
}

/// `[x, y, vx, vy]` in the turning frame.
pub type State = [f64; 4];

fn distances(mu: f64, x: f64, y: f64) -> (f64, f64) {
    ((x + mu).hypot(y), (x - 1.0 + mu).hypot(y))
}

/// The Jacobi constant `x² + y² + 2(1−μ)/r1 + 2μ/r2 − v²`, which does not
/// change along a path.
pub fn jacobi(mu: f64, [x, y, vx, vy]: State) -> f64 {
    let (r1, r2) = distances(mu, x, y);
    x * x + y * y + 2.0 * (1.0 - mu) / r1 + 2.0 * mu / r2 - vx * vx - vy * vy
}

fn rate(mu: f64, [x, y, vx, vy]: State) -> State {
    let (r1, r2) = distances(mu, x, y);
    let (k1, k2) = ((1.0 - mu) / r1.powi(3), mu / r2.powi(3));
    [
        vx,
        vy,
        2.0 * vy + x - k1 * (x + mu) - k2 * (x - 1.0 + mu),
        -2.0 * vx + y - (k1 + k2) * y,
    ]
}

/// Path from `start` for `duration` time units, by fourth-order Runge-Kutta
/// with steps that shrink near the bodies. It ends early on reaching one.
pub fn propagate(mu: f64, start: State, duration: f64) -> Result<Vec<State>, OrbitError> {
    check_ratio(mu)?;
    for value in start {
        finite("position", value)?;
    }
    finite("time", duration)?;
    let mut state = start;
    let mut time = 0.0;
    let mut path = vec![state];
    while time < duration && path.len() < 200_000 {
        let (r1, r2) = distances(mu, state[0], state[1]);
        let near = r1.min(r2);
        if near < CONTACT {
            break;
        }
        let dt = (0.005 * near.powf(1.5))
            .clamp(1e-6, 0.005)
            .min(duration - time);
        let add = |k: State, h: f64| std::array::from_fn(|i| state[i] + h * k[i]);
        let k1 = rate(mu, state);
        let k2 = rate(mu, add(k1, 0.5 * dt));
        let k3 = rate(mu, add(k2, 0.5 * dt));
        let k4 = rate(mu, add(k3, dt));
        state = std::array::from_fn(|i| {
            state[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])
        });
        time += dt;
        path.push(state);
    }
    Ok(path)
}
