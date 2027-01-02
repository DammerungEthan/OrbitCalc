//! Burns one after another, and the transfer assistant.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{
    Burn, BurnAt, OrbitInput, Plan, Solution, Step, circular_start, run, total_delta_v,
    transfer_burns,
};
use orbitcalc::physics::transfers::{bielliptic, hohmann};

use super::widgets::{format_duration, format_number};
use crate::app::OrbitState;
use crate::visualization::draw_plan;

/// A list of burns being edited, with undo and redo.
#[derive(Default)]
pub struct Editor {
    plan: Plan,
    draft: Vec<Burn>,
}

impl Editor {
    pub fn burns(&self) -> &[Burn] {
        &self.draft
    }

    fn replace(&mut self, burns: Vec<Burn>) {
        self.plan.set(burns.clone());
        self.draft = burns;
    }

    /// The rows of burns, and the undo, redo, add and clear buttons.
    pub fn show(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.horizontal(|ui| {
            let undo = egui::Button::new(lang.pick("Undo", "Deshacer"));
            if ui.add_enabled(self.plan.can_undo(), undo).clicked() {
                self.plan.undo();
                self.draft = self.plan.burns().to_vec();
            }
            let redo = egui::Button::new(lang.pick("Redo", "Rehacer"));
            if ui.add_enabled(self.plan.can_redo(), redo).clicked() {
                self.plan.redo();
                self.draft = self.plan.burns().to_vec();
            }
            if ui.button(lang.pick("Clear", "Vaciar")).clicked() {
                self.replace(Vec::new());
            }
        });
        let mut removed = None;
        for (index, burn) in self.draft.iter_mut().enumerate() {
            ui.separator();
            ui.horizontal(|ui| {
                ui.strong(format!("{} {}", lang.pick("Burn", "Maniobra"), index + 1));
                ui.weak(format!("Δv = {} m/s", format_number(burn.delta_v())));
                if ui.small_button(lang.pick("Remove", "Quitar")).clicked() {
                    removed = Some(index);
                }
            });
            ui.horizontal(|ui| {
                ui.label(lang.pick("At", "En"));
                point_selector(ui, lang, index, &mut burn.at);
            });
            for (name, value) in [
                (lang.pick("Along motion", "A favor"), &mut burn.prograde),
                (lang.pick("Normal", "Normal"), &mut burn.normal),
                (lang.pick("Radial", "Radial"), &mut burn.radial),
            ] {
                ui.horizontal(|ui| {
                    super::widgets::column(ui, 110.0, name.into());
                    ui.add(
                        egui::DragValue::new(value)
                            .speed(1.0)
                            .max_decimals(3)
                            .update_while_editing(false)
                            .suffix(" m/s"),
                    );
                });
            }
        }
        if let Some(index) = removed {
            self.draft.remove(index);
        }
        ui.separator();
        if ui
            .button(lang.pick("Add burn", "Añadir maniobra"))
            .clicked()
        {
            self.draft.push(Burn::along(BurnAt::Now, 0.0));
        }
        // One undo step for a whole drag of a value.
        if !ui.input(|i| i.pointer.any_down()) {
            self.plan.set(self.draft.clone());
        }
    }
}

fn point_selector(ui: &mut egui::Ui, lang: Lang, index: usize, at: &mut BurnAt) {
    let name = |at: BurnAt| match at {
        BurnAt::Now => lang.pick("this point", "este punto"),
        BurnAt::Periapsis => "periapsis",
        BurnAt::Apoapsis => "apoapsis",
        BurnAt::TrueAnomaly(_) => lang.pick("true anomaly", "anomalía verdadera"),
    };
    egui::ComboBox::from_id_salt(("burn_at", index))
        .selected_text(name(*at))
        .show_ui(ui, |ui| {
            let typed = match *at {
                BurnAt::TrueAnomaly(degrees) => degrees,
                _ => 90.0,
            };
            for choice in [
                BurnAt::Now,
                BurnAt::Periapsis,
                BurnAt::Apoapsis,
                BurnAt::TrueAnomaly(typed),
            ] {
                ui.selectable_value(at, choice, name(choice));
            }
        });
    if let BurnAt::TrueAnomaly(degrees) = at {
        ui.add(egui::DragValue::new(degrees).speed(0.5).suffix("°"));
    }
}

