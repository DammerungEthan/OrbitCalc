//! Approximate positions of the planets, and calendar dates.
//!
//! Keplerian elements and their rates from JPL, "Approximate Positions of the
//! Planets", table 1, valid 1800–2050
//! (<https://ssd.jpl.nasa.gov/planets/approx_pos.html>, retrieved 2027-01-01).
//! Frame: the mean ecliptic and equinox of J2000. Errors are up to some
//! thousands of kilometres for the inner planets and far more for the outer.

use super::anomalies::{solve_kepler_elliptic, true_from_eccentric};
use super::celestial_bodies::BodyId;
use super::error::OrbitError;
use super::orbital_elements::{KeplerianElements, OrbitShape};
use super::state_vector::StateVector;

/// Astronomical unit, m (IAU 2012).
pub const AU: f64 = 149_597_870_700.0;

/// Julian day of J2000.0.
const J2000: f64 = 2_451_545.0;

/// `[a (au), e, I, L, ϖ, Ω (degrees)]` at J2000, then per Julian century.
fn elements(planet: BodyId) -> Option<([f64; 6], [f64; 6])> {
    Some(match planet {
        BodyId::Sun | BodyId::Moon => return None,
        BodyId::Mercury => (
            [
                0.38709927,
                0.20563593,
                7.00497902,
                252.25032350,
                77.45779628,
                48.33076593,
            ],
            [
                0.00000037,
                0.00001906,
                -0.00594749,
                149472.67411175,
                0.16047689,
                -0.12534081,
            ],
        ),
        BodyId::Venus => (
            [
                0.72333566,
                0.00677672,
                3.39467605,
                181.97909950,
                131.60246718,
                76.67984255,
            ],
            [
                0.00000390,
                -0.00004107,
                -0.00078890,
                58517.81538729,
                0.00268329,
                -0.27769418,
            ],
        ),
        // The Earth–Moon barycentre.
        BodyId::Earth => (
            [
                1.00000261,
                0.01671123,
                -0.00001531,
                100.46457166,
                102.93768193,
                0.0,
            ],
            [
                0.00000562,
                -0.00004392,
                -0.01294668,
                35999.37244981,
                0.32327364,
                0.0,
            ],
        ),
        BodyId::Mars => (
            [
                1.52371034,
                0.09339410,
                1.84969142,
                -4.55343205,
                -23.94362959,
                49.55953891,
            ],
            [
                0.00001847,
                0.00007882,
                -0.00813131,
                19140.30268499,
                0.44441088,
                -0.29257343,
            ],
        ),
        BodyId::Jupiter => (
            [
                5.20288700,
                0.04838624,
                1.30439695,
                34.39644051,
                14.72847983,
                100.47390909,
            ],
            [
                -0.00011607,
                -0.00013253,
                -0.00183714,
                3034.74612775,
                0.21252668,
                0.20469106,
            ],
        ),
        BodyId::Saturn => (
            [
                9.53667594,
                0.05386179,
                2.48599187,
                49.95424423,
                92.59887831,
                113.66242448,
            ],
            [
                -0.00125060,
                -0.00050991,
                0.00193609,
                1222.49362201,
                -0.41897216,
                -0.28867794,
            ],
        ),
        BodyId::Uranus => (
            [
                19.18916464,
                0.04725744,
                0.77263783,
                313.23810451,
                170.95427630,
                74.01692503,
            ],
            [
                -0.00196176,
                -0.00004397,
                -0.00242939,
                428.48202785,
                0.40805281,
                0.04240589,
            ],
        ),
        BodyId::Neptune => (
            [
                30.06992276,
                0.00859048,
                1.77004347,
                -55.12002969,
                44.96476227,
                131.78422574,
            ],
            [
                0.00026291,
                0.00005105,
                0.00035372,
                218.45945325,
                -0.32241464,
                -0.00508664,
            ],
        ),
    })
}

/// A day of the Gregorian calendar, at 0 h.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn is_valid(self) -> bool {
        let leap = self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0);
        let days = match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => 28 + u32::from(leap),
            _ => 0,
        };
        (1..=days).contains(&self.day)
    }

    /// Julian day at 0 h (Fliegel and Van Flandern).
    pub fn julian_day(self) -> f64 {
        let (y, m, d) = (
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        );
        let shift = (m - 14) / 12;
        let noon = d - 32_075 + 1461 * (y + 4800 + shift) / 4 + 367 * (m - 2 - shift * 12) / 12
            - 3 * ((y + 4900 + shift) / 100) / 4;
        noon as f64 - 0.5
    }
}

/// Heliocentric position and velocity of a planet. `sun_mu` is the Sun's `μ`.
pub fn planet_state(
    planet: BodyId,
    julian_day: f64,
    sun_mu: f64,
) -> Result<StateVector, OrbitError> {
    let (at_epoch, per_century) = elements(planet).ok_or(OrbitError::NoTransfer)?;
    let centuries = (julian_day - J2000) / 36_525.0;
    let [a, e, i, l, peri, node]: [f64; 6] =
        std::array::from_fn(|k| at_epoch[k] + per_century[k] * centuries);
    let mean = (l - peri).to_radians();
    let nu = true_from_eccentric(solve_kepler_elliptic(mean, e)?, e);
    let mut argument = (peri - node).to_radians();
    let mut node = node.to_radians();
    let mut inclination = i.to_radians();
    // A slightly negative tilt is the opposite node with a positive one.
    if inclination < 0.0 {
        inclination = -inclination;
        node += std::f64::consts::PI;
        argument -= std::f64::consts::PI;
    }
    let shape = OrbitShape::from_semi_major_axis(a * AU, e)?;
    KeplerianElements::new(shape, inclination, node, argument, nu)?.state_vector(sun_mu)
}
