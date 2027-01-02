//! Conversion between the classical elements and the state vector: position and
//! velocity in the reference frame of [`super::orientation`].

use std::f64::consts::PI;

use super::constants::{NEAR_PARABOLIC_TOLERANCE, SINGULARITY_TOLERANCE};
use super::error::{OrbitError, checked, finite, positive};
use super::orbital_elements::{KeplerianElements, OrbitShape};
use super::orbital_velocity::velocity_perifocal;

/// Position (m) and velocity (m/s) relative to the central body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateVector {
    pub position: [f64; 3],
    pub velocity: [f64; 3],
}

impl KeplerianElements {
    /// Where the orbiting body is and how it moves.
    pub fn state_vector(&self, mu: f64) -> Result<StateVector, OrbitError> {
        let (shape, nu) = (self.shape(), self.true_anomaly());
        let frame = self.orientation();
        Ok(StateVector {
            position: frame.to_reference(shape.position_perifocal(nu)?),
            velocity: frame.to_reference(velocity_perifocal(mu, shape, nu)?),
        })
    }

    /// The orbit through a state vector.
    ///
    /// Angles without physical meaning are set to zero: `Ω` of an equatorial
    /// orbit, whose `ω` is then measured from `+X`, and `ω` of a circular one,
    /// whose `ν` is then measured from the node. An eccentricity within
    /// [`NEAR_PARABOLIC_TOLERANCE`] of 1 is taken to be exactly parabolic.
    ///
    /// Motion along a straight line through the central body is rejected: it has
    /// no orbital plane. So is motion so close to that line that `e` cannot be
    /// told from 1 although the speed is not the escape speed.
    pub fn from_state_vector(mu: f64, state: StateVector) -> Result<Self, OrbitError> {
        positive("gravitational parameter", mu)?;
        for x in state.position {
            finite("position", x)?;
        }
        for x in state.velocity {
            finite("velocity", x)?;
        }
        let (r, v) = (state.position, state.velocity);
        let radius = positive("radius", norm(r))?;
        let speed = checked("speed", norm(v))?;

        let h = cross(r, v);
        let h_norm = checked("specific angular momentum", norm(h))?;
        // h/(r·v) is the sine of the angle between position and velocity.
        if h_norm <= SINGULARITY_TOLERANCE * radius * speed {
            return Err(OrbitError::Rectilinear);
        }

        // e = (v × h)/μ − r/|r|, which points to periapsis.
        let v_cross_h = cross(v, h);
        let e_vector: [f64; 3] = std::array::from_fn(|i| v_cross_h[i] / mu - r[i] / radius);
        let mut e = checked("eccentricity", norm(e_vector))?;
        if e < SINGULARITY_TOLERANCE {
            e = 0.0;
        } else if (e - 1.0).abs() < NEAR_PARABOLIC_TOLERANCE {
            // e is also this close to 1 on an almost straight path with any
            // energy; only at escape speed is it a parabola.
            let energy_ratio = (speed / mu) * (speed * radius) - 2.0;
            if energy_ratio.abs() >= NEAR_PARABOLIC_TOLERANCE {
                return Err(OrbitError::Rectilinear);
            }
            e = 1.0;
        }

        let in_plane = h[0].hypot(h[1]);
        let equatorial = in_plane < SINGULARITY_TOLERANCE * h_norm;
        let (inclination, raan) = if equatorial {
            (if h[2] > 0.0 { 0.0 } else { PI }, 0.0)
        } else {
            // The node is along z × h = (−h_y, h_x, 0).
            (in_plane.atan2(h[2]), h[0].atan2(-h[1]))
        };

        // Axes of the orbital plane: the node and 90° ahead of it.
        let node = [raan.cos(), raan.sin(), 0.0];
        let ahead = cross(h.map(|x| x / h_norm), node);
        let angle_from_node = |x: [f64; 3]| dot(x, ahead).atan2(dot(x, node));
        let argument = if e == 0.0 {
            0.0
        } else {
            angle_from_node(e_vector)
        };

        // p = h²/μ, ordered so that h² cannot overflow on its own.
        let p = checked("semi-latus rectum", h_norm * (h_norm / mu))?;
        let shape = OrbitShape::from_periapsis(p / (1.0 + e), e)?;
        Self::new(
            shape,
            inclination,
            raan,
            argument,
            angle_from_node(r) - argument,
        )
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: [f64; 3]) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}
