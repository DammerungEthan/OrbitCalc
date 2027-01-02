//! The laboratory against recorded answers of JPL's services (2027-01-01) and
//! values obtained outside the library.

// The values keep every digit JPL published.
#![allow(clippy::excessive_precision)]

use orbitcalc::i18n::Lang;
use orbitcalc::models::{
    Center, HorizonsError, Search, Trajectory, approaches_url, parse_approaches, parse_search,
    search_url, vectors_url,
};
use orbitcalc::physics::ephemeris::{AU, Date};
use orbitcalc::physics::time::{
    Calendar, ecliptic_to_equatorial, equatorial_to_ecliptic, tdb_minus_utc, tdb_to_utc, utc_to_tdb,
};

const GEOCENTRIC: &str = include_str!("data/apophis_geo.txt");
const APOPHIS: &str = include_str!("data/apophis_sun.txt");
const EARTH: &str = include_str!("data/earth_sun.txt");

fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Calendar {
    Calendar {
        date: Date { year, month, day },
        hour,
        minute,
        second: 0,
    }
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
}

#[test]
fn tdb_minus_utc_matches_horizons() {
    // Horizons observer tables, quantity 30.
    for (when, seconds) in [
        (utc(2000, 1, 1, 12, 0), 64.183903),
        (utc(2016, 7, 1, 0, 0), 68.184084),
        (utc(2020, 1, 1, 0, 0), 69.183900),
        (utc(2026, 1, 1, 0, 0), 69.183920),
    ] {
        let jd = when.julian_day();
        assert!((tdb_minus_utc(jd) - seconds).abs() < 1e-4, "{when}");
        assert!((tdb_to_utc(utc_to_tdb(jd)) - jd).abs() < 1e-8);
    }
}

#[test]
fn calendar_dates_round_trip_and_carry_over() {
    // JPL dates this Julian day 2029-Apr-13 21:46.
    let shown = Calendar::from_julian_day(2_462_240.407_091_969);
    assert_eq!(shown.to_string(), "2029-04-13 21:46:13");
    assert_eq!(
        Calendar::from_julian_day(utc(2027, 12, 31, 23, 0).julian_day() + 2.0 / 24.0),
        utc(2028, 1, 1, 1, 0)
    );
    assert_eq!(
        Calendar::from_julian_day(utc(2028, 2, 28, 12, 0).julian_day() + 1.0),
        utc(2028, 2, 29, 12, 0)
    );
    for k in 0..2000 {
        let jd = 2_415_020.5 + 37.25 * f64::from(k);
        let back = Calendar::from_julian_day(jd).julian_day();
        assert!((back - jd).abs() < 1e-5, "{jd}");
    }
}

#[test]
fn the_two_frames_match_horizons() {
    // The same state of Apophis in both, km.
    let ecliptic = [
        3.270765597164631e4,
        5.298834489096337e4,
        1.916890696777030e4,
    ];
    let equatorial = [
        3.270765597164631e4,
        4.099090264023095e4,
        3.866468142066896e4,
    ];
    assert!(distance(ecliptic_to_equatorial(ecliptic), equatorial) < 1e-3);
    assert!(distance(equatorial_to_ecliptic(equatorial), ecliptic) < 1e-3);
}

#[test]
fn a_recorded_table_is_read() {
    let path = Trajectory::parse(GEOCENTRIC).expect("table");
    assert_eq!(path.center, Center::Earth);
    assert_eq!(path.target, "99942 Apophis (2004 MN4) [JPL#220]");
    assert_eq!(path.retrieved, "Fri Jan  1 17:09:39 2027");
    assert_eq!(path.samples().len(), 145);
    assert_eq!(path.span(), (2_462_238.5, 2_462_241.5));
    assert_eq!(
        Trajectory::parse(APOPHIS).expect("table").center,
        Center::Sun
    );
}

#[test]
fn a_damaged_table_gives_a_clear_error() {
    let parse = |text: &str| Trajectory::parse(text).expect_err("damaged");
    assert_eq!(parse("hello"), HorizonsError::NotVectors);
    assert_eq!(
        parse(&GEOCENTRIC.replace("$$EOE", "")),
        HorizonsError::NotVectors
    );
    assert_eq!(
        parse(&GEOCENTRIC.replace("KM-S", "FURLONGS")),
        HorizonsError::Units
    );
    assert_eq!(
        parse(&GEOCENTRIC.replace("Earth (399)", "Mars (499)")),
        HorizonsError::Center
    );
    assert_eq!(
        parse(&GEOCENTRIC.replace("2462238.520833333", "what")),
        HorizonsError::Row(2)
    );
    assert_ne!(
        HorizonsError::Row(2).message(Lang::En),
        HorizonsError::Row(2).message(Lang::Es)
    );
}

