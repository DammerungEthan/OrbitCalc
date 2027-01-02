//! Dates, the UTC and TDB time scales and the two J2000 frames.
//!
//! Instants are Julian days. UTC is what clocks show; TDB, the time of JPL's
//! ephemerides, runs ahead of it by the leap seconds plus 32.184 s, give or
//! take two milliseconds.

use super::ephemeris::Date;

const J2000: f64 = 2_451_545.0;
/// Julian day of 1970-01-01 00:00.
const UNIX_EPOCH: f64 = 2_440_587.5;
const DAY: f64 = 86_400.0;
/// Mean obliquity of the ecliptic at J2000, radians (IAU 1976: 84381.448″).
const OBLIQUITY: f64 = 84_381.448 / 3600.0 * std::f64::consts::PI / 180.0;

/// TAI − UTC from each date on, s (IERS).
const LEAP_SECONDS: [(i32, u32, f64); 28] = [
    (1972, 1, 10.0),
    (1972, 7, 11.0),
    (1973, 1, 12.0),
    (1974, 1, 13.0),
    (1975, 1, 14.0),
    (1976, 1, 15.0),
    (1977, 1, 16.0),
    (1978, 1, 17.0),
    (1979, 1, 18.0),
    (1980, 1, 19.0),
    (1981, 7, 20.0),
    (1982, 7, 21.0),
    (1983, 7, 22.0),
    (1985, 7, 23.0),
    (1988, 1, 24.0),
    (1990, 1, 25.0),
    (1991, 1, 26.0),
    (1992, 7, 27.0),
    (1993, 7, 28.0),
    (1994, 7, 29.0),
    (1996, 1, 30.0),
    (1997, 7, 31.0),
    (1999, 1, 32.0),
    (2006, 1, 33.0),
    (2009, 1, 34.0),
    (2012, 7, 35.0),
    (2015, 7, 36.0),
    (2017, 1, 37.0),
];

/// A date and time of day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Calendar {
    pub date: Date,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl Calendar {
    /// The Julian day of this instant, in the same time scale.
    pub fn julian_day(self) -> f64 {
        let seconds = self.hour * 3600 + self.minute * 60 + self.second;
        self.date.julian_day() + f64::from(seconds) / DAY
    }

    /// The instant of a Julian day, to the nearest second.
    pub fn from_julian_day(julian_day: f64) -> Self {
        // Whole seconds from a midnight, so that rounding carries into the date.
        let total = ((julian_day + 0.5) * DAY).round() as i64;
        let (days, seconds) = (total.div_euclid(86_400), total.rem_euclid(86_400) as u32);
        // Richards' algorithm for the Gregorian calendar.
        let f = days + 1401 + (4 * days + 274_277) / 146_097 * 3 / 4 - 38;
        let e = 4 * f + 3;
        let g = e.rem_euclid(1461) / 4;
        let h = 5 * g + 2;
        let day = (h % 153) / 5 + 1;
        let month = (h / 153 + 2) % 12 + 1;
        let year = e / 1461 - 4716 + (14 - month) / 12;
        Self {
            date: Date {
                year: year as i32,
                month: month as u32,
                day: day as u32,
            },
            hour: seconds / 3600,
            minute: seconds / 60 % 60,
            second: seconds % 60,
        }
    }
}

impl std::fmt::Display for Calendar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.date.year, self.date.month, self.date.day, self.hour, self.minute, self.second
        )
    }
}

/// TAI − UTC at a UTC instant, s. Dates before 1972 take the first value and
/// those after the table the last: leap seconds to come are not known.
fn tai_minus_utc(utc: f64) -> f64 {
    LEAP_SECONDS
        .iter()
        .rev()
        .find(|(year, month, _)| {
            let from = Date {
                year: *year,
                month: *month,
                day: 1,
            };
            utc >= from.julian_day()
        })
        .map_or(LEAP_SECONDS[0].2, |(.., seconds)| *seconds)
}

/// TDB − UTC at a UTC instant, s.
pub fn tdb_minus_utc(utc: f64) -> f64 {
    // The mean anomaly of the Earth drives the periodic part.
    let g = (357.53 + 0.985_600_28 * (utc - J2000)).to_radians();
    tai_minus_utc(utc) + 32.184 + 0.001_658 * g.sin() + 0.000_014 * (2.0 * g).sin()
}

pub fn utc_to_tdb(utc: f64) -> f64 {
    utc + tdb_minus_utc(utc) / DAY
}

pub fn tdb_to_utc(tdb: f64) -> f64 {
    // The difference hardly changes over the minute between the two.
    let first = tdb - tdb_minus_utc(tdb) / DAY;
    tdb - tdb_minus_utc(first) / DAY
}

/// The UTC Julian day of a Unix time in seconds.
pub fn unix_to_julian_day(seconds: f64) -> f64 {
    UNIX_EPOCH + seconds / DAY
}

/// Equatorial (ICRF) coordinates of a vector given in the J2000 ecliptic.
pub fn ecliptic_to_equatorial([x, y, z]: [f64; 3]) -> [f64; 3] {
    let (sin, cos) = OBLIQUITY.sin_cos();
    [x, cos * y - sin * z, sin * y + cos * z]
}

/// J2000 ecliptic coordinates of an equatorial (ICRF) vector.
pub fn equatorial_to_ecliptic([x, y, z]: [f64; 3]) -> [f64; 3] {
    let (sin, cos) = OBLIQUITY.sin_cos();
    [x, cos * y + sin * z, -sin * y + cos * z]
}
