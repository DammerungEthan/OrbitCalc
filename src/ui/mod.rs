//! Pages and shared widgets.

pub mod about;
pub mod calculations;
pub mod navigation;
pub mod parameters;
pub mod reference_data;
pub mod simulator;
pub mod widgets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Simulator,
    Parameters,
    Calculations,
    ReferenceData,
    About,
}
