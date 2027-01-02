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
            for target in Page::ALL {
                ui.selectable_value(page, target, target.name(lang));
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
