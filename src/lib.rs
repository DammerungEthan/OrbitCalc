//! OrbitCalc: classical two-body (Keplerian) orbital mechanics.
//!
//! The [`physics`] module has no dependency on any user-interface code and can
//! be tested and reused on its own. [`models`] turns user input in display units
//! into results, also without any interface code.

pub mod i18n;
pub mod models;
pub mod physics;
