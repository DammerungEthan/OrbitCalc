//! User input for one orbit and everything derived from it.

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::physics::anomalies::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
};
use crate::physics::celestial_bodies::mu_from_mass;
use crate::physics::orbital_energy as energy;
use crate::physics::orbital_period as timing;
use crate::physics::orbital_velocity as velocity;
use crate::physics::{BodyId, KeplerianElements, OrbitError, OrbitShape};

const KM: f64 = 1_000.0;
/// km³/s² → m³/s².
const KM3: f64 = 1e9;

/// Where the gravitational parameter comes from.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CentralChoice {
    Body(BodyId),
    /// km³/s².
    CustomMu(f64),
    /// kg.
    CustomMass(f64),
}

impl CentralChoice {
    pub fn mu(&self) -> Result<f64, OrbitError> {
        match *self {
            Self::Body(id) => Ok(id.data().mu),
            Self::CustomMu(mu) if mu.is_finite() && mu > 0.0 && (mu * KM3).is_finite() => {
                Ok(mu * KM3)
            }
            Self::CustomMu(value) => Err(OrbitError::NotPositive {
                name: "gravitational parameter",
                value,
            }),
            Self::CustomMass(mass) => mu_from_mass(mass),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Body(id) => id.data().name,
            Self::CustomMu(_) => "Custom body (μ)",
            Self::CustomMass(_) => "Custom body (mass)",
        }
    }

    /// Radius in metres; unknown for custom bodies.
    pub fn radius(&self) -> Option<f64> {
        match self {
            Self::Body(id) => Some(id.data().radius),
            _ => None,
        }
    }
}

/// Which length defines the size of the orbit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeKind {
    SemiMajorAxis,
    Periapsis,
}

/// Input fields, used to attach error messages to the right control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    CentralBody,
    Size,
    Eccentricity,
    Inclination,
    Raan,
    ArgumentOfPeriapsis,
    TrueAnomaly,
    SpacecraftMass,
}

/// What is wrong with an input; turned into text by [`InputError::message`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorKind {
    NotANumber,
    ParabolaSize,
    EllipseAxisSign,
    HyperbolaAxisSign,
    SizeNotPositive,
    InclinationRange,
    /// Largest |ν| an open orbit approaches, degrees.
    UnreachableAnomaly {
        limit_deg: f64,
    },
    Physics(OrbitError),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputError {
    pub field: Field,
    pub kind: ErrorKind,
}

impl InputError {
    fn new(field: Field, kind: ErrorKind) -> Self {
        Self { field, kind }
    }

    /// Text shown to the user, in display units.
    pub fn message(&self, lang: Lang) -> String {
        let text = |en: &'static str, es: &'static str| lang.pick(en, es).to_owned();
        match self.kind {
            ErrorKind::NotANumber => text(
                "Enter a finite number, using . as the decimal separator.",
                "Escribe un número finito, con . como separador decimal.",
            ),
            ErrorKind::ParabolaSize => text(
                "A parabola (e = 1) has no semi-major axis: define the size by periapsis distance.",
                "Una parábola (e = 1) no tiene semieje mayor: define el tamaño por el periapsis.",
            ),
            ErrorKind::EllipseAxisSign => text(
                "The semi-major axis of an ellipse (e < 1) must be greater than zero.",
                "El semieje mayor de una elipse (e < 1) debe ser mayor que cero.",
            ),
            ErrorKind::HyperbolaAxisSign => text(
                "The semi-major axis of a hyperbola (e > 1) is negative by convention.",
                "El semieje mayor de una hipérbola (e > 1) es negativo por convención.",
            ),
            ErrorKind::SizeNotPositive => text(
                "The size of the orbit must be greater than zero.",
                "El tamaño de la órbita debe ser mayor que cero.",
            ),
            ErrorKind::InclinationRange => text(
                "Inclination must be between 0° and 180°.",
                "La inclinación debe estar entre 0° y 180°.",
            ),
            ErrorKind::UnreachableAnomaly { limit_deg } => lang.fill(
                "This open orbit only reaches true anomalies strictly between \
                     −{limit_deg}° and +{limit_deg}°.",
                "Esta órbita abierta solo alcanza anomalías verdaderas entre \
                     −{limit_deg}° y +{limit_deg}°, sin incluirlas.",
                &[("limit_deg", &format!("{limit_deg:.4}"))],
            ),
            ErrorKind::Physics(error) => capitalize(&physics_message(lang, error)),
        }
    }
}

