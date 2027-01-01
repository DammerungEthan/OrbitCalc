//! Well-known orbits around the Earth.

use super::{CentralChoice, OrbitInput, SizeKind};
use crate::physics::BodyId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Example {
    Leo,
    Geo,
    Molniya,
    SunSynchronous,
    Escape,
}

impl Example {
    pub const ALL: [Self; 5] = [
        Self::Leo,
        Self::Geo,
        Self::Molniya,
        Self::SunSynchronous,
        Self::Escape,
    ];

    /// English name; translate with [`crate::i18n::Lang::term`].
    pub fn name(self) -> &'static str {
        match self {
            Self::Leo => "Low Earth orbit (LEO)",
            Self::Geo => "Geostationary (GEO)",
            Self::Molniya => "Molniya",
            Self::SunSynchronous => "Sun-synchronous",
            Self::Escape => "Earth escape",
        }
    }

    /// The orbit, starting at periapsis. The two-body model does not include
    /// the J2 drift that makes the Sun-synchronous and Molniya choices useful.
    pub fn input(self) -> OrbitInput {
        let earth = BodyId::Earth.data().radius / 1e3;
        // (size kind, km, e, i, ω)
        let (size_kind, size_km, eccentricity, inclination_deg, argp) = match self {
            Self::Leo => (SizeKind::SemiMajorAxis, earth + 400.0, 0.0, 51.6, 0.0),
            Self::Geo => (SizeKind::SemiMajorAxis, 42_164.17, 0.0, 0.0, 0.0),
            Self::Molniya => (SizeKind::SemiMajorAxis, 26_561.8, 0.74, 63.4, 270.0),
            Self::SunSynchronous => (SizeKind::SemiMajorAxis, earth + 700.0, 0.0, 98.19, 0.0),
            Self::Escape => (SizeKind::Periapsis, earth + 300.0, 1.2, 28.5, 0.0),
        };
        OrbitInput {
            central: CentralChoice::Body(BodyId::Earth),
            size_kind,
            size_km,
            eccentricity,
            inclination_deg,
            raan_deg: 0.0,
            argument_of_periapsis_deg: argp,
            true_anomaly_deg: 0.0,
            ..OrbitInput::default()
        }
    }
}
