//! A transfer between planets on chosen dates.

use std::f64::consts::TAU;

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Trip, TripError, YEARS, fly};
use orbitcalc::physics::BodyId;
use orbitcalc::physics::ephemeris::{AU, Date, planet_state};

use super::super::widgets::format_number;
use super::limits;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

const PLANETS: [BodyId; 8] = [
    BodyId::Mercury,
    BodyId::Venus,
    BodyId::Earth,
    BodyId::Mars,
    BodyId::Jupiter,
    BodyId::Saturn,
    BodyId::Uranus,
    BodyId::Neptune,
];

pub struct Page {
    trip: Trip,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            trip: Trip {
                from: BodyId::Earth,
                to: BodyId::Mars,
                departure: Date {
                    year: 2028,
                    month: 11,
                    day: 20,
                },
                days: 300.0,
                parking_altitude: 300e3,
            },
        }
    }
}

fn planet_box(ui: &mut egui::Ui, lang: Lang, salt: &str, planet: &mut BodyId) {
    egui::ComboBox::from_id_salt(salt)
        .selected_text(lang.term(planet.data().name))
        .show_ui(ui, |ui| {
            for choice in PLANETS {
                ui.selectable_value(planet, choice, lang.term(choice.data().name));
            }
        });
}

/// A planet's orbit round the Sun, seen from the north of the ecliptic, au.
fn orbit(planet: BodyId, julian_day: f64) -> Vec<[f64; 2]> {
    let sun = BodyId::Sun.data().mu;
    let Ok(now) = planet_state(planet, julian_day, sun) else {
        return Vec::new();
    };
    let Ok(elements) = orbitcalc::physics::KeplerianElements::from_state_vector(sun, now) else {
        return Vec::new();
    };
    let frame = elements.orientation();
    (0..=180)
        .map(|k| {
            let u = TAU * f64::from(k) / 180.0;
            let [x, y, _] = frame.to_reference(elements.shape().point_at_parameter(u));
            [x / AU, y / AU]
        })
        .collect()
}

pub fn show(ui: &mut egui::Ui, lang: Lang, page: &mut Page) {
    limits(
        ui,
        lang.pick(
            "Approximate planet positions (1800–2050) and a single arc round the Sun. No \
             gravity of the planets along the way, no course corrections.",
            "Posiciones planetarias aproximadas (1800–2050) y un solo arco alrededor del \
             Sol. Sin la gravedad de los planetas por el camino ni correcciones de rumbo.",
        ),
    );
    let trip = &mut page.trip;
    ui.horizontal_wrapped(|ui| {
        ui.label(lang.pick("From", "Desde"));
        planet_box(ui, lang, "from", &mut trip.from);
        ui.label(lang.pick("to", "hasta"));
        planet_box(ui, lang, "to", &mut trip.to);
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(lang.pick("Departure (year, month, day)", "Salida (año, mes, día)"));
        ui.add(egui::DragValue::new(&mut trip.departure.year).range(YEARS));
        ui.add(egui::DragValue::new(&mut trip.departure.month).range(1..=12));
        ui.add(egui::DragValue::new(&mut trip.departure.day).range(1..=31));
        ui.label(lang.pick("Flight", "Vuelo"));
        ui.add(
            egui::DragValue::new(&mut trip.days)
                .range(1.0..=20_000.0)
                .suffix(lang.pick(" days", " días")),
        );
        let mut altitude = trip.parking_altitude / 1e3;
        ui.label(lang.pick("Parking orbit", "Órbita de espera"));
        ui.add(
            egui::DragValue::new(&mut altitude)
                .range(0.0..=1e6)
                .suffix(" km"),
        );
        trip.parking_altitude = altitude * 1e3;
    });
    let flight = match fly(*trip) {
        Ok(flight) => flight,
        Err(error) => {
            let text = match error {
                TripError::SamePlanet => {
                    lang.pick("Choose two planets.", "Elige dos planetas distintos.")
                }
                TripError::BadDate => lang.pick(
                    "That date does not exist, or the trip leaves the years 1800–2050.",
                    "Esa fecha no existe, o el viaje sale de los años 1800–2050.",
                ),
                TripError::NoTransfer => lang.pick(
                    "No transfer for these dates: try another flight time.",
                    "No hay transferencia para esas fechas: prueba otra duración.",
                ),
            };
            ui.colored_label(ui.visuals().error_fg_color, text);
            return;
        }
    };
    egui::Grid::new("flight").striped(true).show(ui, |ui| {
        let c3 = (flight.departure_excess / 1e3).powi(2);
        for (name, value) in [
            (
                lang.pick(
                    "Excess speed on leaving (v∞)",
                    "Velocidad de exceso al salir (v∞)",
                ),
                format!("{} km/s", format_number(flight.departure_excess / 1e3)),
            ),
            ("C3", format!("{} km²/s²", format_number(c3))),
            (
                lang.pick("Δv from the parking orbit", "Δv desde la órbita de espera"),
                format!("{} km/s", format_number(flight.injection / 1e3)),
            ),
            (
                lang.pick(
                    "Excess speed on arriving (v∞)",
                    "Velocidad de exceso al llegar (v∞)",
                ),
                format!("{} km/s", format_number(flight.arrival_excess / 1e3)),
            ),
        ] {
            ui.label(name);
            ui.monospace(value);
            ui.end_row();
        }
    });
    let start = trip.departure.julian_day();
    let orbits = [orbit(trip.from, start), orbit(trip.to, start)];
    let reach = orbits
        .iter()
        .flatten()
        .map(|[x, y]| x.hypot(*y))
        .fold(0.5, f64::max)
        * 1.1;
    let size = Vec2::new(ui.available_width(), ui.available_height().max(340.0));
    let chart = Chart::new(ui, size, [-reach, reach], [-reach, reach], true);
    chart.dot([0.0, 0.0], 7.0, colors().spacecraft);
    for line in &orbits {
        chart.line(line, Stroke::new(1.0, colors().reference));
    }
    let arc: Vec<[f64; 2]> = flight.arc.iter().map(|p| [p[0] / AU, p[1] / AU]).collect();
    chart.line(&arc, Stroke::new(2.0, colors().orbit));
    for (position, planet, align) in [
        (flight.from, trip.from, Align2::LEFT_BOTTOM),
        (flight.to, trip.to, Align2::LEFT_TOP),
    ] {
        let at = [position[0] / AU, position[1] / AU];
        chart.dot(at, 5.0, colors().apsis);
        chart.text(at, align, lang.term(planet.data().name));
    }
}
