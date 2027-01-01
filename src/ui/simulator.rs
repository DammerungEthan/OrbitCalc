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
    egui::Panel::right("results")
        .default_size(290.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.strong("Results");
                    widgets::summary(ui, state);
                    ui.add_space(6.0);
                    widgets::warnings(ui, state);
                });
        });
    egui::CentralPanel::default().show(ui, |ui| view.show(ui, &state.solved));
}