/// The orbits along the plan, as far as it can be flown.
fn orbits(start: &OrbitInput, steps: &[Step]) -> Vec<Solution> {
    let first = steps.first().map_or(*start, |step| step.before);
    std::iter::once(first)
        .chain(steps.iter().map(|step| step.after))
        .filter_map(|input| input.solve().ok())
        .collect()
}

/// The table of resulting orbits and their drawing.
pub fn show_results(
    ui: &mut egui::Ui,
    lang: Lang,
    start: &OrbitInput,
    burns: &[Burn],
    target: Option<[f64; 3]>,
) {
    // Fly the longest part that works, and say what stops the rest.
    let (steps, problem) = match run(start, burns) {
        Ok(steps) => (steps, None),
        Err((index, error)) => (
            run(start, &burns[..index]).unwrap_or_default(),
            Some(format!(
                "{} {}: {}",
                lang.pick("Burn", "Maniobra"),
                index + 1,
                error.message(lang)
            )),
        ),
    };
    if let Some(problem) = problem {
        ui.colored_label(ui.visuals().error_fg_color, problem);
    }
    let orbits = orbits(start, &steps);
    egui::Grid::new("plan_orbits").striped(true).show(ui, |ui| {
        for title in [
            lang.pick("Orbit", "Órbita"),
            lang.pick("Coast before", "Espera previa"),
            "a (km)",
            "e",
            "i (°)",
            "periapsis (km)",
            "apoapsis (km)",
        ] {
            ui.strong(title);
        }
        ui.end_row();
        for (index, orbit) in orbits.iter().enumerate() {
            let shape = orbit.shape();
            let km = |m: Option<f64>| m.map_or("—".into(), |m| format_number(m / 1e3));
            ui.label(if index == 0 {
                lang.pick("start", "inicio").to_owned()
            } else {
                index.to_string()
            });
            ui.label(match index.checked_sub(1) {
                Some(step) => format_duration(steps[step].coast),
                None => "—".into(),
            });
            ui.monospace(km(shape.semi_major_axis()));
            ui.monospace(format_number(shape.eccentricity()));
            ui.monospace(format_number(orbit.elements.inclination().to_degrees()));
            ui.monospace(km(Some(shape.periapsis())));
            ui.monospace(km(shape.apoapsis()));
            ui.end_row();
        }
    });
    if orbits.iter().any(Solution::hits_surface) {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            lang.pick(
                "One of these orbits goes below the surface.",
                "Alguna de estas órbitas baja de la superficie.",
            ),
        );
    }
    let size = egui::Vec2::new(ui.available_width(), ui.available_height().max(280.0));
    let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
    draw_plan(
        &painter.with_clip_rect(response.rect),
        lang,
        &orbits,
        target,
    );
}

pub struct Maneuvers {
    editor: Editor,
    /// A starting orbit of its own; `None` follows the simulator.
    start: Option<OrbitInput>,
    /// m/s.
    budget: f64,
    from_km: f64,
    to_km: f64,
    far_km: f64,
    three_burns: bool,
    /// Unfold the assistant the next time the page is drawn.
    show_assistant: bool,
}

impl Default for Maneuvers {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            start: None,
            budget: 5000.0,
            from_km: 6678.0,
            to_km: 42_164.17,
            far_km: 100_000.0,
            three_burns: false,
            show_assistant: false,
        }
    }
}

impl Maneuvers {
    /// Opens the assistant on a two-burn transfer, for a lesson's exercise.
    pub fn open_assistant(&mut self) {
        self.three_burns = false;
        self.show_assistant = true;
    }

