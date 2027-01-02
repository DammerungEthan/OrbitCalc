//! The addresses of JPL's public services and what they answer. Nothing here
//! touches the network: the program fetches, these functions read.

use serde::Deserialize;

use crate::i18n::Lang;
use crate::physics::ephemeris::AU;
use crate::physics::time::Calendar;

/// An object passing near the Earth, from the close-approach service.
#[derive(Debug, Clone, PartialEq)]
pub struct Approach {
    pub designation: String,
    pub name: String,
    /// TDB Julian day.
    pub julian_day: f64,
    /// From the Earth's centre, m.
    pub distance: f64,
    /// Relative to the Earth, m/s.
    pub speed: f64,
}

/// What a search by name finds.
#[derive(Debug, Clone, PartialEq)]
pub enum Search {
    Found(Object),
    /// More than one object matches: designations and full names.
    Several(Vec<(String, String)>),
    NotFound,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    /// The identifier Horizons takes.
    pub spk_id: String,
    pub name: String,
    /// TDB Julian day of the elements.
    pub epoch: f64,
    /// Heliocentric, au.
    pub semi_major_axis: f64,
    pub eccentricity: f64,
    /// Degrees.
    pub inclination: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JplError {
    /// An answer that does not have the expected form.
    Unexpected,
}

impl JplError {
    pub fn message(self, lang: Lang) -> String {
        match self {
            Self::Unexpected => lang
                .pick(
                    "JPL's service answered something this version does not understand.",
                    "El servicio de JPL respondió algo que esta versión no entiende.",
                )
                .into(),
        }
    }
}

/// Percent-encodes a value of a query.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Approaches within `max_au` of the Earth between two days.
pub fn approaches_url(from: Calendar, to: Calendar, max_au: f64) -> String {
    let day = |c: Calendar| format!("{:04}-{:02}-{:02}", c.date.year, c.date.month, c.date.day);
    format!(
        "https://ssd-api.jpl.nasa.gov/cad.api?date-min={}&date-max={}&dist-max={max_au}&sort=date&fullname=true",
        day(from),
        day(to)
    )
}

pub fn search_url(name: &str) -> String {
    format!(
        "https://ssd-api.jpl.nasa.gov/sbdb.api?sstr={}&full-prec=true",
        encode(name.trim())
    )
}

/// A small body's designation, as the search takes it, to a vector table.
/// `command` is Horizons' name of the target: `DES=<spk id>;` or `399`.
pub fn vectors_url(command: &str, center: &str, from: f64, to: f64, step: &str) -> String {
    let instant = |jd: f64| encode(&format!("'{}'", Calendar::from_julian_day(jd)));
    format!(
        "https://ssd.jpl.nasa.gov/api/horizons.api?format=text&OBJ_DATA='NO'&EPHEM_TYPE='VECTORS'\
         &CSV_FORMAT='YES'&VEC_TABLE='2'&OUT_UNITS='KM-S'&REF_PLANE='ECLIPTIC'\
         &COMMAND={}&CENTER={}&START_TIME={}&STOP_TIME={}&STEP_SIZE={}",
        encode(&format!("'{command}'")),
        encode(&format!("'{center}'")),
        instant(from),
        instant(to),
        encode(&format!("'{step}'")),
    )
}

#[derive(Deserialize)]
struct CadAnswer {
    #[serde(default)]
    fields: Vec<String>,
    #[serde(default)]
    data: Vec<Vec<Option<String>>>,
    count: serde_json::Value,
}

/// Reads the answer of the close-approach service, soonest first.
pub fn parse_approaches(text: &str) -> Result<Vec<Approach>, JplError> {
    let answer: CadAnswer = serde_json::from_str(text).map_err(|_| JplError::Unexpected)?;
    // With no results there are no fields at all.
    if answer.data.is_empty() {
        let none = answer.count == 0 || answer.count == "0";
        return if none {
            Ok(Vec::new())
        } else {
            Err(JplError::Unexpected)
        };
    }
    let column = |name: &str| {
        answer
            .fields
            .iter()
            .position(|f| f == name)
            .ok_or(JplError::Unexpected)
    };
    let [des, jd, dist, speed, full] = [
        column("des")?,
        column("jd")?,
        column("dist")?,
        column("v_rel")?,
        column("fullname")?,
    ];
    answer
        .data
        .iter()
        .map(|row| {
            let text = |k: usize| {
                row.get(k)
                    .and_then(Option::as_deref)
                    .ok_or(JplError::Unexpected)
            };
            let number = |k: usize| text(k)?.parse::<f64>().map_err(|_| JplError::Unexpected);
            Ok(Approach {
                designation: text(des)?.to_owned(),
                name: text(full)?.trim().to_owned(),
                julian_day: number(jd)?,
                distance: number(dist)? * AU,
                speed: number(speed)? * 1e3,
            })
        })
        .collect()
}

/// Reads the answer of the small-body database to a search.
pub fn parse_search(text: &str) -> Result<Search, JplError> {
    let answer: serde_json::Value = serde_json::from_str(text).map_err(|_| JplError::Unexpected)?;
    let string = |value: &serde_json::Value| value.as_str().map(str::to_owned);
    if let Some(list) = answer["list"].as_array() {
        let matches = list
            .iter()
            .filter_map(|m| Some((string(&m["pdes"])?, string(&m["name"])?)))
            .collect();
        return Ok(Search::Several(matches));
    }
    if answer["object"].is_null() {
        let missing = answer["message"] == "specified object was not found";
        return if missing {
            Ok(Search::NotFound)
        } else {
            Err(JplError::Unexpected)
        };
    }
    let orbit = &answer["orbit"];
    let number = |value: &serde_json::Value| {
        value
            .as_str()
            .and_then(|s| s.parse::<f64>().ok())
            .ok_or(JplError::Unexpected)
    };
    let element = |name: &str| {
        orbit["elements"]
            .as_array()
            .and_then(|list| list.iter().find(|e| e["name"] == name))
            .ok_or(JplError::Unexpected)
            .and_then(|e| number(&e["value"]))
    };
    let object = &answer["object"];
    Ok(Search::Found(Object {
        spk_id: string(&object["spkid"]).ok_or(JplError::Unexpected)?,
        name: string(&object["fullname"]).ok_or(JplError::Unexpected)?,
        epoch: number(&orbit["epoch"])?,
        semi_major_axis: element("a")?,
        eccentricity: element("e")?,
        inclination: element("i")?,
    }))
}
