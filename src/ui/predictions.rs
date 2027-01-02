//! Future position, upcoming events and a table of predictions.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{
    Event, EventKind, Prediction, Solution, crossings, predict, upcoming_events, with_j2,
};
use orbitcalc::physics::time::Calendar;

use super::lab::date_fields;
use super::widgets::{format_duration, format_number, value_field};
use crate::app::OrbitState;
use crate::net;
use crate::visualization::Future;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Seconds,
    Minutes,
    Hours,
    Days,
}

impl Unit {
    fn seconds(self) -> f64 {
        match self {
            Self::Seconds => 1.0,
            Self::Minutes => 60.0,
            Self::Hours => 3_600.0,
            Self::Days => 86_400.0,
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Seconds => "s",
            Self::Minutes => "min",
            Self::Hours => "h",
            Self::Days => "d",
        }
    }
}

/// What the user is asking about.
pub struct Forecast {
    ahead: f64,
    unit: Unit,
    /// Altitude to look for, or distance from the centre when the body's radius
    /// is unknown, km.
    height_km: f64,
    rows: u32,
    /// Also show where the `J2` drift would leave the orbit.
    flattened: bool,
    /// The instant of the spacecraft's current position, UTC. With it, events
    /// are dated.
    reference: Option<Calendar>,
    /// Show the predicted position on the drawing of the simulator.
    marked: bool,
}

impl Default for Forecast {
    fn default() -> Self {
        Self {
            ahead: 1.0,
            unit: Unit::Hours,
            height_km: 5_000.0,
            rows: 12,
            flattened: false,
            reference: None,
            marked: false,
        }
    }
}

impl Forecast {
    /// The instant of the spacecraft's current position, if the user gave it.
    pub fn reference(&self) -> Option<Calendar> {
        self.reference
    }

    /// The chosen time ahead, s.
    fn seconds(&self) -> f64 {
        self.ahead * self.unit.seconds()
    }

    /// The point to mark on the drawing: none if not asked for, if the orbit
    /// cannot reach that time or if the spacecraft hits the body first.
    pub fn mark(&self, lang: Lang, solution: &Solution) -> Option<Future> {
        let predicted = predict(solution, self.seconds()).ok()?;
        (self.marked && !predicted.after_impact).then(|| Future {
            true_anomaly: predicted.true_anomaly,
            label: lang.fill(
                "In {time}",
                "Dentro de {time}",
                &[("time", &format_duration(predicted.after))],
            ),
        })
    }
}

/// Returns `true` if the user asked to see a predicted state in the simulator.
pub fn show(ui: &mut egui::Ui, state: &OrbitState, forecast: &mut Forecast) -> Option<f64> {
    let lang = state.lang;
    let mut jump = None;
    egui::CentralPanel::default().show(ui, |ui| {
        let solution = match &state.solved {
            Ok(solution) => solution,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
                return;
            }
        };
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.heading(lang.pick("Predictions", "Predicciones"));
                ui.label(lang.pick(
                    "Times count from the spacecraft's current position.",
                    "Los tiempos se cuentan desde la posición actual de la nave.",
                ));
                ui.weak(lang.pick(
                    "Ideal two-body motion. Real satellites drift from this: Earth's \
                     flattening alone turns a low orbit by several degrees a day.",
                    "Movimiento ideal de dos cuerpos. Un satélite real se aparta: solo el \
                     achatamiento de la Tierra gira una órbita baja varios grados al día.",
                ));
                reference_date(ui, lang, forecast);
                ui.add_space(8.0);
                jump = future_state(ui, lang, solution, forecast);
                flattening(ui, state, forecast);
                let ahead = forecast.seconds();
                if let Some(date) = date_after(forecast.reference, ahead) {
                    ui.strong(date);
                }
                ui.separator();
                events(ui, lang, solution, forecast.reference);
                ui.separator();
                height_search(ui, lang, solution, forecast);
                ui.separator();
                table(ui, lang, solution, forecast);
            });
    });
    jump
}

