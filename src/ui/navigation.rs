//! Top navigation bar.

use eframe::egui;

use super::Page;

pub fn show(ui: &mut egui::Ui, page: &mut Page) {
    egui::Panel::top("navigation").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.heading("OrbitCalc");
            ui.separator();
            for (target, label) in [
                (Page::Simulator, "Orbit Simulator"),
                (Page::Parameters, "Orbital Parameters"),
                (Page::Calculations, "Calculations"),
                (Page::ReferenceData, "Reference Data"),
                (Page::About, "About"),
            ] {
                ui.selectable_value(page, target, label);
            }
        });
        ui.add_space(2.0);
    });
}
