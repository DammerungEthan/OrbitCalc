//! Orientation of the orbital plane in the reference frame.
//!
//! The reference frame has its origin at the focus, `+Z` normal to the reference
//! plane (the equator, or the ecliptic for the Sun) and `+X` along the reference
//! direction from which `Ω` is measured.
//!
//! The perifocal frame is carried into it by the 3-1-3 rotation
//! `R = R3(Ω)·R1(i)·R3(ω)`.

use super::orbital_elements::KeplerianElements;

/// Unit vectors of the orbit, expressed in the reference frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orientation {
    /// Towards periapsis (perifocal `+x`).
    pub periapsis: [f64; 3],
    /// 90° ahead of periapsis in the direction of motion (perifocal `+y`).
    pub ahead: [f64; 3],
    /// Orbit normal, along the angular momentum.
    pub normal: [f64; 3],
    /// Towards the ascending node. For equatorial orbits this is the direction
    /// given by `Ω`, which is then arbitrary.
    pub node: [f64; 3],
}

impl Orientation {
    /// A perifocal vector `[x, y]` in the reference frame.
    pub fn to_reference(&self, [x, y]: [f64; 2]) -> [f64; 3] {
        std::array::from_fn(|i| x * self.periapsis[i] + y * self.ahead[i])
    }

    /// A reference-frame vector seen in this orbital plane: its orthogonal
    /// projection, as perifocal `[x, y]`.
    pub fn project(&self, v: [f64; 3]) -> [f64; 2] {
        [self.periapsis, self.ahead].map(|axis| (0..3).map(|i| v[i] * axis[i]).sum())
    }
}

impl KeplerianElements {
    pub fn orientation(&self) -> Orientation {
        let (so, co) = self.raan().sin_cos();
        let (si, ci) = self.inclination().sin_cos();
        let (sw, cw) = self.argument_of_periapsis().sin_cos();
        Orientation {
            periapsis: [co * cw - so * sw * ci, so * cw + co * sw * ci, sw * si],
            ahead: [-co * sw - so * cw * ci, -so * sw + co * cw * ci, cw * si],
            normal: [so * si, -co * si, ci],
            node: [co, so, 0.0],
        }
    }
}
