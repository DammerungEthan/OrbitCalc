//! A published trajectory: a vector table of JPL Horizons, read, interpolated
//! and compared with the two-body orbit through one of its states.

use crate::i18n::Lang;
use crate::physics::ephemeris::AU;
use crate::physics::orbital_period::{time_from_periapsis, true_anomaly_at};
use crate::physics::time::equatorial_to_ecliptic;
use crate::physics::{BodyId, KeplerianElements, OrbitError, state_vector::StateVector};

/// Larger tables are refused: some years by the hour still fit.
const MAX_ROWS: usize = 50_000;

/// What the positions are measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Center {
    Earth,
    Sun,
}

impl Center {
    pub fn body(self) -> BodyId {
        match self {
            Self::Earth => BodyId::Earth,
            Self::Sun => BodyId::Sun,
        }
    }
}

/// Position (m) and velocity (m/s) in the J2000 ecliptic at a TDB Julian day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub julian_day: f64,
    pub state: StateVector,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trajectory {
    /// As Horizons names it, with the orbit solution after it.
    pub target: String,
    pub center: Center,
    /// When Horizons computed the table, as it writes it; empty if unknown.
    pub retrieved: String,
    /// At least two, in time order.
    samples: Vec<Sample>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizonsError {
    /// Not a Horizons vector table, or a part of one is missing.
    NotVectors,
    Units,
    Center,
    Frame,
    /// A data row that cannot be read, counted from 1.
    Row(usize),
}

impl HorizonsError {
    pub fn message(self, lang: Lang) -> String {
        match self {
            Self::NotVectors => lang
                .pick(
                    "This is not a Horizons vector table in CSV format.",
                    "No es una tabla de vectores de Horizons en formato CSV.",
                )
                .into(),
            Self::Units => lang
                .pick(
                    "The table must be in km and seconds, or au and days.",
                    "La tabla debe estar en km y segundos, o en ua y días.",
                )
                .into(),
            Self::Center => lang
                .pick(
                    "The table must be centred on the Earth (500@399) or the Sun (500@10).",
                    "La tabla debe estar centrada en la Tierra (500@399) o en el Sol (500@10).",
                )
                .into(),
            Self::Frame => lang
                .pick(
                    "The reference frame must be the J2000 ecliptic or ICRF.",
                    "El marco de referencia debe ser la eclíptica J2000 o ICRF.",
                )
                .into(),
            Self::Row(row) => lang.fill(
                "Row {row} of the table is damaged or out of order.",
                "La fila {row} de la tabla está dañada o desordenada.",
                &[("row", &row.to_string())],
            ),
        }
    }
}

/// The value of a `Label : value` line of the header.
fn header<'a>(text: &'a str, label: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(label)?.trim_start().strip_prefix(':'))
        .map(str::trim)
}

/// A name without the `{source: …}` note, and the note's value.
fn split_source(name: &str) -> (&str, Option<&str>) {
    match name.split_once("{source:") {
        Some((name, source)) => (name.trim(), Some(source.trim_end_matches('}').trim())),
        None => (name.trim(), None),
    }
}

impl Trajectory {
    /// Reads the text Horizons returns with `EPHEM_TYPE=VECTORS`,
    /// `CSV_FORMAT=YES` and `VEC_TABLE=2` or larger.
    pub fn parse(text: &str) -> Result<Self, HorizonsError> {
        use HorizonsError::{Center as WrongCenter, Frame, NotVectors, Row, Units};
        let (head, rest) = text.split_once("$$SOE").ok_or(NotVectors)?;
        let (table, _) = rest.split_once("$$EOE").ok_or(NotVectors)?;
        let (target, source) = split_source(header(head, "Target body name").ok_or(NotVectors)?);
        let (center, _) = split_source(header(head, "Center body name").ok_or(NotVectors)?);
        let center = if center.ends_with("(399)") {
            Center::Earth
        } else if center.ends_with("(10)") {
            Center::Sun
        } else {
            return Err(WrongCenter);
        };
        let (length, time) = match header(head, "Output units").ok_or(NotVectors)? {
            "KM-S" => (1e3, 1.0),
            "KM-D" => (1e3, 86_400.0),
            "AU-D" => (AU, 86_400.0),
            _ => return Err(Units),
        };
        let frame = header(head, "Reference frame").ok_or(NotVectors)?;
        let equatorial = match frame {
            "Ecliptic of J2000.0" => false,
            "ICRF" => true,
            _ => return Err(Frame),
        };
        let retrieved = head
            .lines()
            .find_map(|line| line.split_once("API_USER "))
            .and_then(|(_, rest)| rest.split_once(" Pasadena"))
            .map_or(String::new(), |(date, _)| date.to_owned());

        let mut samples: Vec<Sample> = Vec::new();
        for (index, line) in table.lines().filter(|l| !l.trim().is_empty()).enumerate() {
            let row = Row(index + 1);
            if index >= MAX_ROWS {
                return Err(row);
            }
            let fields: Vec<&str> = line.split(',').map(str::trim).collect();
            let number = |k: usize| {
                let value: f64 = fields.get(k).and_then(|f| f.parse().ok()).ok_or(row)?;
                value.is_finite().then_some(value).ok_or(row)
            };
            let julian_day = number(0)?;
            let vector = |from: usize, scale: f64| -> Result<[f64; 3], HorizonsError> {
                let v = [number(from)?, number(from + 1)?, number(from + 2)?].map(|x| x * scale);
                Ok(if equatorial {
                    equatorial_to_ecliptic(v)
                } else {
                    v
                })
            };
            // Column 1 is the calendar date.
            let state = StateVector {
                position: vector(2, length)?,
                velocity: vector(5, length / time)?,
            };
            if samples.last().is_some_and(|s| s.julian_day >= julian_day) {
                return Err(row);
            }
            samples.push(Sample { julian_day, state });
        }
        if samples.len() < 2 {
            return Err(NotVectors);
        }
        let target = match source {
            Some(source) => format!("{target} [{source}]"),
            None => target.to_owned(),
        };
        Ok(Self {
            target,
            center,
            retrieved,
            samples,
        })
    }

    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// First and last instants, TDB Julian days.
    pub fn span(&self) -> (f64, f64) {
        (
            self.samples[0].julian_day,
            self.samples[self.samples.len() - 1].julian_day,
        )
    }

