//! An orbit as a short line of text, to pass around in class.
//!
//! `OC1;body;a|p;size;e;i;Ω;ω;ν;mass;check`. Numbers are written with the
//! shortest form that reads back to the same bits.

use super::{CentralChoice, InputError, OrbitInput, SizeKind};
use crate::i18n::Lang;
use crate::physics::BodyId;
use crate::physics::celestial_bodies::BODIES;

const PREFIX: &str = "OC1";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CodeError {
    /// Not a code, or part of it is missing or mistyped.
    Damaged,
    Orbit(InputError),
}

impl CodeError {
    pub fn message(&self, lang: Lang) -> String {
        match self {
            Self::Damaged => lang
                .pick(
                    "This is not a complete OrbitCalc orbit code.",
                    "No es un código de órbita de OrbitCalc completo.",
                )
                .into(),
            Self::Orbit(error) => error.message(lang),
        }
    }
}

/// FNV-1a, folded to 16 bits: enough to catch a mistyped character.
fn check(text: &str) -> String {
    let hash = text.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    format!("{:04x}", (hash >> 16) ^ (hash & 0xffff))
}

fn body_name(id: BodyId) -> &'static str {
    id.data().name
}

/// The code of a valid orbit.
pub fn orbit_code(input: &OrbitInput) -> Result<String, CodeError> {
    input.solve().map_err(CodeError::Orbit)?;
    let central = match input.central {
        CentralChoice::Body(id) => body_name(id).to_owned(),
        CentralChoice::CustomMu(mu) => format!("mu={mu:?}"),
        CentralChoice::CustomMass(mass) => format!("kg={mass:?}"),
    };
    let size = match input.size_kind {
        SizeKind::SemiMajorAxis => "a",
        SizeKind::Periapsis => "p",
    };
    let numbers = [
        input.size_km,
        input.eccentricity,
        input.inclination_deg,
        input.raan_deg,
        input.argument_of_periapsis_deg,
        input.true_anomaly_deg,
        input.spacecraft_mass_kg,
    ]
    .map(|x| format!("{x:?}"))
    .join(";");
    let body = format!("{PREFIX};{central};{size};{numbers}");
    let check = check(&body);
    Ok(format!("{body};{check}"))
}

/// Reads a code back, ignoring spaces around it.
pub fn read_code(code: &str) -> Result<OrbitInput, CodeError> {
    let damaged = || CodeError::Damaged;
    let (body, found) = code.trim().rsplit_once(';').ok_or_else(damaged)?;
    if found != check(body) {
        return Err(CodeError::Damaged);
    }
    let parts: Vec<&str> = body.split(';').collect();
    let [PREFIX, central, size, numbers @ ..] = parts.as_slice() else {
        return Err(CodeError::Damaged);
    };
    let number = |text: &str| text.parse::<f64>().map_err(|_| CodeError::Damaged);
    let central = if let Some(mu) = central.strip_prefix("mu=") {
        CentralChoice::CustomMu(number(mu)?)
    } else if let Some(mass) = central.strip_prefix("kg=") {
        CentralChoice::CustomMass(number(mass)?)
    } else {
        let body = BODIES.iter().find(|body| body.name == *central);
        CentralChoice::Body(body.ok_or_else(damaged)?.id)
    };
    let size_kind = match *size {
        "a" => SizeKind::SemiMajorAxis,
        "p" => SizeKind::Periapsis,
        _ => return Err(CodeError::Damaged),
    };
    let numbers: Vec<f64> = numbers
        .iter()
        .map(|text| number(text))
        .collect::<Result<_, _>>()?;
    let [size_km, eccentricity, i, raan, argp, nu, mass] = numbers[..] else {
        return Err(CodeError::Damaged);
    };
    let input = OrbitInput {
        central,
        size_kind,
        size_km,
        eccentricity,
        inclination_deg: i,
        raan_deg: raan,
        argument_of_periapsis_deg: argp,
        true_anomaly_deg: nu,
        spacecraft_mass_kg: mass,
    };
    input.solve().map_err(CodeError::Orbit)?;
    Ok(input)
}
