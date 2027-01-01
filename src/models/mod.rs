//! Interface-independent application model: input in display units (km,
//! degrees) in, SI results out.

mod calculations;
mod orbit;

pub use calculations::{Calculation, CalculationGroup, Quantity, calculations};
pub use orbit::{
    CentralChoice, ErrorKind, Field, InputError, OrbitInput, SizeKind, Solution, SpacecraftResults,
};
