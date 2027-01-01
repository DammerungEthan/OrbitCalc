//! Formulas, inputs and results, grouped.

use eframe::egui;
use orbitcalc::models::{Calculation, calculations};

use super::widgets::{column, format_duration, format_number};
use crate::app::OrbitState;

pub fn show(ui: &mut egui::Ui, state: &OrbitState) {
    egui::CentralPanel::default().show(ui, |ui| {
        let solution = match &state.solved {
            Ok(solution) => solution,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, &error.message);
                return;
            }
        };
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for group in calculations(solution) {
                    ui.heading(group.title);
                    for entry in &group.entries {
                        calculation(ui, entry);
                    }
                    ui.add_space(12.0);
                }
            });
    });
}

fn calculation(ui: &mut egui::Ui, c: &Calculation) {
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        column(ui, 220.0, egui::RichText::new(c.name).strong());
        column(ui, 280.0, egui::RichText::new(c.formula).monospace());
        match c.result {
            Some(value) => {
                ui.monospace(format!("{} {}", format_number(value), c.unit));
                if c.unit == "s" {
                    ui.weak(format!("({})", format_duration(value)));
                }
            }
            None => {
                ui.weak("not defined for this orbit");
            }
        }
    });
    if !c.inputs.is_empty() {
        egui::CollapsingHeader::new("Values used")
            .id_salt(c.name)
            .show(ui, |ui| {
                for q in &c.inputs {
                    let value = format_number(q.value);
                    ui.monospace(format!("{} = {value} {}", q.symbol, q.unit));
                }
            });
    }
}