    /// The state at any instant inside the span: a cubic through the positions
    /// and velocities of the two neighbouring rows.
    pub fn state_at(&self, julian_day: f64) -> Option<StateVector> {
        let (first, last) = self.span();
        if !(first..=last).contains(&julian_day) {
            return None;
        }
        let next = self
            .samples
            .partition_point(|s| s.julian_day <= julian_day)
            .clamp(1, self.samples.len() - 1);
        let (a, b) = (&self.samples[next - 1], &self.samples[next]);
        let h = (b.julian_day - a.julian_day) * 86_400.0;
        let t = (julian_day - a.julian_day) / (b.julian_day - a.julian_day);
        let (t2, t3) = (t * t, t * t * t);
        let value = [
            2.0 * t3 - 3.0 * t2 + 1.0,
            (t3 - 2.0 * t2 + t) * h,
            -2.0 * t3 + 3.0 * t2,
            (t3 - t2) * h,
        ];
        let slope = [
            (6.0 * t2 - 6.0 * t) / h,
            3.0 * t2 - 4.0 * t + 1.0,
            (-6.0 * t2 + 6.0 * t) / h,
            3.0 * t2 - 2.0 * t,
        ];
        let blend = |w: [f64; 4]| -> [f64; 3] {
            std::array::from_fn(|i| {
                w[0] * a.state.position[i]
                    + w[1] * a.state.velocity[i]
                    + w[2] * b.state.position[i]
                    + w[3] * b.state.velocity[i]
            })
        };
        Some(StateVector {
            position: blend(value),
            velocity: blend(slope),
        })
    }

    /// The instant of least distance from the centre.
    pub fn closest(&self) -> Closest {
        let distance = |jd: f64| {
            self.state_at(jd)
                .map_or(f64::INFINITY, |s| length(s.position))
        };
        let best = (0..self.samples.len())
            .min_by(|a, b| {
                let d = |k: &usize| length(self.samples[*k].state.position);
                d(a).total_cmp(&d(b))
            })
            .unwrap_or(0);
        let mut low = self.samples[best.saturating_sub(1)].julian_day;
        let mut high = self.samples[(best + 1).min(self.samples.len() - 1)].julian_day;
        // Golden-section search; 60 steps reach the precision of a Julian day.
        for _ in 0..60 {
            let third = (high - low) * 0.381_966;
            if distance(low + third) < distance(high - third) {
                high -= third;
            } else {
                low += third;
            }
        }
        let julian_day = 0.5 * (low + high);
        let (first, last) = self.span();
        let state = self
            .state_at(julian_day)
            .unwrap_or(self.samples[best].state);
        Closest {
            julian_day,
            distance: length(state.position),
            speed: length(state.velocity),
            // Within a second of an end: the real minimum may lie outside.
            at_edge: julian_day - first < 1.2e-5 || last - julian_day < 1.2e-5,
        }
    }

    /// The two-body orbit round the centre through the published state at
    /// `start`, which must lie in the span.
    pub fn conic_from(&self, start: f64) -> Result<Conic, OrbitError> {
        let state = self.state_at(start).ok_or(OrbitError::NoConvergence)?;
        let mu = self.center.body().data().mu;
        let elements = KeplerianElements::from_state_vector(mu, state)?;
        let since_periapsis = time_from_periapsis(mu, elements.shape(), elements.true_anomaly())?;
        Ok(Conic {
            mu,
            elements,
            start,
            since_periapsis,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Closest {
    /// TDB.
    pub julian_day: f64,
    /// From the centre of the central body, m.
    pub distance: f64,
    /// m/s.
    pub speed: f64,
    /// The least distance is at an end of the table.
    pub at_edge: bool,
}

/// The prediction of the two-body model from one published state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conic {
    mu: f64,
    pub elements: KeplerianElements,
    /// TDB Julian day of the state it starts from.
    pub start: f64,
    since_periapsis: f64,
}

impl Conic {
    /// Position at a TDB Julian day, before or after the start, m.
    pub fn position_at(&self, julian_day: f64) -> Result<[f64; 3], OrbitError> {
        let shape = self.elements.shape();
        let seconds = self.since_periapsis + (julian_day - self.start) * 86_400.0;
        let nu = true_anomaly_at(self.mu, shape, seconds)?;
        let point = shape.position_perifocal(nu)?;
        Ok(self.elements.orientation().to_reference(point))
    }
}

pub fn length([x, y, z]: [f64; 3]) -> f64 {
    x.hypot(y).hypot(z)
}
