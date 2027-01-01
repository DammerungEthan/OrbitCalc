//! Main workspace: controls, orbit view and current results.

use eframe::egui;

use super::widgets;
use crate::app::OrbitState;
use crate::visualization::View;

pub fn show(ui: &mut egui::Ui, state: &mut OrbitState, view: &mut View) {
    egui::Panel::left("controls")
        .default_size(340.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                widgets::body_selector(ui, state);
                ui.separator();
                ui.strong(state.lang.pick("Orbital elements", "Elementos orbitales"));
                widgets::element_fields(ui, state, false);
                ui.add_space(6.0);
                ui.label(
                    state
                        .lang
                        .pick("Move the spacecraft (ν)", "Mover la nave (ν)"),
                );
                widgets::true_anomaly_slider(ui, state);
                widgets::playback_controls(ui, state);
                ui.add_space(6.0);
                let reset = state
                    .lang
                    .pick("Reset parameters", "Restablecer parámetros");
                if ui.button(reset).clicked() {
                    state.input = Default::default();
                    state.playback = None;
                }
            });
        });
    state.refresh();
    // After the controls, so that an edit made this frame is picked up.
    let frame_seconds = ui.input(|i| i.stable_dt);
    state.animate(frame_seconds);
    egui::Panel::right("results")
        .default_size(290.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.strong(state.lang.pick("Results", "Resultados"));
                    widgets::summary(ui, state);
                    ui.add_space(6.0);
                    widgets::warnings(ui, state);
                });
        });
    egui::CentralPanel::default().show(ui, |ui| view.show(ui, state.lang, &state.solved));
}
