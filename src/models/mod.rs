//! Interface-independent application model: input in display units (km,
//! degrees) in, SI results out.

mod calculations;
mod orbit;
mod playback;
mod prediction;

pub use calculations::{Calculation, CalculationGroup, Quantity, calculations};
pub use orbit::{
    CentralChoice, ErrorKind, Field, InputError, OrbitInput, SizeKind, Solution, SpacecraftResults,
};
pub use playback::Playback;
pub use prediction::{
    Event, EventKind, Prediction, crossings, impact, predict, time_until, upcoming_events,
};
