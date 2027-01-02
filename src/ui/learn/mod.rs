//! The lessons: the list of modules, the reader and its questions.

mod figures;

use std::collections::{BTreeMap, BTreeSet};

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, FontId};
use orbitcalc::i18n::Lang;
use orbitcalc::models::formula;
use orbitcalc::models::lesson::{
    Block, Entry, LESSONS, Lesson, Question, QuestionKind, example_values, fill, numbers,
};

use super::widgets::format_number;
use crate::visualization::math;
use crate::visualization::palette::colors;

const TEXT_SIZE: f32 = 14.0;
/// Widest comfortable line, points.
const WIDTH: f32 = 680.0;

/// What is typed or picked in a question, until the program closes.
#[derive(Default)]
struct Attempt {
    picked: Option<usize>,
    answer: String,
    seed: u64,
}

#[derive(Default)]
pub struct Learn {
    /// Index in `LESSONS` of the one being read.
    open: usize,
    attempts: BTreeMap<String, Attempt>,
    figures: figures::Figures,
    /// A page the reader asked to go to.
    open_tool: Option<Tool>,
    /// Questions answered right, as `lesson:number`. Remembered.
    pub solved: BTreeSet<String>,
}

impl Learn {
    pub fn new(solved: BTreeSet<String>) -> Self {
        Self {
            solved,
            ..Default::default()
        }
    }
}

/// A page of the program that a lesson sends the reader to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Maneuvers,
}

fn module_name(lang: Lang, module: usize) -> &'static str {
    let (en, es) = match module {
        0 => ("Tools", "Herramientas"),
        1 => ("Change and accumulation", "Cambio y acumulación"),
        2 => ("Mechanics", "Mecánica"),
        3 => ("Gravitation", "Gravitación"),
        4 => ("Orbits", "Órbitas"),
        5 => ("Manoeuvres", "Maniobras"),
        6 => ("Propulsion", "Propulsión"),
        7 => ("Atmosphere", "Atmósfera"),
        8 => ("Ascent", "Ascenso"),
        _ => ("The real world", "El mundo real"),
    };
    lang.pick(en, es)
}

const MODULES: usize = 10;

/// Values of `@{name}` written for reading: whole numbers without decimals.
fn shown(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e6 {
        format!("{value:.0}")
    } else {
        let text = format_number(value);
        if text.contains('.') && !text.contains('e') {
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            text
        }
    }
}

/// A paragraph with its `$formulas$`, wrapped to the width.
fn rich(ui: &mut egui::Ui, text: &str, values: &[(&str, f64)]) {
    let color = ui.visuals().text_color();
    let mut job = LayoutJob::default();
    let mut marks = Vec::new();
    job.wrap.max_width = ui.available_width();
    for (k, part) in fill(text, values, shown).split('$').enumerate() {
        match formula::parse(part) {
            Ok(parsed) if k % 2 == 1 => {
                math::inline(&mut job, &parsed, TEXT_SIZE, color, &mut marks);
            }
            _ => {
                let format = TextFormat::simple(FontId::proportional(TEXT_SIZE), color);
                job.append(part, 0.0, format);
            }
        }
    }
    let (at, galley, _) = egui::Label::new(job).layout_in_ui(ui);
    ui.painter().galley(at, galley.clone(), color);
    math::marks(ui.painter(), at, &galley, &marks, color);
}

fn question(
    ui: &mut egui::Ui,
    lang: Lang,
    key: &str,
    question: &Question,
    values: &[(&str, f64)],
    attempts: &mut BTreeMap<String, Attempt>,
    solved: &mut BTreeSet<String>,
) {
    let attempt = attempts.entry(key.to_owned()).or_default();
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        let right = match &question.kind {
            QuestionKind::Choice { options, right } => {
                rich(ui, &question.prompt, values);
                for (k, option) in options.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.radio(attempt.picked == Some(k), "").clicked() {
                            attempt.picked = Some(k);
                        }
                        rich(ui, option, values);
                    });
                }
                attempt.picked.map(|k| k == *right)
            }
            QuestionKind::Number { generator } => {
                let Some(data) = numbers(generator, attempt.seed) else {
                    return;
                };
                rich(ui, &question.prompt, &data.values);
                let mut right = None;
                ui.horizontal(|ui| {
                    let field =
                        egui::TextEdit::singleline(&mut attempt.answer).desired_width(110.0);
                    ui.add(field);
                    ui.label(data.unit);
                    if ui.button(lang.pick("Other data", "Otros datos")).clicked() {
                        attempt.seed = attempt.seed.wrapping_add(1);
                        attempt.answer.clear();
                    }
                });
                let typed = attempt.answer.trim().replace(',', ".");
                if let Ok(answer) = typed.parse::<f64>() {
                    right = Some(data.accepts(answer));
                }
                right
            }
        };
        match right {
            Some(true) => {
                solved.insert(key.to_owned());
                ui.colored_label(colors().apsis, lang.pick("Correct.", "Correcto."));
                rich(ui, &question.explanation, values);
            }
            Some(false) => {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    lang.pick("Not yet.", "Todavía no."),
                );
            }
            None => {
                if solved.contains(key) {
                    ui.weak(lang.pick("Solved before.", "Ya resuelta."));
                }
            }
        }
    });
}

