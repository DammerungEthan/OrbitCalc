//! The track over the ground of a turning body.

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{GroundPoint, ModelError, OrbitInput, ground_passes, ground_track};
use orbitcalc::physics::ground_track::Pass;
use orbitcalc::physics::time::Calendar;

use super::predictions::date_after;
use super::widgets::{format_duration, format_number, value_field};
use crate::app::OrbitState;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

/// Shown for open orbits, which have no period, s.
const OPEN_DURATION: f64 = 6.0 * 3600.0;

pub struct Track {
    orbits: f64,
    flattened: bool,
    /// Look for the passes over a point.
    watching: bool,
    /// Latitude and east longitude of the point, degrees.
    observer: [f64; 2],
    minimum_deg: f64,
    /// The last search, to repeat it only when something changes.
    found: Option<(Search, Result<Vec<Pass>, ModelError>)>,
}

/// What a search for passes depends on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Search {
    input: OrbitInput,
    observer: [f64; 2],
    minimum_deg: f64,
    duration: f64,
    flattened: bool,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            orbits: 3.0,
            flattened: false,
            watching: false,
            observer: [0.0, 0.0],
            minimum_deg: 10.0,
            found: None,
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

/// Latitude, longitude and minimum elevation, and whether they make sense.
fn observer_fields(ui: &mut egui::Ui, lang: Lang, page: &mut Track) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(
            &mut page.watching,
            lang.pick("Passes over a point", "Pasos sobre un punto"),
        );
        if !page.watching {
            return false;
        }
        let [latitude, longitude] = &mut page.observer;
        ui.label(lang.pick("Latitude (°)", "Latitud (°)"));
        value_field(ui, "observer_latitude", latitude);
        ui.label(lang.pick("East longitude (°)", "Longitud este (°)"));
        value_field(ui, "observer_longitude", longitude);
        ui.label(lang.pick("Lowest elevation (°)", "Elevación mínima (°)"));
        value_field(ui, "observer_elevation", &mut page.minimum_deg);
        let valid = latitude.abs() <= 90.0
            && longitude.abs() <= 360.0
            && (0.0..90.0).contains(&page.minimum_deg);
        if !valid {
            ui.colored_label(
                ui.visuals().error_fg_color,
                lang.pick(
                    "Latitude within ±90°, longitude within ±360°, elevation from 0° to 90°.",
                    "Latitud dentro de ±90°, longitud dentro de ±360°, elevación de 0° a 90°.",
                ),
            );
        }
        valid
    })
    .inner
}

fn pass_table(ui: &mut egui::Ui, lang: Lang, list: &[Pass], reference: Option<Calendar>) {
    if list.is_empty() {
        ui.weak(lang.pick(
            "No pass in the time shown.",
            "Ningún paso en el tiempo mostrado.",
        ));
        return;
    }
    egui::Grid::new("passes")
        .num_columns(4)
        .striped(true)
        .spacing([24.0, 4.0])
        .show(ui, |ui| {
            for (en, es) in [
                ("Rises in", "Sale dentro de"),
                ("Lasts", "Dura"),
                ("Highest (°)", "Máxima (°)"),
            ] {
                ui.strong(lang.pick(en, es));
            }
            ui.end_row();
            for pass in list {
                ui.monospace(if pass.rises_before {
                    lang.pick("already up", "ya visible").to_owned()
                } else {
                    format_duration(pass.rise)
                });
                let lasts = format_duration(pass.set - pass.rise);
                // Still up when the search ends: it lasts at least that.
                ui.monospace(if pass.sets_after {
                    format!("≥ {lasts}")
                } else {
                    lasts
                });
                // Cut while still climbing: it may get higher later.
                let highest = format_number(pass.elevation.to_degrees());
                ui.monospace(if pass.sets_after && pass.set - pass.peak < 1.0 {
                    format!("≥ {highest}")
                } else {
                    highest
                });
                if let Some(date) = date_after(reference, pass.rise) {
                    ui.monospace(date);
                }
                ui.end_row();
            }
        });
}

pub fn show(ui: &mut egui::Ui, state: &OrbitState, page: &mut Track, reference: Option<Calendar>) {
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
        let watching = observer_fields(ui, lang, page);
        let width = ui.available_width();
        // Room for the table under the chart.
        let share = if watching { 0.62 } else { 1.0 };
        let height = (ui.available_height() * share).min(width * 0.52).max(200.0);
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
        if !watching {
            return;
        }
        let [latitude, longitude] = page.observer;
        let at = [(longitude + 180.0).rem_euclid(360.0) - 180.0, latitude];
        chart.dot(at, 5.0, colors().apsis);
        chart.text(at, Align2::LEFT_BOTTOM, lang.pick("point", "punto"));
        let search = Search {
            input: state.input,
            observer: page.observer,
            minimum_deg: page.minimum_deg,
            duration,
            flattened: page.flattened,
        };
        if page.found.as_ref().is_none_or(|(old, _)| *old != search) {
            let result = ground_passes(
                &search.input,
                search.observer,
                search.minimum_deg,
                search.duration,
                search.flattened,
            );
            page.found = Some((search, result));
        }
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| match &page.found {
                Some((_, Ok(list))) => pass_table(ui, lang, list, reference),
                Some((_, Err(error))) => {
                    ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
                }
                None => {}
            });
    });
}
