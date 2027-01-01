//! Shape and orientation of a Keplerian orbit, with validation.

use std::f64::consts::{PI, TAU};

use super::constants::{NEAR_PARABOLIC_TOLERANCE, SINGULARITY_TOLERANCE};
use super::error::{OrbitError, checked, finite, positive};

/// Type of conic section. A circle is an ellipse with `e ≈ 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConicKind {
    Circular,
    Elliptic,
    Parabolic,
    Hyperbolic,
}

/// Size and shape of an orbit: semi-latus rectum `p` and eccentricity `e`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitShape {
    p: f64,
    e: f64,
}

impl OrbitShape {
    /// Ellipse (`a > 0`, `e < 1`) or hyperbola (`a < 0`, `e > 1`), using
    /// `p = a(1 − e²)`.
    pub fn from_semi_major_axis(a: f64, e: f64) -> Result<Self, OrbitError> {
        finite("semi-major axis", a)?;
        check_eccentricity(e)?;
        if e == 1.0 {
            return Err(OrbitError::ParabolaNeedsPeriapsis);
        }
        if a == 0.0 || (a > 0.0) != (e < 1.0) {
            return Err(OrbitError::SemiMajorAxisSign { a, e });
        }
        // (1−e)(1+e) loses less precision than 1−e² when e is close to 1.
        Self::new(a * ((1.0 - e) * (1.0 + e)), e)
    }

    /// Any conic from its periapsis distance: `p = r_p(1 + e)`.
    pub fn from_periapsis(periapsis: f64, e: f64) -> Result<Self, OrbitError> {
        positive("periapsis distance", periapsis)?;
        check_eccentricity(e)?;
        Self::new(periapsis * (1.0 + e), e)
    }

    /// Ellipse from periapsis and apoapsis distances:
    /// `e = (r_a − r_p)/(r_a + r_p)`, `p = 2 r_p r_a/(r_p + r_a)`.
    pub fn from_apsides(periapsis: f64, apoapsis: f64) -> Result<Self, OrbitError> {
        positive("periapsis distance", periapsis)?;
        positive("apoapsis distance", apoapsis)?;
        if apoapsis < periapsis {
            return Err(OrbitError::ApsidesOrder {
                periapsis,
                apoapsis,
            });
        }
        let sum = checked("sum of apsides", periapsis + apoapsis)?;
        let e = (apoapsis - periapsis) / sum;
        check_eccentricity(e)?;
        Self::new(2.0 * periapsis * (apoapsis / sum), e)
    }

    fn new(p: f64, e: f64) -> Result<Self, OrbitError> {
        let p = checked("semi-latus rectum", p)?;
        Ok(Self {
            p: positive("semi-latus rectum", p)?,
            e,
        })
    }

    /// Semi-latus rectum `p`, m.
    pub fn semi_latus_rectum(&self) -> f64 {
        self.p
    }

    pub fn eccentricity(&self) -> f64 {
        self.e
    }

    pub fn kind(&self) -> ConicKind {
        if self.e < SINGULARITY_TOLERANCE {
            ConicKind::Circular
        } else if self.e < 1.0 {
            ConicKind::Elliptic
        } else if self.e == 1.0 {
            ConicKind::Parabolic
        } else {
            ConicKind::Hyperbolic
        }
    }

    /// Supremum of `|ν|` for open orbits, `acos(−1/e)`; `None` for ellipses.
    pub fn true_anomaly_limit(&self) -> Option<f64> {
        (self.e >= 1.0).then(|| (-1.0 / self.e).acos())
    }

    /// Validates a true anomaly and normalises it: `[0, 2π)` for ellipses,
    /// `(−π, π]` for open orbits.
    pub fn normalize_true_anomaly(&self, nu: f64) -> Result<f64, OrbitError> {
        finite("true anomaly", nu)?;
        let Some(limit) = self.true_anomaly_limit() else {
            return Ok(wrap_tau(nu));
        };
        let nu = wrap_pi(nu);
        // 1 + e·cos ν → 0 at the asymptote, where the radius is infinite.
        if nu.abs() < limit && 1.0 + self.e * nu.cos() > 1e-12 {
            Ok(nu)
        } else {
            Err(OrbitError::UnreachableTrueAnomaly { nu, limit })
        }
    }
}

fn check_eccentricity(e: f64) -> Result<(), OrbitError> {
    finite("eccentricity", e)?;
    if e < 0.0 {
        Err(OrbitError::NegativeEccentricity(e))
    } else if e != 1.0 && (e - 1.0).abs() < NEAR_PARABOLIC_TOLERANCE {
        Err(OrbitError::NearParabolic(e))
    } else {
        Ok(())
    }
}

/// Wraps an angle to `[0, 2π)`.
pub(crate) fn wrap_tau(angle: f64) -> f64 {
    let wrapped = angle.rem_euclid(TAU);
    // rem_euclid can round up to exactly 2π for tiny negative inputs.
    if wrapped < TAU { wrapped } else { 0.0 }
}

/// Wraps an angle to `(−π, π]`.
pub(crate) fn wrap_pi(angle: f64) -> f64 {
    let wrapped = wrap_tau(angle);
    if wrapped > PI { wrapped - TAU } else { wrapped }
}

/// A combination of elements that leaves an angle without physical meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Singularity {
    /// Circular orbit: `ω` (and the origin of `ν`) is arbitrary.
    PeriapsisUndefined,
    /// Equatorial orbit: `Ω` is arbitrary.
    AscendingNodeUndefined,
}

/// The six classical elements. Angles in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeplerianElements {
    shape: OrbitShape,
    inclination: f64,
    raan: f64,
    argument_of_periapsis: f64,
    true_anomaly: f64,
}

impl KeplerianElements {
    /// `inclination` must be in `[0, π]`; `raan` (Ω) and
    /// `argument_of_periapsis` (ω) are wrapped to `[0, 2π)`.
    pub fn new(
        shape: OrbitShape,
        inclination: f64,
        raan: f64,
        argument_of_periapsis: f64,
        true_anomaly: f64,
    ) -> Result<Self, OrbitError> {
        finite("inclination", inclination)?;
        if !(0.0..=PI).contains(&inclination) {
            return Err(OrbitError::InclinationOutOfRange(inclination));
        }
        finite("longitude of ascending node", raan)?;
        finite("argument of periapsis", argument_of_periapsis)?;
        Ok(Self {
            shape,
            inclination,
            raan: wrap_tau(raan),
            argument_of_periapsis: wrap_tau(argument_of_periapsis),
            true_anomaly: shape.normalize_true_anomaly(true_anomaly)?,
        })
    }

    pub fn shape(&self) -> OrbitShape {
        self.shape
    }

    pub fn inclination(&self) -> f64 {
        self.inclination
    }

    pub fn raan(&self) -> f64 {
        self.raan
    }

    pub fn argument_of_periapsis(&self) -> f64 {
        self.argument_of_periapsis
    }

    pub fn true_anomaly(&self) -> f64 {
        self.true_anomaly
    }

    pub fn singularities(&self) -> Vec<Singularity> {
        let mut found = Vec::new();
        if self.shape.kind() == ConicKind::Circular {
            found.push(Singularity::PeriapsisUndefined);
        }
        if self.inclination.sin().abs() < SINGULARITY_TOLERANCE {
            found.push(Singularity::AscendingNodeUndefined);
        }
        found
    }
}
