//! Input controls and number formatting shared by the pages.

mod format;
mod inputs;
mod summary;

pub use format::{format_duration, format_number};
pub use inputs::*;
pub use summary::{summary, warnings};
