//! Reference data for the predefined central bodies.
//!
//! * `mu`: JPL DE440 and satellite ephemerides. Values are for the **body
//!   alone**, not the planet plus its moons.
//! * Planet radii and rotation periods: JPL "Planetary Physical Parameters".
//! * Sun and Moon radii and rotation periods: NASA NSSDC fact sheets.
//!
//! Retrieved 2027-01-01.

use super::constants::{GRAVITATIONAL_CONSTANT, SECONDS_PER_DAY};
use super::error::{OrbitError, checked, positive};

const JPL_ASTRO: &str = "https://ssd.jpl.nasa.gov/astro_par.html";
const JPL_SATS: &str = "https://ssd.jpl.nasa.gov/sats/phys_par/";
const JPL_PLANETS: &str = "https://ssd.jpl.nasa.gov/planets/phys_par.html";
const NSSDC_SUN: &str = "https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html";
const NSSDC_MOON: &str = "https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html";

/// Identifier of a predefined body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum BodyId {
    Sun,
    Mercury,
    Venus,
    Earth,
    Moon,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}

/// Physical properties of a predefined body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CelestialBody {
    pub id: BodyId,
    pub name: &'static str,
    /// Gravitational parameter, m³/s².
    pub mu: f64,
    /// Equatorial radius in metres (volumetric mean radius for the Sun).
    pub radius: f64,
    /// Sidereal rotation period in seconds; negative means retrograde.
    /// For the Sun this is the period at 16° latitude.
    pub rotation_period: f64,
    pub mu_source: &'static str,
    /// Source of the radius and rotation period.
    pub physical_source: &'static str,
}

impl CelestialBody {
    /// Mass in kg, derived as `μ / G`. Less precise than `μ` because of the
    /// uncertainty in `G`.
    pub fn mass(&self) -> f64 {
        self.mu / GRAVITATIONAL_CONSTANT
    }
}

/// Gravitational parameter of a custom body from its mass: `μ = G·M`.
pub fn mu_from_mass(mass_kg: f64) -> Result<f64, OrbitError> {
    let mass = positive("central-body mass", mass_kg)?;
    let mu = checked("gravitational parameter", GRAVITATIONAL_CONSTANT * mass)?;
    positive("gravitational parameter", mu)
}

macro_rules! body {
    ($id:ident, $mu:expr, $radius:expr, $days:expr, $mu_src:expr, $src:expr) => {
        CelestialBody {
            id: BodyId::$id,
            name: stringify!($id),
            mu: $mu,
            radius: $radius,
            rotation_period: $days * SECONDS_PER_DAY,
            mu_source: $mu_src,
            physical_source: $src,
        }
    };
}

/// All predefined bodies, in the order of [`BodyId`].
#[rustfmt::skip]
pub const BODIES: [CelestialBody; 10] = [
    body!(Sun, 1.327_124_400_412_794_2e20, 695_700e3, 609.12 / 24.0, JPL_ASTRO, NSSDC_SUN),
    body!(Mercury, 22_031.868_551e9, 2_440.53e3, 58.6462, JPL_ASTRO, JPL_PLANETS),
    body!(Venus, 324_858.592e9, 6_051.8e3, -243.018, JPL_ASTRO, JPL_PLANETS),
    body!(Earth, 398_600.435_507e9, 6_378.136_6e3, 0.997_269_68, JPL_ASTRO, JPL_PLANETS),
    body!(Moon, 4_902.800_118e9, 1_738.1e3, 655.720 / 24.0, JPL_ASTRO, NSSDC_MOON),
    body!(Mars, 42_828.373_62e9, 3_396.19e3, 1.025_956_76, JPL_SATS, JPL_PLANETS),
    body!(Jupiter, 126_686_531.9e9, 71_492e3, 0.413_54, JPL_SATS, JPL_PLANETS),
    body!(Saturn, 37_931_206.23e9, 60_268e3, 0.444_01, JPL_SATS, JPL_PLANETS),
    body!(Uranus, 5_793_951.3e9, 25_559e3, -0.718_33, JPL_SATS, JPL_PLANETS),
    body!(Neptune, 6_835_099.97e9, 24_764e3, 0.671_25, JPL_SATS, JPL_PLANETS),
];

impl BodyId {
    /// Reference data for this body.
    pub fn data(self) -> &'static CelestialBody {
        &BODIES[self as usize]
    }
}
