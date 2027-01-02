//! Top navigation bar.

use eframe::egui;
use orbitcalc::i18n::Lang;

use super::Page;

pub fn show(ui: &mut egui::Ui, lang: Lang, page: &mut Page, settings_open: &mut bool) {
    egui::Panel::top("navigation").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.heading("OrbitCalc");
            ui.separator();
            for (target, en, es) in [
                (Page::Simulator, "Orbit Simulator", "Simulador"),
                (
                    Page::Parameters,
                    "Orbital Parameters",
                    "Parámetros orbitales",
                ),
                (Page::Calculations, "Calculations", "Cálculos"),
                (Page::Predictions, "Predictions", "Predicciones"),
                (Page::Maneuvers, "Maneuvers", "Maniobras"),
                (Page::Challenges, "Challenges", "Retos"),
                (Page::Exercises, "Exercises", "Ejercicios"),
                (Page::ReferenceData, "Reference Data", "Datos de referencia"),
            ] {
                ui.selectable_value(page, target, lang.pick(en, es));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = lang.pick("Settings", "Configuración");
                if ui.button(label).clicked() {
                    *settings_open = true;
                }
            });
        });
        ui.add_space(2.0);
    });
}
