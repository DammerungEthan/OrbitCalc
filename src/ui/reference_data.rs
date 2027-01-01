//! Table of the predefined bodies and their sources.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::physics::celestial_bodies::BODIES;
use orbitcalc::physics::constants::{GRAVITATIONAL_CONSTANT, SECONDS_PER_DAY};

use super::widgets::format_number;

pub fn show(ui: &mut egui::Ui, lang: Lang) {
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            ui.heading(lang.pick("Reference data", "Datos de referencia"));
            ui.label(lang.pick(
                "μ is for each body alone, without its moons. Negative rotation periods are \
                 retrograde. Retrieved 2027-01-01.",
                "μ es la de cada cuerpo solo, sin sus lunas. Un periodo de rotación negativo es \
                 retrógrado. Consultado el 2027-01-01.",
            ));
            ui.add_space(8.0);
            egui::Grid::new("bodies")
                .num_columns(7)
                .striped(true)
                .spacing([20.0, 8.0])
                .show(ui, |ui| {
                    for (en, es) in [
                        ("Body", "Cuerpo"),
                        ("μ (km³/s²)", "μ (km³/s²)"),
                        ("Radius (km)", "Radio (km)"),
                        ("Mass (kg) = μ/G", "Masa (kg) = μ/G"),
                        ("Rotation (d)", "Rotación (d)"),
                        ("Source of μ", "Fuente de μ"),
                        ("Source of radius, rotation", "Fuente de radio y rotación"),
                    ] {
                        ui.strong(lang.pick(en, es));
                    }
                    ui.end_row();
                    for body in &BODIES {
                        ui.label(lang.term(body.name));
                        // Full precision, as published.
                        ui.monospace(format!("{}", body.mu / 1e9));
                        ui.monospace(format!("{}", body.radius / 1e3));
                        ui.monospace(format!("{:.5e}", body.mass()));
                        ui.monospace(format_number(body.rotation_period / SECONDS_PER_DAY));
                        source_link(ui, lang, body.mu_source);
                        source_link(ui, lang, body.physical_source);
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.label(format!(
                "G = {GRAVITATIONAL_CONSTANT:e} m³/(kg·s²) (CODATA 2018). {}",
                lang.pick(
                    "The Sun's radius is the volumetric mean; its rotation period is the one at \
                     16° latitude.",
                    "El radio del Sol es el medio volumétrico; su periodo de rotación es el de \
                     16° de latitud.",
                )
            ));
        });
    });
}

fn source_link(ui: &mut egui::Ui, lang: Lang, url: &str) {
    let name = if url.contains("nssdc") {
        "NASA NSSDC"
    } else if url.contains("sats") {
        lang.pick("JPL satellites", "JPL satélites")
    } else if url.contains("planets") {
        lang.pick("JPL planets", "JPL planetas")
    } else {
        "JPL DE440"
    };
    ui.hyperlink_to(name, url).on_hover_text(url);
}
