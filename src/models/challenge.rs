//! Goals to reach with burns, checked by the program.

use super::{Burn, CentralChoice, ManeuverError, OrbitInput, SizeKind, Solution, Step, run};
use crate::i18n::Lang;
use crate::physics::BodyId;

/// Distance in km that counts as reaching a radius or a point.
const NEAR_KM: f64 = 50.0;
/// Geostationary radius, km.
const GEO_KM: f64 = 42_164.17;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Challenge {
    Geostationary,
    Intercept,
    Escape,
    Equator,
    Home,
}

/// What a list of burns achieves.
#[derive(Debug, Clone)]
pub struct Verdict {
    pub steps: Vec<Step>,
    pub goal_met: bool,
    pub delta_v: f64,
    pub within_budget: bool,
}

impl Verdict {
    pub fn solved(&self) -> bool {
        self.goal_met && self.within_budget
    }
}

impl Challenge {
    pub const ALL: [Self; 5] = [
        Self::Geostationary,
        Self::Intercept,
        Self::Escape,
        Self::Equator,
        Self::Home,
    ];

    pub fn title(self, lang: Lang) -> &'static str {
        let (en, es) = match self {
            Self::Geostationary => (
                "Reach geostationary orbit",
                "Llega a la órbita geoestacionaria",
            ),
            Self::Intercept => ("Intercept a point", "Intercepta un punto"),
            Self::Escape => ("Leave the Earth", "Escapa de la Tierra"),
            Self::Equator => ("Down to the equator", "Baja al ecuador"),
            Self::Home => ("Come home", "Vuelve a casa"),
        };
        match lang {
            Lang::En => en,
            Lang::Es => es,
        }
    }

    pub fn description(self, lang: Lang) -> String {
        let budget = self.budget();
        let (en, es) = match self {
            Self::Geostationary => (
                format!(
                    "From a circular equatorial orbit 300 km up, end in a circular orbit of \
                     radius {GEO_KM} km (±{NEAR_KM} km, e < 0.002) with at most {budget} m/s."
                ),
                format!(
                    "Desde una órbita circular ecuatorial a 300 km, termina en una órbita \
                     circular de radio {GEO_KM} km (±{NEAR_KM} km, e < 0.002) con {budget} m/s \
                     como máximo."
                ),
            ),
            Self::Intercept => (
                format!(
                    "Change the orbit so that it passes within {NEAR_KM} km of the marked point: \
                     15000 km from the centre, 135° ahead of you. At most {budget} m/s."
                ),
                format!(
                    "Cambia la órbita para que pase a menos de {NEAR_KM} km del punto marcado: a \
                     15000 km del centro, 135° por delante de ti. Como máximo, {budget} m/s."
                ),
            ),
            Self::Escape => (
                format!("From 300 km up, get onto an open orbit with at most {budget} m/s."),
                format!(
                    "Desde 300 km de altitud, pasa a una órbita abierta con {budget} m/s como \
                     máximo."
                ),
            ),
            Self::Equator => (
                format!(
                    "You are at geostationary distance, inclined 28.5°, at the ascending node. \
                     End circular (e < 0.002) and equatorial (i < 0.1°) with at most {budget} m/s."
                ),
                format!(
                    "Estás a la distancia geoestacionaria, con 28.5° de inclinación, en el nodo \
                     ascendente. Termina en órbita circular (e < 0.002) y ecuatorial (i < 0.1°) \
                     con {budget} m/s como máximo."
                ),
            ),
            Self::Home => (
                format!(
                    "From a circular orbit 800 km up, lower the perigee to 100 km altitude or \
                     less with at most {budget} m/s."
                ),
                format!(
                    "Desde una órbita circular a 800 km, baja el perigeo a 100 km de altitud o \
                     menos con {budget} m/s como máximo."
                ),
            ),
        };
        match lang {
            Lang::En => en,
            Lang::Es => es,
        }
    }

    /// The largest total `Δv` allowed, m/s.
    pub fn budget(self) -> f64 {
        match self {
            Self::Geostationary => 3950.0,
            Self::Intercept => 1750.0,
            Self::Escape => 3250.0,
            Self::Equator => 1550.0,
            Self::Home => 200.0,
        }
    }

    pub fn start(self) -> OrbitInput {
        let earth = BodyId::Earth.data().radius / 1e3;
        let (size_km, inclination_deg) = match self {
            Self::Geostationary | Self::Intercept | Self::Escape => (earth + 300.0, 0.0),
            Self::Equator => (GEO_KM, 28.5),
            Self::Home => (earth + 800.0, 51.6),
        };
        OrbitInput {
            central: CentralChoice::Body(BodyId::Earth),
            size_kind: SizeKind::SemiMajorAxis,
            size_km,
            eccentricity: 0.0,
            inclination_deg,
            raan_deg: 0.0,
            argument_of_periapsis_deg: 0.0,
            true_anomaly_deg: 0.0,
            ..OrbitInput::default()
        }
    }

    /// The point to pass through, m, in the reference frame.
    pub fn target(self) -> Option<[f64; 3]> {
        (self == Self::Intercept).then(|| {
            let (sin, cos) = 135.0_f64.to_radians().sin_cos();
            [15e6 * cos, 15e6 * sin, 0.0]
        })
    }

    fn goal(self, orbit: &Solution) -> bool {
        let shape = orbit.shape();
        let e = shape.eccentricity();
        let geo_circle = e < 0.002
            && shape
                .semi_major_axis()
                .is_some_and(|a| (a / 1e3 - GEO_KM).abs() < NEAR_KM);
        match self {
            Self::Geostationary => geo_circle,
            Self::Equator => geo_circle && orbit.elements.inclination().to_degrees() < 0.1,
            Self::Escape => e >= 1.0,
            Self::Home => orbit
                .body_radius
                .is_some_and(|body| shape.periapsis() <= body + 100e3),
            Self::Intercept => {
                let Some(point) = self.target() else {
                    return false;
                };
                let frame = orbit.elements.orientation();
                let [x, y] = frame.project(point);
                let off_plane: f64 = (0..3).map(|i| point[i] * frame.normal[i]).sum();
                // Open orbits do not reach every direction.
                shape
                    .radius(y.atan2(x))
                    .is_ok_and(|r| (r - x.hypot(y)).hypot(off_plane) < NEAR_KM * 1e3)
            }
        }
    }

    /// Flies the burns from the start and judges the orbit they end on.
    pub fn check(self, burns: &[Burn]) -> Result<Verdict, (usize, ManeuverError)> {
        let start = self.start();
        let steps = run(&start, burns)?;
        let last = steps.last().map_or(start, |step| step.after);
        let goal_met = last.solve().is_ok_and(|orbit| self.goal(&orbit));
        let delta_v = super::total_delta_v(burns);
        Ok(Verdict {
            steps,
            goal_met,
            delta_v,
            within_budget: delta_v <= self.budget(),
        })
    }
}
