//! Formulas, inputs and results, grouped.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Calculation, calculations};

use super::widgets::{column, format_duration, format_number};
use crate::app::OrbitState;

pub fn show(ui: &mut egui::Ui, state: &OrbitState) {
    egui::CentralPanel::default().show(ui, |ui| {
        let lang = state.lang;
        let solution = match &state.solved {
            Ok(solution) => solution,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
                return;
            }
        };
        // Remembered while the application runs.
        let id = egui::Id::unique("step_by_step");
        let mut steps = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        ui.checkbox(&mut steps, lang.pick("Step by step", "Paso a paso"));
        ui.data_mut(|d| d.insert_temp(id, steps));
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for group in calculations(solution) {
                    ui.heading(lang.term(group.title));
                    for entry in &group.entries {
                        calculation(ui, lang, entry, steps);
                    }
                    ui.add_space(12.0);
                }
            });
    });
}

fn calculation(ui: &mut egui::Ui, lang: Lang, c: &Calculation, steps: bool) {
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        column(ui, 220.0, egui::RichText::new(lang.term(c.name)).strong());
        column(
            ui,
            280.0,
            egui::RichText::new(lang.term(c.formula)).monospace(),
        );
        match c.result {
            Some(value) => {
                ui.monospace(format!("{} {}", format_number(value), c.unit));
                if c.unit == "s" {
                    ui.weak(format!("({})", format_duration(value)));
                }
            }
            None => {
                ui.weak(lang.pick("not defined for this orbit", "no definido en esta órbita"));
            }
        }
    });
    if steps {
        if let Some(line) = c.substituted(format_number)
            && let Some(result) = c.result
        {
            ui.monospace(format!("    = {line}"));
            let end = format!("    = {} {}", format_number(result), c.unit);
            ui.monospace(end.trim_end());
        }
        return;
    }
    if !c.inputs.is_empty() {
        egui::CollapsingHeader::new(lang.pick("Values used", "Valores usados"))
            .id_salt(c.name)
            .show(ui, |ui| {
                for q in &c.inputs {
                    let value = format_number(q.value);
                    ui.monospace(format!("{} = {value} {}", q.symbol, q.unit));
                }
            });
    }
}