fn capitalize(message: &str) -> String {
    let mut chars = message.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The library's errors in the user's language. Only those an [`OrbitInput`]
/// can produce are translated.
fn physics_message(lang: Lang, error: OrbitError) -> String {
    if lang == Lang::En {
        return error.to_string();
    }
    match error {
        OrbitError::NotFinite { name } => lang.fill(
            "{name} must be a finite number",
            "{name} debe ser un número finito",
            &[("name", lang.term(name))],
        ),
        OrbitError::NotPositive { name, value } => lang.fill(
            "{name} must be greater than zero (value: {value})",
            "{name} debe ser mayor que cero (valor: {value})",
            &[("name", lang.term(name)), ("value", &value.to_string())],
        ),
        OrbitError::NegativeEccentricity(e) => lang.fill(
            "eccentricity cannot be negative (value: {e})",
            "la excentricidad no puede ser negativa (valor: {e})",
            &[("e", &e.to_string())],
        ),
        OrbitError::NearParabolic(e) => lang.fill(
            "eccentricity {e} is too close to 1 to be computed reliably: use exactly 1 for a \
             parabola",
            "la excentricidad {e} está demasiado cerca de 1 para calcularse con fiabilidad: \
             usa exactamente 1 para una parábola",
            &[("e", &e.to_string())],
        ),
        OrbitError::Overflow { name } => lang.fill(
            "{name} is outside the range of double-precision numbers",
            "{name} queda fuera del rango de los números de doble precisión",
            &[("name", lang.term(name))],
        ),
        OrbitError::Rectilinear => lang
            .pick(
                "motion straight towards the central body does not define an orbit",
                "un movimiento en línea recta hacia el cuerpo central no define una órbita",
            )
            .into(),
        OrbitError::NoTransfer => lang
            .pick(
                "no single orbit joins these two positions in that time",
                "ninguna órbita une esas dos posiciones en ese tiempo",
            )
            .into(),
        OrbitError::EllipticOnly(_) => lang
            .pick(
                "only defined for elliptic orbits",
                "solo está definido para órbitas elípticas",
            )
            .into(),
        OrbitError::NoConvergence => lang
            .pick(
                "Kepler's equation did not converge",
                "la ecuación de Kepler no convergió",
            )
            .into(),
        other => other.to_string(),
    }
}

fn at(field: Field) -> impl Fn(OrbitError) -> InputError {
    move |error| InputError::new(field, ErrorKind::Physics(error))
}

fn require_finite(field: Field, value: f64) -> Result<f64, InputError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(InputError::new(field, ErrorKind::NotANumber))
    }
}

/// Values as the user edits them: km, degrees, kg.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrbitInput {
    pub central: CentralChoice,
    pub size_kind: SizeKind,
    /// Semi-major axis or periapsis distance, km.
    pub size_km: f64,
    pub eccentricity: f64,
    pub inclination_deg: f64,
    pub raan_deg: f64,
    pub argument_of_periapsis_deg: f64,
    pub true_anomaly_deg: f64,
    pub spacecraft_mass_kg: f64,
}

impl Default for OrbitInput {
    fn default() -> Self {
        Self {
            central: CentralChoice::Body(BodyId::Earth),
            size_kind: SizeKind::SemiMajorAxis,
            size_km: 12_000.0,
            eccentricity: 0.3,
            inclination_deg: 28.5,
            raan_deg: 40.0,
            argument_of_periapsis_deg: 60.0,
            true_anomaly_deg: 45.0,
            spacecraft_mass_kg: 1_000.0,
        }
    }
}

/// Results that depend on the mass of the orbiting body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpacecraftResults {
    pub mass: f64,
    /// J.
    pub total_energy: f64,
    /// kg·m²/s.
    pub angular_momentum: f64,
}

/// Everything derived from a valid [`OrbitInput`]. SI units and radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solution {
    pub mu: f64,
    pub body_name: &'static str,
    pub body_radius: Option<f64>,
    pub elements: KeplerianElements,
    pub radius: f64,
    pub speed: f64,
    pub circular_speed: f64,
    pub escape_speed: f64,
    /// Angle of the velocity above the local horizontal.
    pub flight_path_angle: f64,
    pub specific_energy: f64,
    pub specific_angular_momentum: f64,
    /// `None` for open orbits.
    pub period: Option<f64>,
    pub mean_motion: f64,
    pub time_since_periapsis: f64,
    /// Eccentric (ellipse) or hyperbolic anomaly; `None` for parabolas.
    pub eccentric_anomaly: Option<f64>,
    /// Mean anomaly; Barker's `D + D³/3` for parabolas.
    pub mean_anomaly: f64,
    pub spacecraft: SpacecraftResults,
}

impl Solution {
    pub fn shape(&self) -> OrbitShape {
        self.elements.shape()
    }

    pub fn hits_surface(&self) -> bool {
        self.body_radius
            .is_some_and(|radius| self.shape().hits_surface(radius))
    }
}

