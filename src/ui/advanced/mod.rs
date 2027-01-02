//! Models beyond two bodies. Each is separate, says what it leaves out, and
//! changes nothing elsewhere.

mod drag;
mod flattening;
mod planets;
mod three_body;

use eframe::egui;
use orbitcalc::i18n::Lang;

use crate::app::OrbitState;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Flattening,
    Drag,
    ThreeBody,
    Planets,
}

#[derive(Default)]
pub struct Advanced {
    tab: Tab,
    flattening: flattening::Page,
    drag: drag::Page,
    three_body: three_body::Page,
    planets: planets::Page,
}

/// What a model assumes, set apart from the results.
fn limits(ui: &mut egui::Ui, text: &str) {
    ui.colored_label(ui.visuals().warn_fg_color, text);
    ui.add_space(6.0);
}

pub fn show(ui: &mut egui::Ui, state: &OrbitState, page: &mut Advanced) {
    let lang: Lang = state.lang;
    egui::CentralPanel::default().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (tab, name) in [
                (
                    Tab::Flattening,
                    lang.pick("Flattening (J2)", "Achatamiento (J2)"),
                ),
                (
                    Tab::Drag,
                    lang.pick("Atmospheric drag", "Rozamiento atmosférico"),
                ),
                (Tab::ThreeBody, lang.pick("Three bodies", "Tres cuerpos")),
                (Tab::Planets, lang.pick("Between planets", "Entre planetas")),
            ] {
                ui.selectable_value(&mut page.tab, tab, name);
            }
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| match page.tab {
                Tab::Flattening => flattening::show(ui, state, &mut page.flattening),
                Tab::Drag => drag::show(ui, state, &mut page.drag),
                Tab::ThreeBody => three_body::show(ui, lang, &mut page.three_body),
                Tab::Planets => planets::show(ui, lang, &mut page.planets),
            });
    });
}
