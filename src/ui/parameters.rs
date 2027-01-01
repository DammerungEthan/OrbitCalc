//! All input fields with explanations.

use eframe::egui;

use super::widgets;
use crate::app::OrbitState;

pub fn show(ui: &mut egui::Ui, state: &mut OrbitState) {
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.heading("Orbital parameters");
                ui.add_space(8.0);
                widgets::body_selector(ui, state);
                ui.separator();
                widgets::element_fields(ui, state, true);
                ui.separator();
                widgets::mass_field(ui, state);
                ui.weak("Only used for total energy and angular momentum.");
                ui.separator();
                state.refresh();
                widgets::warnings(ui, state);
            });
    });
}
