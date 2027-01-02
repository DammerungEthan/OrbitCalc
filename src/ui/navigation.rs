//! Top navigation bar.

use eframe::egui;
use orbitcalc::i18n::Lang;

use super::{Page, feedback};

/// Room the two buttons on the right need in their longest language, points.
const BUTTONS_WIDTH: f32 = 290.0;

pub fn show(ui: &mut egui::Ui, lang: Lang, page: &mut Page, settings_open: &mut bool) {
    egui::Panel::top("navigation").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.heading("OrbitCalc");
            ui.separator();
            for target in Page::ALL {
                ui.selectable_value(page, target, target.name(lang));
            }
            let label = lang.pick("Settings", "Configuración");
            let mut settings = |ui: &mut egui::Ui| {
                if ui.button(label).clicked() {
                    *settings_open = true;
                }
                ui.menu_button(lang.pick("Send feedback", "Enviar mejoras"), |ui| {
                    feedback::links(ui, lang);
                });
            };
            // On the right when it fits; else it wraps with the rest.
            if ui.available_size_before_wrap().x > BUTTONS_WIDTH {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), settings);
            } else {
                settings(ui);
            }
        });
        ui.add_space(2.0);
    });
}
