//! Moves the spacecraft along its orbit as time passes.

use crate::physics::OrbitShape;
use crate::physics::orbital_period::{period, time_from_periapsis, true_anomaly_at};

use super::orbit::{OrbitInput, Solution};

/// Open orbits are animated out to this distance, in periapsis radii.
const OPEN_ORBIT_REACH: f64 = 20.0;

/// The clock of a running animation. Time is accumulated here, not read back
/// from the displayed anomaly, so that rounding does not build up.
#[derive(Debug, Clone, Copy)]
pub struct Playback {
    /// Seconds from periapsis.
    time: f64,
    /// The input as this clock last left it, to notice edits by the user.
    written: OrbitInput,
}

/// Time from periapsis at which an open orbit's animation ends (it starts at
/// minus this). `None` for ellipses.
fn open_orbit_end(mu: f64, shape: OrbitShape) -> Option<f64> {
    let limit = shape.true_anomaly_limit()?;
    let reach = OPEN_ORBIT_REACH * shape.periapsis();
    let cos = (shape.semi_latus_rectum() / reach - 1.0) / shape.eccentricity();
    // Same margin from the asymptote as the true anomaly slider.
    let nu = cos.clamp(-1.0, 1.0).acos().min(0.98 * limit);
    time_from_periapsis(mu, shape, nu).ok()
}

impl Playback {
    /// Starts at the spacecraft's current position.
    pub fn start(input: &OrbitInput, solution: &Solution) -> Option<Self> {
        let shape = solution.shape();
        let nu = solution.elements.true_anomaly();
        let mut time = time_from_periapsis(solution.mu, shape, nu).ok()?;
        // Restart an open orbit that is already past the end.
        if let Some(end) = open_orbit_end(solution.mu, shape)
            && time >= end * 0.999
        {
            time = -end;
        }
        Some(Self {
            time,
            written: *input,
        })
    }

    /// Advances by `seconds` of orbital time and writes the new true anomaly to
    /// `input`. Returns `false` when there is nothing further to animate.
    pub fn advance(&mut self, input: &mut OrbitInput, seconds: f64) -> bool {
        // The user changed something: carry on from what is now on screen.
        if *input != self.written {
            let Some(restarted) = input.solve().ok().and_then(|s| Self::start(input, &s)) else {
                return false;
            };
            *self = restarted;
        }
        let Ok(solution) = input.solve() else {
            return false;
        };
        let (mu, shape) = (solution.mu, solution.shape());
        let mut time = self.time + seconds;
        let mut running = true;
        if let Some(end) = open_orbit_end(mu, shape) {
            if time >= end {
                time = end;
                running = false;
            }
        } else if let Ok(period) = period(mu, shape) {
            time = time.rem_euclid(period);
        }
        let Ok(nu) = true_anomaly_at(mu, shape, time) else {
            return false;
        };
        self.time = time;
        input.true_anomaly_deg = nu.to_degrees();
        self.written = *input;
        running
    }
}