impl OrbitInput {
    /// Validates the orbit shape (size and eccentricity only).
    pub fn shape(&self) -> Result<OrbitShape, InputError> {
        let e = require_finite(Field::Eccentricity, self.eccentricity)?;
        let size = require_finite(Field::Size, self.size_km)? * KM;
        let result = match self.size_kind {
            SizeKind::SemiMajorAxis => OrbitShape::from_semi_major_axis(size, e),
            SizeKind::Periapsis => OrbitShape::from_periapsis(size, e),
        };
        result.map_err(|error| {
            let physics = ErrorKind::Physics(error);
            let (field, kind) = match error {
                OrbitError::NegativeEccentricity(_) | OrbitError::NearParabolic(_) => {
                    (Field::Eccentricity, physics)
                }
                OrbitError::ParabolaNeedsPeriapsis => (Field::Size, ErrorKind::ParabolaSize),
                OrbitError::SemiMajorAxisSign { .. } if e < 1.0 => {
                    (Field::Size, ErrorKind::EllipseAxisSign)
                }
                OrbitError::SemiMajorAxisSign { .. } => (Field::Size, ErrorKind::HyperbolaAxisSign),
                // The library reports metres; the user typed kilometres.
                OrbitError::NotPositive { .. } => (Field::Size, ErrorKind::SizeNotPositive),
                _ => (Field::Size, physics),
            };
            InputError::new(field, kind)
        })
    }

    /// Switches how the size is defined, keeping the same orbit if it is valid.
    pub fn set_size_kind(&mut self, kind: SizeKind) {
        if kind == self.size_kind {
            return;
        }
        if let Ok(shape) = self.shape() {
            let metres = match kind {
                SizeKind::Periapsis => Some(shape.periapsis()),
                SizeKind::SemiMajorAxis => shape.semi_major_axis(),
            };
            if let Some(metres) = metres {
                self.size_km = metres / KM;
            }
        }
        self.size_kind = kind;
    }

    pub fn solve(&self) -> Result<Solution, InputError> {
        let mu = self.central.mu().map_err(at(Field::CentralBody))?;
        let shape = self.shape()?;

        let inclination = require_finite(Field::Inclination, self.inclination_deg)?;
        if !(0.0..=180.0).contains(&inclination) {
            return Err(InputError::new(
                Field::Inclination,
                ErrorKind::InclinationRange,
            ));
        }
        let raan = require_finite(Field::Raan, self.raan_deg)?;
        let argp = require_finite(Field::ArgumentOfPeriapsis, self.argument_of_periapsis_deg)?;
        let nu = require_finite(Field::TrueAnomaly, self.true_anomaly_deg)?.to_radians();
        let nu = shape.normalize_true_anomaly(nu).map_err(|_| {
            let limit_deg = shape.true_anomaly_limit().unwrap_or_default().to_degrees();
            InputError::new(
                Field::TrueAnomaly,
                ErrorKind::UnreachableAnomaly { limit_deg },
            )
        })?;
        let elements = KeplerianElements::new(
            shape,
            // 180° converts to exactly π.
            inclination.to_radians(),
            raan.to_radians(),
            argp.to_radians(),
            nu,
        )
        .map_err(at(Field::Inclination))?;

        let e = shape.eccentricity();
        let size = at(Field::Size);
        let radius = shape.radius(nu).map_err(at(Field::TrueAnomaly))?;
        let (eccentric_anomaly, mean_anomaly) = if e < 1.0 {
            let ecc = eccentric_from_true(nu, e);
            let tau = std::f64::consts::TAU;
            (
                Some(ecc.rem_euclid(tau)),
                mean_from_eccentric(ecc, e).rem_euclid(tau),
            )
        } else if e == 1.0 {
            let d = (nu / 2.0).tan();
            (None, d + d * d * d / 3.0)
        } else {
            let h = hyperbolic_from_true(nu, e);
            (Some(h), mean_from_hyperbolic(h, e))
        };

        let mass = self.spacecraft_mass_kg;
        let spacecraft = SpacecraftResults {
            mass,
            total_energy: energy::total_energy(mu, shape, mass)
                .map_err(at(Field::SpacecraftMass))?,
            angular_momentum: energy::angular_momentum(mu, shape, mass)
                .map_err(at(Field::SpacecraftMass))?,
        };

        Ok(Solution {
            mu,
            body_name: self.central.name(),
            body_radius: self.central.radius(),
            elements,
            radius,
            speed: velocity::speed_at(mu, shape, nu).map_err(&size)?,
            circular_speed: velocity::circular_velocity(mu, radius).map_err(&size)?,
            escape_speed: velocity::escape_velocity(mu, radius).map_err(&size)?,
            flight_path_angle: (e * nu.sin()).atan2(1.0 + e * nu.cos()),
            specific_energy: energy::specific_energy(mu, shape).map_err(&size)?,
            specific_angular_momentum: energy::specific_angular_momentum(mu, shape)
                .map_err(&size)?,
            period: if e < 1.0 {
                Some(timing::period(mu, shape).map_err(&size)?)
            } else {
                None
            },
            mean_motion: timing::mean_motion(mu, shape).map_err(&size)?,
            time_since_periapsis: timing::time_since_periapsis(mu, shape, nu).map_err(&size)?,
            eccentric_anomaly,
            mean_anomaly,
            spacecraft,
        })
    }
}