#[test]
fn the_closest_approach_of_apophis_matches_jpl() {
    let closest = Trajectory::parse(GEOCENTRIC).expect("table").closest();
    // The close-approach service: 0.000254090910 au at JD 2462240.407092 (TDB),
    // 7.422538957 km/s.
    assert!((closest.julian_day - 2_462_240.407_092).abs() * 86_400.0 < 5.0);
    assert!((closest.distance - 0.000_254_090_910 * AU).abs() < 2e3);
    assert!((closest.speed - 7_422.538_957).abs() < 1.0);
    assert!(!closest.at_edge);
}

#[test]
fn interpolation_matches_horizons_between_rows() {
    // Horizons at dates between the ten-day rows, km.
    let dates = [2_462_142.5, 2_462_212.5, 2_462_281.5];
    let apophis = [
        [
            -9.172496041213612e7,
            1.315198794837594e8,
            -9.189345858603582e6,
        ],
        [
            -1.595342326933131e8,
            6.804374132705189e5,
            -3.805037338225255e6,
        ],
        [
            -4.584974682227677e7,
            -1.277690918282521e8,
            3.831430814914815e6,
        ],
    ];
    let earth = [
        [
            -3.941483408044384e7,
            1.417245004155516e8,
            -8.780710912249982e3,
        ],
        [
            -1.485348620601425e8,
            9.671223674461767e6,
            -2.168062924407423e2,
        ],
        [
            -6.718254962733130e7,
            -1.358027295202664e8,
            9.892426668867469e3,
        ],
    ];
    for (table, expected) in [(APOPHIS, apophis), (EARTH, earth)] {
        let path = Trajectory::parse(table).expect("table");
        for (jd, km) in dates.into_iter().zip(expected) {
            let found = path.state_at(jd).expect("inside").position;
            // Ten-day rows: the app asks for two-day ones, 600 times finer.
            assert!(distance(found, km.map(|x| x * 1e3)) < 2e6, "{jd}");
        }
    }
}

#[test]
fn the_two_body_prediction_matches_an_independent_one() {
    let path = Trajectory::parse(GEOCENTRIC).expect("table");
    // 2029-04-13 12:00 TDB.
    let start = 2_462_240.0;
    let conic = path.conic_from(start).expect("orbit");
    let published = |jd| path.state_at(jd).expect("inside").position;
    assert!(distance(conic.position_at(start).expect("now"), published(start)) < 1.0);
    // Universal-variable propagation of the same row in Python: position (km)
    // and distance from the published one.
    for (jd, km, error_km) in [
        (2_462_240.25, [-91_650.55, -21_984.68, -19_262.02], 6.866),
        (2_462_240.5, [32_729.56, 52_990.49, 19_169.52], 22.016),
        (2_462_241.0, [287_736.69, 122_464.50, 75_024.97], 33.683),
        (2_462_239.5, [-375_178.37, -276_240.51, -129_562.14], 40.328),
    ] {
        let predicted = conic.position_at(jd).expect("later");
        assert!(distance(predicted, km.map(|x| x * 1e3)) < 100.0, "{jd}");
        assert!((distance(predicted, published(jd)) - error_km * 1e3).abs() < 100.0);
    }
}

#[test]
fn recorded_answers_of_the_search_services_are_read() {
    let approaches = parse_approaches(include_str!("data/cad.json")).expect("approaches");
    assert_eq!(approaches.len(), 1);
    assert_eq!(approaches[0].designation, "99942");
    assert_eq!(approaches[0].name, "99942 Apophis (2004 MN4)");
    assert!((approaches[0].distance - 38_011.4e3).abs() < 100.0);
    assert_eq!(parse_approaches(r#"{"count":0}"#), Ok(Vec::new()));
    assert!(parse_approaches("<html>").is_err());

    let Search::Found(object) = parse_search(include_str!("data/sbdb.json")).expect("object")
    else {
        panic!("one object");
    };
    assert_eq!(object.spk_id, "20099942");
    assert!((object.semi_major_axis - 0.922_359_220_7).abs() < 1e-9);
    assert!((object.eccentricity - 0.191_149_227_9).abs() < 1e-9);
    let Ok(Search::Several(list)) = parse_search(include_str!("data/sbdb_list.json")) else {
        panic!("several");
    };
    assert_eq!(list[0].0, "99942");
    assert_eq!(
        parse_search(include_str!("data/sbdb_none.json")),
        Ok(Search::NotFound)
    );
}

#[test]
fn addresses_are_encoded() {
    assert!(search_url(" 2004 MN4 ").contains("sstr=2004%20MN4&"));
    let url = approaches_url(utc(2027, 1, 1, 0, 0), utc(2027, 3, 1, 0, 0), 0.05);
    assert!(url.contains("date-min=2027-01-01&date-max=2027-03-01&dist-max=0.05"));
    let url = vectors_url("DES=20099942;", "500@399", 2_462_238.5, 2_462_241.5, "10m");
    assert!(url.contains("COMMAND=%27DES%3D20099942%3B%27"), "{url}");
    assert!(
        url.contains("START_TIME=%272029-04-12%2000%3A00%3A00%27"),
        "{url}"
    );
}
