//! Interface-independent application model: input in display units (km,
//! degrees) in, SI results out.

mod calculations;
mod challenge;
mod code;
mod comparison;
mod drag;
mod examples;
mod exercise;
mod launch;
mod maneuver;
mod orbit;
mod playback;
mod prediction;
mod report;
mod saved;

pub use calculations::{Calculation, CalculationGroup, Quantity, calculations};
pub use challenge::{Challenge, Verdict};
pub use code::{CodeError, orbit_code, read_code};
pub use comparison::{Comparison, Reason, compare, explain};
pub use drag::{Drag, drag};
pub use examples::Example;
pub use exercise::{Exercise, exercise};
pub use launch::launch;
pub use maneuver::{
    Burn, BurnAt, ManeuverError, Plan, Step, circular_start, perform, run, total_delta_v,
    transfer_burns,
};
pub use orbit::{
    CentralChoice, ErrorKind, Field, InputError, OrbitInput, SizeKind, Solution, SpacecraftResults,
};
pub use playback::Playback;
pub use prediction::{
    Event, EventKind, Prediction, crossings, impact, predict, time_until, upcoming_events,
};
pub use report::{FIGURE_MARK, REPORT_MARK, figure_svg, report_markdown};
pub use saved::{FileError, export_orbit, import_orbit};
