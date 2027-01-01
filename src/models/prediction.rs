//! Where the spacecraft will be, and when things will happen to it.
//!
//! Times are seconds counted from the spacecraft's current position (the true
//! anomaly in the input). Everything here is ideal two-body motion: it is exact
//! within that model and ignores every perturbation.

use std::f64::consts::PI;

use crate::physics::orbital_period::{time_from_periapsis, true_anomaly_at};
use crate::physics::orbital_velocity::speed_at;
use crate::physics::{ConicKind, OrbitError};

use super::orbit::Solution;

/// The state of the spacecraft at some time ahead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prediction {
    /// Seconds from now.
    pub after: f64,
    /// Radians.
    pub true_anomaly: f64,
    /// Distance from the focus, m.
    pub radius: f64,
    /// `None` when the body's radius is unknown.
    pub altitude: Option<f64>,
    /// m/s.
    pub speed: f64,
    /// Position in the reference frame, m.
    pub position: [f64; 3],
    /// Angle above the reference plane, radians.
    pub latitude: f64,
    /// Angle around `+Z` from `+X` in the reference frame, radians in
    /// `[0, 2π)`. This is not a longitude on the rotating body.
    pub longitude: f64,
    /// Whole revolutions completed since now; `None` for open orbits.
    pub revolutions: Option<f64>,
    /// The trajectory hits the body before this time, so this state is only
    /// what the orbit would do if the body were not there.
    pub after_impact: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Periapsis,
    Apoapsis,
    AscendingNode,
    DescendingNode,
    /// Reaching a chosen distance while moving away from the body.
    Climbing,
    /// Reaching a chosen distance while approaching the body.
    Descending,
    Impact,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub kind: EventKind,
    /// Seconds from now until the next time it happens.
    pub after: f64,
    pub true_anomaly: f64,
    /// Distance from the focus then, m.
    pub radius: f64,
}

/// Seconds from now until the spacecraft is next at true anomaly `nu`; `None`
/// if an open orbit never gets there or already has.
pub fn time_until(solution: &Solution, nu: f64) -> Option<f64> {
    let shape = solution.shape();
    let nu = shape.normalize_true_anomaly(nu).ok()?;
    let now = time_from_periapsis(solution.mu, shape, solution.elements.true_anomaly()).ok()?;
    let then = time_from_periapsis(solution.mu, shape, nu).ok()?;
    let wait = then - now;
    match solution.period {
        Some(period) => {
            let wait = wait.rem_euclid(period);
            // Rounding must not turn "now" into "a whole revolution away".
            Some(if period - wait < 1e-9 * period {
                0.0
            } else {
                wait
            })
        }
        None => (wait >= -1e-6).then_some(wait.max(0.0)),
    }
}

fn event(solution: &Solution, kind: EventKind, nu: f64) -> Option<Event> {
    Some(Event {
        kind,
        after: time_until(solution, nu)?,
        true_anomaly: nu,
        radius: solution.shape().radius(nu).ok()?,
    })
}

/// When the trajectory first reaches the body's surface, if it does.
pub fn impact(solution: &Solution) -> Option<Event> {
    let radius = solution.body_radius?;
    // Already below the surface.
    if solution.radius <= radius {
        return Some(Event {
            kind: EventKind::Impact,
            after: 0.0,
            true_anomaly: solution.elements.true_anomaly(),
            radius: solution.radius,
        });
    }
    all_crossings(solution, radius)
        .into_iter()
        .find(|e| e.kind == EventKind::Descending)
        .map(|e| Event {
            kind: EventKind::Impact,
            ..e
        })
}

/// Drops what would only happen after the spacecraft has hit the body.
fn before_impact(solution: &Solution, mut events: Vec<Event>) -> Vec<Event> {
    if let Some(hit) = impact(solution) {
        events.retain(|e| e.after <= hit.after);
    }
    events
}

/// The next times the spacecraft is at distance `radius` from the focus,
/// soonest first. Empty if the orbit never is before any impact, or is a circle.
pub fn crossings(solution: &Solution, radius: f64) -> Vec<Event> {
    before_impact(solution, all_crossings(solution, radius))
}

/// [`crossings`] of the ideal orbit, as if the body were not there.
fn all_crossings(solution: &Solution, radius: f64) -> Vec<Event> {
    let shape = solution.shape();
    let e = shape.eccentricity();
    if shape.kind() == ConicKind::Circular || !(radius.is_finite() && radius > 0.0) {
        return Vec::new();
    }
    let cos = (shape.semi_latus_rectum() / radius - 1.0) / e;
    if cos.abs() > 1.0 + 1e-12 {
        return Vec::new();
    }
    let nu = cos.clamp(-1.0, 1.0).acos();
    let mut events: Vec<Event> = [(EventKind::Climbing, nu), (EventKind::Descending, -nu)]
        .into_iter()
        .filter_map(|(kind, nu)| event(solution, kind, nu))
        .collect();
    events.sort_by(|a, b| a.after.total_cmp(&b.after));
    events
}

/// The next apsides, nodes and impact, soonest first. Nothing after an impact.
pub fn upcoming_events(solution: &Solution) -> Vec<Event> {
    let shape = solution.shape();
    let mut candidates = Vec::new();
    if shape.kind() != ConicKind::Circular {
        candidates.push((EventKind::Periapsis, 0.0));
        if shape.eccentricity() < 1.0 {
            candidates.push((EventKind::Apoapsis, PI));
        }
    }
    let elements = solution.elements;
    if elements.inclination().sin() > 1e-8 {
        let argument = elements.argument_of_periapsis();
        candidates.push((EventKind::AscendingNode, -argument));
        candidates.push((EventKind::DescendingNode, PI - argument));
    }
    let mut events: Vec<Event> = candidates
        .into_iter()
        .filter_map(|(kind, nu)| event(solution, kind, nu))
        .chain(impact(solution))
        .collect();
    events.sort_by(|a, b| a.after.total_cmp(&b.after));
    before_impact(solution, events)
}

/// The state `after` seconds from now. Negative values look into the past.
pub fn predict(solution: &Solution, after: f64) -> Result<Prediction, OrbitError> {
    if !after.is_finite() {
        return Err(OrbitError::NotFinite { name: "time" });
    }
    let (mu, shape) = (solution.mu, solution.shape());
    let now = time_from_periapsis(mu, shape, solution.elements.true_anomaly())?;
    let nu = true_anomaly_at(mu, shape, now + after)?;
    let radius = shape.radius(nu)?;
    let position = solution
        .elements
        .orientation()
        .to_reference(shape.position_perifocal(nu)?);
    Ok(Prediction {
        after,
        true_anomaly: nu,
        radius,
        altitude: solution.body_radius.map(|body| radius - body),
        speed: speed_at(mu, shape, nu)?,
        position,
        latitude: (position[2] / radius).clamp(-1.0, 1.0).asin(),
        longitude: position[1]
            .atan2(position[0])
            .rem_euclid(std::f64::consts::TAU),
        revolutions: solution.period.map(|period| (after / period).floor()),
        after_impact: impact(solution).is_some_and(|hit| after > hit.after),
    })
}
