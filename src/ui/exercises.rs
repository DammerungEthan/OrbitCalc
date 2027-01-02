//! Exercises from a seed, for a class to solve the same ones.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::exercise;

use super::widgets::format_number;

pub struct Exercises {
    seed: u64,
    answer: String,
    show_key: bool,
}

impl Default for Exercises {
    fn default() -> Self {
        Self {
            seed: 1,
            answer: String::new(),
            show_key: false,
        }
    }
}

pub fn show(ui: &mut egui::Ui, lang: Lang, page: &mut Exercises) {
    egui::CentralPanel::default().show(ui, |ui| {
        let before = page.seed;
        ui.horizontal(|ui| {
            ui.label(lang.pick("Exercise number (seed)", "Número de ejercicio (semilla)"));
            ui.add(egui::DragValue::new(&mut page.seed).speed(0.1));
            if ui.button(lang.pick("Next", "Siguiente")).clicked() {
                page.seed = page.seed.wrapping_add(1);
            }
        });
        if page.seed != before {
            page.answer.clear();
            page.show_key = false;
        }
        ui.weak(lang.pick(
            "The same number gives the same exercise on any computer.",
            "El mismo número da el mismo ejercicio en cualquier equipo.",
        ));
        ui.separator();
        let exercise = exercise(page.seed, lang);
        ui.label(&exercise.question);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(lang.pick("Your answer", "Tu respuesta"));
            ui.add(egui::TextEdit::singleline(&mut page.answer).desired_width(140.0));
            ui.label(exercise.unit);
        });
        let typed = page.answer.trim();
        if !typed.is_empty() {
            match typed.parse::<f64>() {
                Ok(value) if exercise.accepts(value) => {
                    ui.colored_label(
                        egui::Color32::from_rgb(120, 220, 160),
                        lang.pick("Correct.", "Correcto."),
                    );
                }
                Ok(_) => {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        lang.pick("Not yet.", "Todavía no."),
                    );
                }
                Err(_) => {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        lang.pick(
                            "Enter a number, using . as the decimal separator.",
                            "Escribe un número, con . como separador decimal.",
                        ),
                    );
                }
            }
        }
        ui.add_space(6.0);
        ui.checkbox(
            &mut page.show_key,
            lang.pick("Show the key", "Ver la clave"),
        );
        if page.show_key {
            for line in &exercise.key {
                ui.monospace(line);
            }
            ui.strong(format!(
                "{} {}",
                format_number(exercise.answer),
                exercise.unit
            ));
        }
    });
}
