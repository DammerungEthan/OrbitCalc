//! The track over the ground of a turning body.

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::models::{GroundPoint, ground_track};

use super::widgets::{format_duration, format_number};
use crate::app::OrbitState;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

/// Shown for open orbits, which have no period, s.
const OPEN_DURATION: f64 = 6.0 * 3600.0;

pub struct Track {
    orbits: f64,
    flattened: bool,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            orbits: 3.0,
            flattened: false,
        }
    }
}

/// The track cut where it wraps round from one edge to the other.
fn pieces(points: &[GroundPoint]) -> Vec<Vec<[f64; 2]>> {
    let mut pieces: Vec<Vec<[f64; 2]>> = vec![Vec::new()];
    let mut previous: Option<f64> = None;
    for point in points {
        if previous.is_some_and(|x| (point.longitude - x).abs() > 180.0) {
            pieces.push(Vec::new());
        }
        previous = Some(point.longitude);
        if let Some(piece) = pieces.last_mut() {
            piece.push([point.longitude, point.latitude]);
        }
    }
    pieces
}

pub fn show(ui: &mut egui::Ui, state: &OrbitState, page: &mut Track) {
    let lang = state.lang;
    egui::CentralPanel::default().show(ui, |ui| {
        ui.heading(lang.pick("Ground track", "Traza sobre el suelo"));
        ui.horizontal_wrapped(|ui| {
            ui.label(lang.pick("Revolutions", "Vueltas"));
            ui.add(egui::Slider::new(&mut page.orbits, 0.5..=30.0).logarithmic(true));
            ui.checkbox(
                &mut page.flattened,
                lang.pick(
                    "Include J2 drift (added model)",
                    "Incluir deriva J2 (modelo añadido)",
                ),
            );
        });
        let solution = match &state.solved {
            Ok(solution) => solution,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
                return;
            }
        };
        let duration = solution
            .period
            .map_or(OPEN_DURATION, |period| period * page.orbits);
        let count = (page.orbits * 360.0).clamp(360.0, 4000.0) as u32;
        let points = match ground_track(&state.input, duration, count, page.flattened) {
            Ok(points) => points,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
                return;
            }
        };
        ui.label(format!(
            "{}: {}",
            lang.pick("Time shown", "Tiempo mostrado"),
            format_duration(duration)
        ));
        if let (Some(first), Some(last), Some(period)) =
            (points.first(), points.last(), solution.period)
        {
            let shift = (last.longitude - first.longitude + 540.0).rem_euclid(360.0) - 180.0;
            if page.orbits.fract() == 0.0 {
                let each = shift / page.orbits;
                ui.label(format!(
                    "{}: {}° ({} {})",
                    lang.pick(
                        "Shift of longitude per revolution (positive eastwards)",
                        "Desplazamiento en longitud por vuelta (positivo al este)"
                    ),
                    format_number(each),
                    lang.pick("period", "periodo"),
                    format_duration(period)
                ));
            }
        }
        ui.weak(lang.pick(
            "Latitude and longitude, no map. The prime meridian is placed under the \
             reference +X axis now; the body is a sphere that turns evenly.",
            "Latitud y longitud, sin mapa. El meridiano cero se sitúa ahora bajo el eje +X \
             de referencia; el cuerpo es una esfera que gira uniformemente.",
        ));
        let width = ui.available_width();
        let height = ui.available_height().min(width * 0.52).max(200.0);
        let chart = Chart::new(
            ui,
            Vec2::new(width, height),
            [-180.0, 180.0],
            [-90.0, 90.0],
            false,
        );
        chart.grid(30.0, 30.0, |v| format!("{v:.0}°"));
        for piece in pieces(&points) {
            chart.line(&piece, Stroke::new(1.8, colors().orbit));
        }
        if let Some(first) = points.first() {
            let at = [first.longitude, first.latitude];
            chart.dot(at, 5.0, colors().spacecraft);
            chart.text(at, Align2::LEFT_BOTTOM, lang.pick("now", "ahora"));
        }
        if let Some(last) = points.last() {
            let at = [last.longitude, last.latitude];
            chart.dot(at, 4.0, colors().velocity);
            chart.text(at, Align2::LEFT_TOP, lang.pick("end", "final"));
        }
    });
}
