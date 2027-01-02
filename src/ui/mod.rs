//! Pages and shared widgets.

pub mod advanced;
pub mod calculations;
pub mod challenges;
mod comparison;
pub mod exercises;
pub mod feedback;
pub mod files;
pub mod ground_track;
pub mod lab;
pub mod learn;
pub mod maneuvers;
pub mod navigation;
pub mod parameters;
pub mod predictions;
pub mod reference_data;
pub mod settings;
pub mod simulator;
pub mod widgets;

use orbitcalc::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Simulator,
    Parameters,
    Calculations,
    Predictions,
    GroundTrack,
    Maneuvers,
    Learn,
    Challenges,
    Exercises,
    Advanced,
    Laboratory,
    ReferenceData,
}

impl Page {
    /// In the order of the navigation bar.
    pub const ALL: [Self; 12] = [
        Self::Simulator,
        Self::Parameters,
        Self::Calculations,
        Self::Predictions,
        Self::GroundTrack,
        Self::Maneuvers,
        Self::Learn,
        Self::Challenges,
        Self::Exercises,
        Self::Advanced,
        Self::Laboratory,
        Self::ReferenceData,
    ];

    pub fn name(self, lang: Lang) -> &'static str {
        match self {
            Self::Simulator => lang.pick("Orbit Simulator", "Simulador"),
            Self::Parameters => lang.pick("Orbital Parameters", "Parámetros orbitales"),
            Self::Calculations => lang.pick("Calculations", "Cálculos"),
            Self::Predictions => lang.pick("Predictions", "Predicciones"),
            Self::GroundTrack => lang.pick("Ground track", "Traza"),
            Self::Maneuvers => lang.pick("Maneuvers", "Maniobras"),
            Self::Learn => lang.pick("Learn", "Aprender"),
            Self::Challenges => lang.pick("Challenges", "Retos"),
            Self::Exercises => lang.pick("Exercises", "Ejercicios"),
            Self::Advanced => lang.pick("Advanced physics", "Física avanzada"),
            Self::Laboratory => lang.pick("Laboratory", "Laboratorio"),
            Self::ReferenceData => lang.pick("Reference Data", "Datos de referencia"),
        }
    }

    /// The page `step` places further on, going round.
    pub fn after(self, step: isize) -> Self {
        let here = Self::ALL.iter().position(|p| *p == self).unwrap_or(0);
        let count = Self::ALL.len() as isize;
        Self::ALL[(here as isize + step).rem_euclid(count) as usize]
    }
}
