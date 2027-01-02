//! Interface-independent application model: input in display units (km,
//! degrees) in, SI results out.

mod calculations;
mod comparison;
mod examples;
mod launch;
mod orbit;
mod playback;
mod prediction;
mod saved;

pub use calculations::{Calculation, CalculationGroup, Quantity, calculations};
pub use comparison::{Comparison, Reason, compare, explain};
pub use examples::Example;
pub use launch::launch;
pub use orbit::{
    CentralChoice, ErrorKind, Field, InputError, OrbitInput, SizeKind, Solution, SpacecraftResults,
};
pub use playback::Playback;
pub use prediction::{
    Event, EventKind, Prediction, crossings, impact, predict, time_until, upcoming_events,
};
pub use saved::{FileError, export_orbit, import_orbit};
