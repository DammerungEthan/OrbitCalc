//! Main workspace: controls and current results.

use eframe::egui;

use super::widgets;
use crate::app::OrbitState;

pub fn show(ui: &mut egui::Ui, state: &mut OrbitState) {
    egui::Panel::left("controls")
        .default_size(340.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                widgets::body_selector(ui, state);
                ui.separator();
                ui.strong("Orbital elements");
                widgets::element_fields(ui, state, false);
                ui.add_space(6.0);
                ui.label("Move the spacecraft (ν)");
                widgets::true_anomaly_slider(ui, state);
                ui.add_space(6.0);
                if ui.button("Reset parameters").clicked() {
                    state.input = Default::default();
                }
            });
        });
    state.refresh();
    egui::CentralPanel::default().show(ui, |ui| {
        ui.strong("Results");
        widgets::summary(ui, state);
        widgets::warnings(ui, state);
    });
}
