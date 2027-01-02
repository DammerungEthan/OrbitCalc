//! Impulsive burns, one after another, with their total `Δv`.

use std::f64::consts::{PI, TAU};

use crate::i18n::Lang;
use crate::physics::error::OrbitError;
use crate::physics::orbital_period::{period, time_from_periapsis};
use crate::physics::transfers::Transfer;

use super::launch::with_velocity;
use super::orbit::{ErrorKind, Field, InputError, OrbitInput, SizeKind};

/// Where along the orbit a burn happens. The spacecraft coasts there first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BurnAt {
    Now,
    Periapsis,
    Apoapsis,
    /// Degrees.
    TrueAnomaly(f64),
}

/// An instant change of velocity, m/s, split along the motion (`prograde`),
/// along the orbit normal, and in the plane across the motion, outwards
/// (`radial`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burn {
    pub at: BurnAt,
    pub prograde: f64,
    pub normal: f64,
    pub radial: f64,
}

impl Burn {
    pub fn along(at: BurnAt, prograde: f64) -> Self {
        Self {
            at,
            prograde,
            normal: 0.0,
            radial: 0.0,
        }
    }

    pub fn delta_v(&self) -> f64 {
        self.prograde.hypot(self.normal).hypot(self.radial)
    }
}

/// One burn carried out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// Coasting before the burn, s.
    pub coast: f64,
    /// The orbit arrived on, with the spacecraft where it burns.
    pub before: OrbitInput,
    pub after: OrbitInput,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ManeuverError {
    /// An open orbit has no apoapsis and does not come back.
    Unreachable,
    Orbit(InputError),
}

impl ManeuverError {
    pub fn message(&self, lang: Lang) -> String {
        match self {
            Self::Unreachable => lang
                .pick(
                    "The spacecraft never gets to that point of this orbit.",
                    "La nave nunca llega a ese punto de esta órbita.",
                )
                .into(),
            Self::Orbit(error) => error.message(lang),
        }
    }
}

fn physics(error: OrbitError) -> ManeuverError {
    ManeuverError::Orbit(InputError {
        field: Field::Size,
        kind: ErrorKind::Physics(error),
    })
}

/// Coasts to the burn point and burns.
pub fn perform(input: &OrbitInput, burn: Burn) -> Result<Step, ManeuverError> {
    let orbit = ManeuverError::Orbit;
    let now = input.solve().map_err(orbit)?;
    let (mu, shape) = (now.mu, now.shape());
    let nu = match burn.at {
        BurnAt::Now => None,
        BurnAt::Periapsis => Some(0.0),
        BurnAt::Apoapsis if shape.apoapsis().is_some() => Some(PI),
        BurnAt::Apoapsis => return Err(ManeuverError::Unreachable),
        BurnAt::TrueAnomaly(degrees) => Some(
            shape
                .normalize_true_anomaly(degrees.to_radians())
                .map_err(|_| ManeuverError::Unreachable)?,
        ),
    };
    let mut coast = 0.0;
    let mut before = *input;
    if let Some(nu) = nu {
        let from = time_from_periapsis(mu, shape, now.elements.true_anomaly()).map_err(physics)?;
        let to = time_from_periapsis(mu, shape, nu).map_err(physics)?;
        if shape.eccentricity() < 1.0 {
            let period = period(mu, shape).map_err(physics)?;
            coast = (to - from).rem_euclid(period);
            // Already there, but for rounding: do not go round once more.
            if period - coast < 1e-6 * period {
                coast = 0.0;
            }
        } else {
            coast = to - from;
            if coast < -1e-3 {
                return Err(ManeuverError::Unreachable);
            }
            coast = coast.max(0.0);
        }
        before.true_anomaly_deg = nu.to_degrees();
    }

    let solution = before.solve().map_err(orbit)?;
    let state = solution.elements.state_vector(mu).map_err(physics)?;
    let unit = |v: [f64; 3]| {
        let norm = v[0].hypot(v[1]).hypot(v[2]);
        v.map(|x| x / norm)
    };
    let prograde = unit(state.velocity);
    let normal = solution.elements.orientation().normal;
    // prograde × normal: outwards.
    let radial = [
        prograde[1] * normal[2] - prograde[2] * normal[1],
        prograde[2] * normal[0] - prograde[0] * normal[2],
        prograde[0] * normal[1] - prograde[1] * normal[0],
    ];
    let velocity = std::array::from_fn(|i| {
        state.velocity[i]
            + burn.prograde * prograde[i]
            + burn.normal * normal[i]
            + burn.radial * radial[i]
    });
    let after = with_velocity(&before, &solution, velocity).map_err(orbit)?;
    Ok(Step {
        coast,
        before,
        after,
    })
}

/// Carries out the burns in order. A failure says which burn, counted from 0.
pub fn run(start: &OrbitInput, burns: &[Burn]) -> Result<Vec<Step>, (usize, ManeuverError)> {
    let mut orbit = *start;
    burns
        .iter()
        .enumerate()
        .map(|(index, burn)| {
            let step = perform(&orbit, *burn).map_err(|error| (index, error))?;
            orbit = step.after;
            Ok(step)
        })
        .collect()
}

pub fn total_delta_v(burns: &[Burn]) -> f64 {
    burns.iter().map(Burn::delta_v).sum()
}

/// The list of burns with its history, to undo and redo.
#[derive(Debug, Clone)]
pub struct Plan {
    history: Vec<Vec<Burn>>,
    at: usize,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            history: vec![Vec::new()],
            at: 0,
        }
    }
}

impl Plan {
    pub fn burns(&self) -> &[Burn] {
        &self.history[self.at]
    }

    /// Replaces the list. What could be redone is lost.
    pub fn set(&mut self, burns: Vec<Burn>) {
        if burns != self.burns() {
            self.history.truncate(self.at + 1);
            self.history.push(burns);
            self.at += 1;
        }
    }

    pub fn can_undo(&self) -> bool {
        self.at > 0
    }

    pub fn can_redo(&self) -> bool {
        self.at + 1 < self.history.len()
    }

    pub fn undo(&mut self) {
        self.at = self.at.saturating_sub(1);
    }

    pub fn redo(&mut self) {
        if self.can_redo() {
            self.at += 1;
        }
    }
}

/// The circular orbit of `radius_km` in the plane of `like`, with the
/// spacecraft where `like` has its argument of latitude.
pub fn circular_start(like: &OrbitInput, radius_km: f64) -> OrbitInput {
    let latitude = like.argument_of_periapsis_deg + like.true_anomaly_deg;
    OrbitInput {
        size_kind: SizeKind::SemiMajorAxis,
        size_km: radius_km,
        eccentricity: 0.0,
        argument_of_periapsis_deg: 0.0,
        true_anomaly_deg: latitude.to_radians().rem_euclid(TAU).to_degrees(),
        ..*like
    }
}

/// The burns that fly `transfer` from a circular orbit.
pub fn transfer_burns(transfer: &Transfer) -> Vec<Burn> {
    // The first burn puts the spacecraft on an apsis; the rest alternate.
    let raising = transfer.burns.first().is_some_and(|dv| *dv >= 0.0);
    let second = if raising {
        BurnAt::Apoapsis
    } else {
        BurnAt::Periapsis
    };
    let points = [BurnAt::Now, second, BurnAt::Periapsis];
    transfer
        .burns
        .iter()
        .zip(points)
        .map(|(dv, at)| Burn::along(at, *dv))
        .collect()
}
