//! Goals to reach with burns, checked as you go.

use eframe::egui;

use crate::visualization::palette::colors;
use orbitcalc::i18n::Lang;
use orbitcalc::models::Challenge;

use super::maneuvers::{Editor, show_results};
use super::widgets::format_number;

/// One list of burns per challenge, kept while switching between them.
pub struct Challenges {
    chosen: Challenge,
    editors: [Editor; Challenge::ALL.len()],
}

impl Default for Challenges {
    fn default() -> Self {
        Self {
            chosen: Challenge::Geostationary,
            editors: Default::default(),
        }
    }
}

pub fn show(ui: &mut egui::Ui, lang: Lang, page: &mut Challenges) {
    let chosen = &mut page.chosen;
    let index = Challenge::ALL
        .iter()
        .position(|c| c == chosen)
        .unwrap_or_default();
    egui::Panel::left("challenge_burns")
        .default_size(340.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                for challenge in Challenge::ALL {
                    ui.selectable_value(chosen, challenge, challenge.title(lang));
                }
                ui.separator();
                page.editors[index].show(ui, lang);
            });
        });
    let challenge = *chosen;
    let index = Challenge::ALL
        .iter()
        .position(|c| *c == challenge)
        .unwrap_or_default();
    let burns = page.editors[index].burns();
    egui::CentralPanel::default().show(ui, |ui| {
        ui.heading(challenge.title(lang));
        ui.label(challenge.description(lang));
        ui.add_space(4.0);
        if let Ok(verdict) = challenge.check(burns) {
            let mark = |ok: bool| {
                if ok {
                    lang.pick("yes", "sí")
                } else {
                    lang.pick("no", "no")
                }
            };
            ui.label(format!(
                "{}: {}   Δv = {} / {} m/s",
                lang.pick("Goal reached", "Objetivo cumplido"),
                mark(verdict.goal_met),
                format_number(verdict.delta_v),
                format_number(challenge.budget()),
            ));
            if verdict.solved() {
                ui.colored_label(
                    colors().success,
                    lang.pick("Challenge solved!", "¡Reto superado!"),
                );
            } else if verdict.goal_met {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    lang.pick(
                        "You get there, but over budget.",
                        "Llegas, pero te pasas del presupuesto.",
                    ),
                );
            }
        }
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                show_results(ui, lang, &challenge.start(), burns, challenge.target());
            });
    });
}
