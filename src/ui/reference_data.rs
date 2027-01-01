//! Table of the predefined bodies and their sources.

use eframe::egui;
use orbitcalc::physics::celestial_bodies::BODIES;
use orbitcalc::physics::constants::{GRAVITATIONAL_CONSTANT, SECONDS_PER_DAY};

use super::widgets::format_number;

pub fn show(ui: &mut egui::Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            ui.heading("Reference data");
            ui.label(
                "μ is for each body alone, without its moons. Negative rotation periods \
                 are retrograde. Retrieved 2027-01-01.",
            );
            ui.add_space(8.0);
            egui::Grid::new("bodies")
                .num_columns(7)
                .striped(true)
                .spacing([20.0, 8.0])
                .show(ui, |ui| {
                    for title in [
                        "Body",
                        "μ (km³/s²)",
                        "Radius (km)",
                        "Mass (kg) = μ/G",
                        "Rotation (d)",
                        "Source of μ",
                        "Source of radius, rotation",
                    ] {
                        ui.strong(title);
                    }
                    ui.end_row();
                    for body in &BODIES {
                        ui.label(body.name);
                        // Full precision, as published.
                        ui.monospace(format!("{}", body.mu / 1e9));
                        ui.monospace(format!("{}", body.radius / 1e3));
                        ui.monospace(format!("{:.5e}", body.mass()));
                        ui.monospace(format_number(body.rotation_period / SECONDS_PER_DAY));
                        source_link(ui, body.mu_source);
                        source_link(ui, body.physical_source);
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.label(format!(
                "G = {GRAVITATIONAL_CONSTANT:e} m³/(kg·s²) (CODATA 2018). The Sun's radius \
                 is the volumetric mean; its rotation period is the one at 16° latitude."
            ));
        });
    });
}

fn source_link(ui: &mut egui::Ui, url: &str) {
    let name = if url.contains("nssdc") {
        "NASA NSSDC"
    } else if url.contains("sats") {
        "JPL satellites"
    } else if url.contains("planets") {
        "JPL planets"
    } else {
        "JPL DE440"
    };
    ui.hyperlink_to(name, url).on_hover_text(url);
}
