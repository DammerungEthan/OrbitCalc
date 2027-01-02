//! How a flattened body turns the orbit.

use eframe::egui;
use orbitcalc::models::{j2_drift, with_j2};

use super::super::widgets::format_number;
use super::limits;
use crate::app::OrbitState;

const DAY: f64 = 86_400.0;
/// The node of a Sun-synchronous orbit turns once a year, °/day.
const SUN_RATE: f64 = 360.0 / 365.2422;

pub struct Page {
    days: f64,
}

impl Default for Page {
    fn default() -> Self {
        Self { days: 10.0 }
    }
}

pub fn show(ui: &mut egui::Ui, state: &OrbitState, page: &mut Page) {
    let lang = state.lang;
    limits(
        ui,
        lang.pick(
            "Only the average drift caused by J2. No other harmonics, drag or third bodies.",
            "Solo la deriva media que causa J2. Sin otros armónicos, rozamiento ni terceros \
             cuerpos.",
        ),
    );
    let solution = match &state.solved {
        Ok(solution) => solution,
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
            return;
        }
    };
    let rates = match j2_drift(&state.input, solution) {
        Ok(rates) => rates,
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
            return;
        }
    };
    let per_day = |rate: f64| (rate * DAY).to_degrees();
    egui::Grid::new("j2_rates").striped(true).show(ui, |ui| {
        for (name, rate) in [
            (
                lang.pick("Ascending node Ω", "Nodo ascendente Ω"),
                rates.raan,
            ),
            (
                lang.pick("Argument of periapsis ω", "Argumento del periapsis ω"),
                rates.argument,
            ),
        ] {
            ui.label(name);
            ui.monospace(format!(
                "{} °/{}",
                format_number(per_day(rate)),
                lang.pick("day", "día")
            ));
            ui.end_row();
        }
    });
    if (per_day(rates.raan) - SUN_RATE).abs() < 0.01 {
        ui.label(lang.pick(
            "Sun-synchronous: the orbit's plane keeps its angle to the Sun.",
            "Heliosíncrona: el plano de la órbita mantiene su ángulo con el Sol.",
        ));
    }
    if per_day(rates.argument).abs() < 0.01 {
        ui.label(lang.pick(
            "The periapsis stays put: this is why Molniya orbits use 63.4°.",
            "El periapsis no se mueve: por eso las órbitas Molniya usan 63.4°.",
        ));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(lang.pick("After", "Al cabo de"));
        ui.add(
            egui::DragValue::new(&mut page.days)
                .speed(0.5)
                .range(0.0..=36_500.0),
        );
        ui.label(lang.pick("days", "días"));
    });
    if let Ok(later) = with_j2(&state.input, page.days * DAY) {
        ui.monospace(format!(
            "Ω = {}°   ω = {}°",
            format_number(later.raan_deg),
            format_number(later.argument_of_periapsis_deg),
        ));
    }
}