    fn assistant(&mut self, ui: &mut egui::Ui, lang: Lang, state: &OrbitState) {
        ui.label(lang.pick(
            "Between circular orbits in the same plane.",
            "Entre órbitas circulares del mismo plano.",
        ));
        ui.checkbox(
            &mut self.three_burns,
            lang.pick("Bi-elliptic (three burns)", "Bielíptica (tres maniobras)"),
        );
        let radius = |ui: &mut egui::Ui, name: &str, value: &mut f64| {
            ui.horizontal(|ui| {
                super::widgets::column(ui, 110.0, name.into());
                ui.add(
                    egui::DragValue::new(value)
                        .speed(50.0)
                        .range(1.0..=1e12)
                        .suffix(" km"),
                );
            });
        };
        radius(
            ui,
            lang.pick("From radius", "Desde radio"),
            &mut self.from_km,
        );
        radius(ui, lang.pick("To radius", "Hasta radio"), &mut self.to_km);
        if self.three_burns {
            radius(ui, lang.pick("Far point", "Punto lejano"), &mut self.far_km);
        }
        let Ok(mu) = state.input.central.mu() else {
            return;
        };
        let (r1, r2) = (self.from_km * 1e3, self.to_km * 1e3);
        let transfer = if self.three_burns {
            bielliptic(mu, r1, r2, self.far_km * 1e3)
        } else {
            hohmann(mu, r1, r2)
        };
        match transfer {
            Ok(transfer) => {
                ui.monospace(format!("Δv = {} m/s", format_number(transfer.total())));
                ui.monospace(format!(
                    "{}: {}",
                    lang.pick("Time", "Tiempo"),
                    format_duration(transfer.time)
                ));
                let load = lang.pick("Load these burns", "Cargar estas maniobras");
                if ui.button(load).clicked() {
                    self.start = Some(circular_start(&state.input, self.from_km));
                    self.editor.replace(transfer_burns(&transfer));
                }
            }
            Err(_) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    lang.pick(
                        "The far point must be outside both circles.",
                        "El punto lejano debe quedar fuera de los dos círculos.",
                    ),
                );
            }
        }
    }
}

/// Returns an orbit to open in the simulator, with the one to pin beside it.
pub fn show(
    ui: &mut egui::Ui,
    state: &OrbitState,
    page: &mut Maneuvers,
) -> Option<(OrbitInput, OrbitInput)> {
    let lang = state.lang;
    let mut open = None;
    egui::Panel::left("burns")
        .default_size(340.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                ui.strong(lang.pick("Starting orbit", "Órbita de partida"));
                match page.start {
                    None => {
                        ui.weak(
                            lang.pick("The one in the simulator.", "La que está en el simulador."),
                        );
                    }
                    Some(start) => {
                        ui.weak(format!(
                            "{} {} km",
                            lang.pick("A circle of radius", "Un círculo de radio"),
                            format_number(start.size_km)
                        ));
                        let back = lang.pick("Use the simulator's", "Usar la del simulador");
                        if ui.button(back).clicked() {
                            page.start = None;
                        }
                    }
                }
                ui.add_space(6.0);
                let unfold = std::mem::take(&mut page.show_assistant).then_some(true);
                egui::CollapsingHeader::new(
                    lang.pick("Transfer assistant", "Asistente de transferencia"),
                )
                .open(unfold)
                .show(ui, |ui| page.assistant(ui, lang, state));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(lang.pick("Δv budget", "Presupuesto de Δv"));
                    ui.add(
                        egui::DragValue::new(&mut page.budget)
                            .speed(10.0)
                            .range(0.0..=1e9)
                            .suffix(" m/s"),
                    );
                });
                let used = total_delta_v(page.editor.burns());
                let left = page.budget - used;
                ui.monospace(format!("Δv total = {} m/s", format_number(used)));
                let text = format!(
                    "{} = {} m/s",
                    lang.pick("Remaining", "Queda"),
                    format_number(left)
                );
                if left < 0.0 {
                    ui.colored_label(ui.visuals().error_fg_color, text);
                } else {
                    ui.monospace(text);
                }
                ui.add_space(6.0);
                page.editor.show(ui, lang);
            });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        let start = page.start.unwrap_or(state.input);
        if let Err(error) = start.solve() {
            ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
            return;
        }
        let button = lang.pick(
            "Open the final orbit in the simulator",
            "Abrir la órbita final en el simulador",
        );
        if ui.button(button).clicked()
            && let Ok(steps) = run(&start, page.editor.burns())
            && let Some(last) = steps.last()
        {
            open = Some((start, last.after));
        }
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                show_results(ui, lang, &start, page.editor.burns(), None);
            });
    });
    open
}
