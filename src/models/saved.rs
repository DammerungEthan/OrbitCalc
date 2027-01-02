//! Orbits as JSON text, for files and for remembering the last one.

use serde::{Deserialize, Serialize};

use super::{InputError, OrbitInput};
use crate::i18n::Lang;

/// Version of the file layout.
const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OrbitFile {
    /// Names the program and the layout version.
    orbitcalc: u32,
    orbit: OrbitInput,
}

/// Why a text is not a usable orbit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FileError {
    /// Not JSON, or fields are missing, unknown or of the wrong type.
    Malformed { line: usize },
    /// Written by a version with another layout.
    Version(u64),
    /// Well formed, but the values do not describe an orbit.
    Orbit(InputError),
}

impl FileError {
    pub fn message(&self, lang: Lang) -> String {
        match *self {
            Self::Malformed { line } => lang.fill(
                "This is not an OrbitCalc orbit file (line {line}).",
                "No es un archivo de órbita de OrbitCalc (línea {line}).",
                &[("line", &line.to_string())],
            ),
            Self::Version(version) => lang.fill(
                "Orbit file version {version} is not supported.",
                "La versión {version} de archivo de órbita no es compatible.",
                &[("version", &version.to_string())],
            ),
            Self::Orbit(error) => format!(
                "{} {}",
                lang.pick(
                    "The file does not describe a valid orbit.",
                    "El archivo no describe una órbita válida."
                ),
                error.message(lang)
            ),
        }
    }
}

/// The orbit as file text. Invalid input is refused, so every file loads.
pub fn export_orbit(input: &OrbitInput) -> Result<String, FileError> {
    input.solve().map_err(FileError::Orbit)?;
    let file = OrbitFile {
        orbitcalc: FORMAT,
        orbit: *input,
    };
    // Plain numbers and names always serialize.
    Ok(serde_json::to_string_pretty(&file).expect("an orbit serializes") + "\n")
}

/// Reads and validates file text.
pub fn import_orbit(text: &str) -> Result<OrbitInput, FileError> {
    let malformed = |error: serde_json::Error| FileError::Malformed { line: error.line() };
    let value: serde_json::Value = serde_json::from_str(text).map_err(malformed)?;
    if let Some(version) = value.get("orbitcalc").and_then(serde_json::Value::as_u64)
        && version != u64::from(FORMAT)
    {
        return Err(FileError::Version(version));
    }
    // Parsed again from the text, so that errors carry a line number.
    let file: OrbitFile = serde_json::from_str(text).map_err(malformed)?;
    file.orbit.solve().map_err(FileError::Orbit)?;
    Ok(file.orbit)
}