fn future_state(
    ui: &mut egui::Ui,
    lang: Lang,
    solution: &Solution,
    forecast: &mut Forecast,
) -> Option<f64> {
    ui.strong(lang.pick("Where will it be?", "¿Dónde estará?"));
    ui.horizontal(|ui| {
        ui.label(lang.pick("In", "Dentro de"));
        value_field(ui, "prediction_ahead", &mut forecast.ahead);
        for unit in [Unit::Seconds, Unit::Minutes, Unit::Hours, Unit::Days] {
            ui.selectable_value(&mut forecast.unit, unit, unit.symbol());
        }
    });
    let p = match predict(solution, forecast.seconds()) {
        Ok(p) => p,
        Err(_) => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                lang.pick(
                    "Enter a finite time that this orbit can reach.",
                    "Escribe un tiempo finito que esta órbita pueda alcanzar.",
                ),
            );
            return None;
        }
    };
    if p.after_impact {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            lang.pick(
                "The spacecraft hits the body before then: this is only where the orbit \
                 would lead if the body were not there.",
                "La nave choca con el cuerpo antes: esto es solo adonde llevaría la órbita \
                 si el cuerpo no estuviera.",
            ),
        );
    }
    egui::Grid::new("prediction")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            let mut row = |name: &str, value: String, unit: &str| {
                ui.label(name);
                ui.monospace(value);
                ui.weak(unit);
                ui.end_row();
            };
            let degrees = |radians: f64| format_number(radians.to_degrees());
            row(
                lang.pick("True anomaly ν", "Anomalía verdadera ν"),
                degrees(p.true_anomaly),
                "°",
            );
            row(
                lang.pick("Radius", "Radio"),
                format_number(p.radius / 1e3),
                "km",
            );
            if let Some(altitude) = p.altitude {
                row(
                    lang.pick("Altitude", "Altitud"),
                    format_number(altitude / 1e3),
                    "km",
                );
            }
            row(
                lang.pick("Speed", "Velocidad"),
                format_number(p.speed / 1e3),
                "km/s",
            );
            for (name, value) in ["X", "Y", "Z"].into_iter().zip(p.position) {
                row(name, format_number(value / 1e3), "km");
            }
            row(
                lang.pick("Angle above the plane", "Ángulo sobre el plano"),
                degrees(p.latitude),
                "°",
            );
            row(
                lang.pick("Angle from X, on the plane", "Ángulo desde X, en el plano"),
                degrees(p.longitude),
                "°",
            );
            if let Some(revolutions) = p.revolutions {
                row(
                    lang.pick("Whole revolutions", "Vueltas completas"),
                    format!("{revolutions:.0}"),
                    "",
                );
            }
        });
    ui.checkbox(
        &mut forecast.marked,
        lang.pick(
            "Mark this point on the drawing",
            "Marcar este punto en el dibujo",
        ),
    );
    ui.button(lang.pick("Show in the simulator", "Ver en el simulador"))
        .clicked()
        .then(|| p.true_anomaly.to_degrees())
}

/// The same instant with the `J2` drift. Off by default, and it changes none of
/// the other figures.
fn flattening(ui: &mut egui::Ui, state: &OrbitState, forecast: &mut Forecast) {
    let lang = state.lang;
    ui.checkbox(
        &mut forecast.flattened,
        lang.pick(
            "Also with J2 drift (added model)",
            "También con deriva J2 (modelo añadido)",
        ),
    );
    if !forecast.flattened {
        return;
    }
    match with_j2(&state.input, forecast.seconds()) {
        Ok(later) => {
            ui.monospace(format!(
                "Ω = {}°   ω = {}°   ν = {}°",
                format_number(later.raan_deg),
                format_number(later.argument_of_periapsis_deg),
                format_number(later.true_anomaly_deg),
            ));
        }
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
        }
    }
}

fn reference_date(ui: &mut egui::Ui, lang: Lang, forecast: &mut Forecast) {
    let mut dated = forecast.reference.is_some();
    let label = lang.pick(
        "Give dates: the current position is at (UTC)",
        "Dar fechas: la posición actual es del (UTC)",
    );
    if ui.checkbox(&mut dated, label).changed() {
        forecast.reference = dated.then(|| Calendar::from_julian_day(net::now()));
    }
    if let Some(reference) = &mut forecast.reference {
        date_fields(ui, reference, true);
    }
}

/// The date `after` seconds from the reference, if there is one.
pub(super) fn date_after(reference: Option<Calendar>, after: f64) -> Option<String> {
    let reference = reference.filter(|c| c.date.is_valid())?;
    let julian_day = reference.julian_day() + after / 86_400.0;
    // Beyond some millennia a calendar date means nothing.
    (julian_day.abs() < 1e7).then(|| format!("{} UTC", Calendar::from_julian_day(julian_day)))
}

fn event_name(lang: Lang, kind: EventKind) -> &'static str {
    let (en, es) = match kind {
        EventKind::Periapsis => ("Periapsis", "Periapsis"),
        EventKind::Apoapsis => ("Apoapsis", "Apoapsis"),
        EventKind::AscendingNode => ("Ascending node", "Nodo ascendente"),
        EventKind::DescendingNode => ("Descending node", "Nodo descendente"),
        EventKind::Climbing => ("On the way up", "Subiendo"),
        EventKind::Descending => ("On the way down", "Bajando"),
        EventKind::Impact => ("IMPACT", "IMPACTO"),
    };
    lang.pick(en, es)
}