struct Page<'a> {
    lang: Lang,
    id: &'a str,
    values: Vec<(&'static str, f64)>,
    /// Questions seen so far on the page.
    number: usize,
}

fn blocks(ui: &mut egui::Ui, page: &mut Page<'_>, list: &[Block], learn: &mut Learn) {
    for block in list {
        match block {
            Block::Heading(text) => {
                ui.add_space(12.0);
                ui.heading(text);
            }
            Block::Text(text) => rich(ui, text, &page.values),
            Block::Item(text) => {
                ui.horizontal_top(|ui| {
                    ui.label("  •");
                    rich(ui, text, &page.values);
                });
            }
            Block::Formula(source) => match formula::parse(&fill(source, &page.values, shown)) {
                Ok(parsed) => math::display(ui, &parsed),
                // The tests read every formula; this keeps a bad one visible.
                Err(_) => {
                    ui.monospace(source);
                }
            },
            Block::Derivation {
                title,
                blocks: inner,
            } => {
                egui::CollapsingHeader::new(title)
                    .id_salt((page.id, title))
                    .show(ui, |ui| blocks(ui, page, inner, learn));
            }
            Block::Figure(name) => learn.figures.show(ui, page.lang, name),
            Block::Open(_) => {
                let text = page.lang.pick("Open Maneuvers", "Abrir Maniobras");
                if ui.button(text).clicked() {
                    learn.open_tool = Some(Tool::Maneuvers);
                }
            }
            Block::Question(q) => {
                let key = format!("{}:{}", page.id, page.number);
                page.number += 1;
                question(
                    ui,
                    page.lang,
                    &key,
                    q,
                    &page.values,
                    &mut learn.attempts,
                    &mut learn.solved,
                );
            }
        }
    }
}

/// How many questions of a lesson are solved, and how many it has.
fn progress(id: &str, lesson: &Lesson, solved: &BTreeSet<String>) -> (usize, usize) {
    let total = lesson
        .blocks
        .iter()
        .filter(|b| matches!(b, Block::Question(_)))
        .count();
    let done = (0..total)
        .filter(|k| solved.contains(&format!("{id}:{k}")))
        .count();
    (done, total)
}

fn index(ui: &mut egui::Ui, lang: Lang, learn: &mut Learn) {
    ui.strong(lang.pick("Modules", "Módulos"));
    for module in 0..MODULES {
        ui.add_space(6.0);
        let lessons = LESSONS
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.module == module);
        let name = format!("{module}. {}", module_name(lang, module));
        if lessons.clone().next().is_none() {
            ui.weak(format!("{name} — {}", lang.pick("to come", "por escribir")));
            continue;
        }
        ui.label(name);
        for (k, entry) in lessons {
            let Ok(lesson) = entry.read(lang) else {
                continue;
            };
            let (done, total) = progress(entry.id, &lesson, &learn.solved);
            let text = format!("   {}  ({done}/{total})", lesson.title);
            if ui.selectable_label(learn.open == k, text).clicked() {
                learn.open = k;
            }
        }
    }
}

/// Returns the page to go to, if the reader asked for one.
pub fn show(ui: &mut egui::Ui, lang: Lang, learn: &mut Learn) -> Option<Tool> {
    egui::Panel::left("modules")
        .default_size(300.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    index(ui, lang, learn);
                });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        let Some(entry) = LESSONS.get(learn.open) else {
            return;
        };
        let lesson = match entry.read(lang) {
            Ok(lesson) => lesson,
            Err(error) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("{} {}: {}", entry.id, error.line, error.what),
                );
                return;
            }
        };
        egui::ScrollArea::vertical()
            .id_salt(entry.id)
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_max_width(WIDTH.min(ui.available_width()));
                ui.heading(&lesson.title);
                if !lesson.reviewed {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        lang.pick(
                            "Written with AI and not yet reviewed by a person: check what matters against the reading.",
                            "Redactada con IA y sin revisar por una persona: coteja lo importante con las lecturas.",
                        ),
                    );
                }
                if !Entry::is_written_in(lang) {
                    ui.weak(lang.pick(
                        "This lesson is available in English and Spanish.",
                        "Esta lección está disponible en inglés y español.",
                    ));
                }
                let mut page = Page {
                    lang,
                    id: entry.id,
                    values: example_values(),
                    number: 0,
                };
                blocks(ui, &mut page, &lesson.blocks, learn);
                ui.add_space(12.0);
                crate::ui::feedback::lesson(ui, lang, entry.id);
                ui.add_space(24.0);
            });
    });
    learn.open_tool.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A symbol the font lacks would show as a box.
    #[test]
    fn the_font_has_every_character_of_the_lessons() {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        // What formulas add to what is typed in the lessons.
        let mut all = String::from("αβγΔεθλμνπρστφωΩ∞∂·×≈≤≥±−√∫∑•—\u{2009}");
        for entry in &LESSONS {
            for lang in [Lang::En, Lang::Es] {
                let lesson = entry.read(lang).unwrap();
                all.push_str(&format!("{lesson:?}"));
            }
        }
        let font = FontId::proportional(TEXT_SIZE);
        let missing: BTreeSet<char> = ctx.fonts_mut(|fonts| {
            all.chars()
                .filter(|c| !c.is_control() && !fonts.has_glyph(&font, *c))
                .collect()
        });
        assert!(missing.is_empty(), "no glyph for {missing:?}");
    }
}
