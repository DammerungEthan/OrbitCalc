//! How long the air takes to bring an orbit down.

use eframe::egui::{self, Stroke, Vec2};
use orbitcalc::physics::atmosphere::{Decay, decay};
use orbitcalc::physics::{BodyId, OrbitError};

use super::super::widgets::format_number;
use super::limits;
use crate::app::OrbitState;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

pub struct Page {
    drag_coefficient: f64,
    area: f64,
    /// The last computation and what it was for.
    cache: Option<([f64; 3], Result<Decay, OrbitError>)>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            drag_coefficient: 2.2,
            area: 1.0,
            cache: None,
        }
    }
}

/// A round step that gives a handful of grid lines.
fn step(range: f64) -> f64 {
    let raw = range.max(1e-9) / 5.0;
    let power = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|s| *s >= raw)
        .unwrap_or(power)
}

pub fn show(ui: &mut egui::Ui, state: &OrbitState, page: &mut Page) {
    let lang = state.lang;
    limits(
        ui,
        lang.pick(
            "Static average atmosphere: solar activity changes the density several times \
             over, so take the time as an order of magnitude. Drag only.",
            "Atmósfera media fija: la actividad solar cambia la densidad varias veces, así \
             que toma el tiempo como un orden de magnitud. Solo rozamiento.",
        ),
    );
    let earth = BodyId::Earth.data();
    let solution = match &state.solved {
        Ok(solution) if solution.body_name == earth.name => solution,
        _ => {
            ui.label(lang.pick(
                "The atmosphere model is for the Earth: choose it as the central body.",
                "El modelo de atmósfera es de la Tierra: elígela como cuerpo central.",
            ));
            return;
        }
    };
    ui.horizontal(|ui| {
        ui.label(lang.pick("Drag coefficient", "Coeficiente de arrastre"));
        ui.add(
            egui::DragValue::new(&mut page.drag_coefficient)
                .speed(0.01)
                .range(0.1..=10.0),
        );
        ui.label(lang.pick("Cross-section", "Sección frontal"));
        ui.add(
            egui::DragValue::new(&mut page.area)
                .speed(0.1)
                .range(0.001..=1e5)
                .suffix(" m²"),
        );
    });
    let mass = state.input.spacecraft_mass_kg;
    ui.weak(format!(
        "{}: {} kg",
        lang.pick(
            "Mass (from the orbital parameters)",
            "Masa (de los parámetros orbitales)"
        ),
        format_number(mass)
    ));
    let shape = solution.shape();
    let (Some(a), true) = (shape.semi_major_axis(), shape.eccentricity() < 1.0) else {
        ui.label(lang.pick(
            "This only applies to elliptic orbits.",
            "Solo se aplica a órbitas elípticas.",
        ));
        return;
    };
    let ballistic = page.drag_coefficient * page.area / mass;
    let key = [ballistic, a, shape.eccentricity()];
    if page.cache.as_ref().is_none_or(|(old, _)| *old != key) {
        let result = decay(
            solution.mu,
            earth.radius,
            ballistic,
            a,
            shape.eccentricity(),
        );
        page.cache = Some((key, result));
    }
    let Some((_, Ok(result))) = &page.cache else {
        ui.colored_label(
            ui.visuals().error_fg_color,
            lang.pick(
                "Give the spacecraft a positive mass.",
                "Da a la nave una masa positiva.",
            ),
        );
        return;
    };
    let days = |s: f64| s / 86_400.0;
    ui.strong(match result.reentry {
        Some(time) => format!(
            "{}: {} {} ({} {})",
            lang.pick("Comes down in about", "Cae en unos"),
            format_number(days(time)),
            lang.pick("days", "días"),
            format_number(days(time) / 365.25),
            lang.pick("years", "años"),
        ),
        None => lang
            .pick(
                "Still up after 200 years.",
                "Sigue en órbita pasados 200 años.",
            )
            .to_owned(),
    });
    let end = days(result.samples.last().map_or(1.0, |s| s.time)).max(1e-3);
    let top = result
        .samples
        .iter()
        .map(|s| s.apoapsis / 1e3)
        .fold(100.0, f64::max);
    let size = Vec2::new(ui.available_width(), 300.0);
    let chart = Chart::new(ui, size, [0.0, end], [0.0, top * 1.05], false);
    chart.grid(step(end), step(top), |v| {
        format!("{}", (v * 1e6).round() / 1e6)
    });
    for (color, pick) in [(colors().apsis, false), (colors().spacecraft, true)] {
        let line: Vec<[f64; 2]> = result
            .samples
            .iter()
            .map(|s| {
                let altitude = if pick { s.apoapsis } else { s.periapsis };
                [days(s.time), altitude / 1e3]
            })
            .collect();
        chart.line(&line, Stroke::new(2.0, color));
    }
    ui.label(lang.pick(
        "Altitude in km against days: periapsis and apoapsis.",
        "Altitud en km frente a días: periapsis y apoapsis.",
    ));
}
