//! About page.

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.heading(concat!("OrbitCalc ", env!("CARGO_PKG_VERSION")));
        ui.label("Classical two-body (Keplerian) orbital mechanics.");
        ui.add_space(8.0);
        ui.strong("Assumptions");
        ui.label("• Two point masses; the spacecraft's mass does not affect the motion.");
        ui.label("• No oblateness, drag, radiation pressure, third bodies or maneuvers.");
        ui.label("• SI units internally; km, km/s and degrees on screen.");
        ui.add_space(8.0);
        ui.label("For education. Not for mission planning. MIT license.");
    });
}
