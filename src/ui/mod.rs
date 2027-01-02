//! Pages and shared widgets.

pub mod calculations;
pub mod challenges;
mod comparison;
pub mod exercises;
pub mod files;
pub mod maneuvers;
pub mod navigation;
pub mod parameters;
pub mod predictions;
pub mod reference_data;
pub mod settings;
pub mod simulator;
pub mod widgets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Simulator,
    Parameters,
    Calculations,
    Predictions,
    Maneuvers,
    Challenges,
    Exercises,
    ReferenceData,
}
