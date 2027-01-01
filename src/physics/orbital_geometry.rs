//! Conic geometry. The focus (central body) is the origin of the perifocal
//! frame; `+x` points to periapsis and `+y` is 90° ahead in the direction of
//! motion.

use super::error::{OrbitError, checked};
use super::orbital_elements::OrbitShape;

impl OrbitShape {
    /// `r_p = p / (1 + e)`.
    pub fn periapsis(&self) -> f64 {
        self.semi_latus_rectum() / (1.0 + self.eccentricity())
    }

    /// `r_a = p / (1 − e)`; `None` for open orbits.
    pub fn apoapsis(&self) -> Option<f64> {
        let e = self.eccentricity();
        (e < 1.0).then(|| self.semi_latus_rectum() / (1.0 - e))
    }

    /// `a = p / (1 − e²)`; negative for hyperbolas, `None` for parabolas.
    pub fn semi_major_axis(&self) -> Option<f64> {
        let e = self.eccentricity();
        (e != 1.0).then(|| self.semi_latus_rectum() / ((1.0 - e) * (1.0 + e)))
    }

    /// `b = p / √|1 − e²|` (positive); `None` for parabolas.
    pub fn semi_minor_axis(&self) -> Option<f64> {
        let e = self.eccentricity();
        (e != 1.0).then(|| self.semi_latus_rectum() / ((1.0 - e) * (1.0 + e)).abs().sqrt())
    }

    /// Whether the periapsis lies inside a central body of radius
    /// `body_radius`, so the trajectory would hit its surface.
    pub fn hits_surface(&self, body_radius: f64) -> bool {
        self.periapsis() < body_radius
    }

    /// Orbit equation `r = p / (1 + e cos ν)`.
    pub fn radius(&self, nu: f64) -> Result<f64, OrbitError> {
        let nu = self.normalize_true_anomaly(nu)?;
        let r = self.semi_latus_rectum() / (1.0 + self.eccentricity() * nu.cos());
        checked("radius", r)
    }

    /// Point of the conic in the perifocal frame at curve parameter `u`, which
    /// increases along the direction of motion: the eccentric anomaly of an
    /// ellipse, the hyperbolic anomaly of a hyperbola, or `D = tan(ν/2)` of a
    /// parabola. `u = 0` is periapsis.
    pub fn point_at_parameter(&self, u: f64) -> [f64; 2] {
        let e = self.eccentricity();
        let p = self.semi_latus_rectum();
        if e == 1.0 {
            return [0.5 * p * (1.0 - u * u), p * u];
        }
        let a = p / ((1.0 - e) * (1.0 + e));
        let b = p / ((1.0 - e) * (1.0 + e)).abs().sqrt();
        if e < 1.0 {
            [a * (u.cos() - e), b * u.sin()]
        } else {
            // a < 0 here.
            [a * (u.cosh() - e), b * u.sinh()]
        }
    }

    /// Curve parameter `u ≥ 0` of [`Self::point_at_parameter`] where an open
    /// orbit is at distance `r` from the focus (0 inside the periapsis). For
    /// ellipses returns π, the whole half-curve.
    pub fn parameter_at_radius(&self, r: f64) -> f64 {
        let e = self.eccentricity();
        if e < 1.0 {
            std::f64::consts::PI
        } else if e == 1.0 {
            (2.0 * r / self.semi_latus_rectum() - 1.0).max(0.0).sqrt()
        } else {
            // r = |a|(e cosh H − 1)
            let a = self.semi_latus_rectum() / ((e - 1.0) * (e + 1.0));
            ((r / a + 1.0) / e).max(1.0).acosh()
        }
    }

    /// Position `[x, y]` in the perifocal frame, m.
    pub fn position_perifocal(&self, nu: f64) -> Result<[f64; 2], OrbitError> {
        let r = self.radius(nu)?;
        Ok([r * nu.cos(), r * nu.sin()])
    }
}
