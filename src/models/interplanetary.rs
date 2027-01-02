//! A transfer between two planets: Lambert's problem between their positions.

use crate::physics::ephemeris::{Date, planet_state};
use crate::physics::lambert::lambert;
use crate::physics::{BodyId, OrbitError};

/// Years for which the planetary elements are fitted.
pub const YEARS: std::ops::RangeInclusive<i32> = 1800..=2050;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trip {
    pub from: BodyId,
    pub to: BodyId,
    pub departure: Date,
    pub days: f64,
    /// Altitude of the circular parking orbit left behind, m.
    pub parking_altitude: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    /// Hyperbolic excess speeds, m/s.
    pub departure_excess: f64,
    pub arrival_excess: f64,
    /// `Δv` to leave the parking orbit onto the transfer, m/s.
    pub injection: f64,
    /// Heliocentric positions at departure and arrival, m.
    pub from: [f64; 3],
    pub to: [f64; 3],
    /// Points of the transfer arc, m.
    pub arc: Vec<[f64; 3]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TripError {
    SamePlanet,
    BadDate,
    NoTransfer,
}

pub fn fly(trip: Trip) -> Result<Flight, TripError> {
    let Trip {
        from,
        to,
        departure,
        days,
        parking_altitude,
    } = trip;
    if from == to {
        return Err(TripError::SamePlanet);
    }
    let start = departure.julian_day();
    let arrival = start + days;
    let years_end = Date {
        year: *YEARS.end() + 1,
        month: 1,
        day: 1,
    };
    if !departure.is_valid()
        || !YEARS.contains(&departure.year)
        || !(days > 0.0 && arrival < years_end.julian_day())
    {
        return Err(TripError::BadDate);
    }
    let sun = BodyId::Sun.data().mu;
    let fail = |_: OrbitError| TripError::NoTransfer;
    let first = planet_state(from, start, sun).map_err(fail)?;
    let last = planet_state(to, arrival, sun).map_err(fail)?;
    let arc = lambert(sun, first.position, last.position, days * 86_400.0).map_err(fail)?;
    let excess = |a: [f64; 3], b: [f64; 3]| {
        let d: [f64; 3] = std::array::from_fn(|i| a[i] - b[i]);
        d[0].hypot(d[1]).hypot(d[2])
    };
    let departure_excess = excess(arc.departure, first.velocity);
    let planet = from.data();
    let radius = planet.radius + parking_altitude.max(0.0);
    let circular2 = planet.mu / radius;
    let injection = (departure_excess.powi(2) + 2.0 * circular2).sqrt() - circular2.sqrt();

    // The arc, followed from its first state.
    let state = crate::physics::state_vector::StateVector {
        position: first.position,
        velocity: arc.departure,
    };
    let orbit = crate::physics::KeplerianElements::from_state_vector(sun, state).map_err(fail)?;
    let shape = orbit.shape();
    let began =
        crate::physics::orbital_period::time_from_periapsis(sun, shape, orbit.true_anomaly())
            .map_err(fail)?;
    let frame = orbit.orientation();
    let points = (0..=120)
        .map(|k| {
            let time = began + days * 86_400.0 * f64::from(k) / 120.0;
            let nu = crate::physics::orbital_period::true_anomaly_at(sun, shape, time)?;
            Ok(frame.to_reference(shape.position_perifocal(nu)?))
        })
        .collect::<Result<_, OrbitError>>()
        .map_err(fail)?;

    Ok(Flight {
        departure_excess,
        arrival_excess: excess(arc.arrival, last.velocity),
        injection,
        from: first.position,
        to: last.position,
        arc: points,
    })
}
