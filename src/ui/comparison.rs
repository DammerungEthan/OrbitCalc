//! The pinned orbit: what differs from it and why.

use eframe::egui;
use orbitcalc::models::{compare, explain};

use super::widgets::{format_duration, format_number};
use crate::app::OrbitState;

fn signed(value: f64, text: impl Fn(f64) -> String) -> String {
    let sign = match value {
        v if v > 0.0 => "+",
        v if v < 0.0 => "−",
        _ => "",
    };
    format!("{sign}{}", text(value.abs()))
}

pub fn show(ui: &mut egui::Ui, state: &mut OrbitState) {
    let lang = state.lang;
    ui.strong(lang.pick("Compare", "Comparar"));
    let mut choice = None;
    ui.horizontal_wrapped(|ui| {
        let pin = lang.pick("Pin this orbit", "Fijar esta órbita");
        if ui
            .add_enabled(state.solved.is_ok(), egui::Button::new(pin))
            .clicked()
        {
            choice = Some(Some(state.input));
        }
        if state.pinned.is_some() && ui.button(lang.pick("Unpin", "Quitar")).clicked() {
            choice = Some(None);
        }
    });
    if let Some(input) = choice {
        state.pin(input);
        // The picture was laid out before this click.
        ui.ctx().request_repaint();
    }
    let (Some(pinned), Ok(current)) = (&state.pinned, &state.solved) else {
        ui.weak(lang.pick(
            "Pin an orbit, change something and see what differs.",
            "Fija una órbita, cambia algo y mira qué es distinto.",
        ));
        return;
    };
    let delta = compare(pinned, current);
    let km = |m: f64| signed(m / 1e3, format_number);
    let none = || "—".to_owned();
    ui.weak(lang.pick("Current minus pinned", "Actual menos fijada"));
    egui::Grid::new("comparison")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            let mut row = |name: &str, value: String, unit: &str| {
                ui.label(format!("Δ {name}"));
                ui.monospace(value);
                ui.weak(unit);
                ui.end_row();
            };
            let period = delta
                .period
                .map_or_else(none, |t| signed(t, format_duration));
            row(lang.pick("Period", "Periodo"), period, "");
            let energy = signed(delta.specific_energy / 1e6, format_number);
            row(lang.pick("Energy", "Energía"), energy, "MJ/kg");
            row("Periapsis", km(delta.periapsis), "km");
            row("Apoapsis", delta.apoapsis.map_or_else(none, km), "km");
            let plane = format_number(delta.plane_angle.to_degrees());
            row(lang.pick("Plane", "Plano"), plane, "°");
        });
    ui.add_space(6.0);
    ui.strong(lang.pick("Why did it change?", "¿Por qué cambió?"));
    for reason in explain(pinned, current) {
        ui.label(reason.message(lang));
    }
}