fn event_grid(
    ui: &mut egui::Ui,
    lang: Lang,
    id: &str,
    list: &[Event],
    reference: Option<Calendar>,
) {
    egui::Grid::new(id)
        .num_columns(3)
        .striped(true)
        .spacing([24.0, 6.0])
        .show(ui, |ui| {
            for title in [
                ("Event", "Evento"),
                ("In", "Dentro de"),
                ("Radius (km)", "Radio (km)"),
            ] {
                ui.strong(lang.pick(title.0, title.1));
            }
            ui.end_row();
            for event in list {
                ui.label(event_name(lang, event.kind));
                ui.monospace(format_duration(event.after));
                ui.monospace(format_number(event.radius / 1e3));
                if let Some(date) = date_after(reference, event.after) {
                    ui.monospace(date);
                }
                ui.end_row();
            }
        });
}

fn events(ui: &mut egui::Ui, lang: Lang, solution: &Solution, reference: Option<Calendar>) {
    ui.strong(lang.pick("What happens next?", "¿Qué ocurrirá?"));
    let list = upcoming_events(solution);
    if list.is_empty() {
        ui.weak(lang.pick(
            "Nothing ahead: no apsides or nodes remain to be reached.",
            "Nada por delante: no quedan ápsides ni nodos por alcanzar.",
        ));
    } else {
        event_grid(ui, lang, "events", &list, reference);
    }
}

fn height_search(ui: &mut egui::Ui, lang: Lang, solution: &Solution, forecast: &mut Forecast) {
    ui.strong(lang.pick("When will it get there?", "¿Cuándo llegará?"));
    ui.horizontal(|ui| {
        ui.label(if solution.body_radius.is_some() {
            lang.pick("Altitude", "Altitud")
        } else {
            lang.pick("Distance from the centre", "Distancia al centro")
        });
        value_field(ui, "prediction_height", &mut forecast.height_km);
        ui.label("km");
    });
    let radius = forecast.height_km * 1e3 + solution.body_radius.unwrap_or(0.0);
    let list = crossings(solution, radius);
    if list.is_empty() {
        ui.weak(lang.pick(
            "The spacecraft will not cross that height, or hits the body first \
             (circular orbits never cross one).",
            "La nave no cruzará esa altura, o choca antes (una órbita circular \
             nunca cruza ninguna).",
        ));
    } else {
        event_grid(ui, lang, "crossings", &list, forecast.reference);
    }
}

/// Up to `rows + 1` predictions from now to the chosen time or the impact.
fn series(solution: &Solution, forecast: &Forecast) -> Vec<Prediction> {
    let end = forecast.seconds();
    (0..=forecast.rows)
        .filter_map(|i| predict(solution, end * f64::from(i) / f64::from(forecast.rows)).ok())
        .filter(|p| !p.after_impact)
        .collect()
}

/// Comma-separated values with full precision and a header line.
fn csv(list: &[Prediction]) -> String {
    let mut text =
        String::from("time_s,true_anomaly_deg,radius_km,altitude_km,speed_km_s,x_km,y_km,z_km\n");
    for p in list {
        let altitude = p.altitude.map_or(String::new(), |a| (a / 1e3).to_string());
        let [x, y, z] = p.position.map(|v| v / 1e3);
        text.push_str(&format!(
            "{},{},{},{altitude},{},{x},{y},{z}\n",
            p.after,
            p.true_anomaly.to_degrees(),
            p.radius / 1e3,
            p.speed / 1e3,
        ));
    }
    text
}

fn table(ui: &mut egui::Ui, lang: Lang, solution: &Solution, forecast: &mut Forecast) {
    ui.strong(lang.pick("Table up to that time", "Tabla hasta ese momento"));
    let list = series(solution, forecast);
    ui.horizontal(|ui| {
        ui.label(lang.pick("Steps", "Pasos"));
        ui.add(egui::Slider::new(&mut forecast.rows, 2..=100));
        if ui
            .button(lang.pick("Copy as CSV", "Copiar como CSV"))
            .clicked()
        {
            ui.ctx().copy_text(csv(&list));
        }
    });
    egui::Grid::new("series")
        .num_columns(5)
        .striped(true)
        .spacing([24.0, 4.0])
        .show(ui, |ui| {
            for title in [
                ("Time", "Tiempo"),
                ("ν (°)", "ν (°)"),
                ("Radius (km)", "Radio (km)"),
                ("Altitude (km)", "Altitud (km)"),
                ("Speed (km/s)", "Velocidad (km/s)"),
            ] {
                ui.strong(lang.pick(title.0, title.1));
            }
            ui.end_row();
            for p in &list {
                ui.monospace(format_duration(p.after));
                ui.monospace(format_number(p.true_anomaly.to_degrees()));
                ui.monospace(format_number(p.radius / 1e3));
                ui.monospace(p.altitude.map_or("—".into(), |a| format_number(a / 1e3)));
                ui.monospace(format_number(p.speed / 1e3));
                ui.end_row();
            }
        });
}
