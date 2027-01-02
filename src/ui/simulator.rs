//! Main workspace: controls, orbit view and current results.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Example, Nudge, nudge};

use super::comparison;
use super::files::Files;
use super::predictions::Forecast;
use super::widgets;
use crate::app::OrbitState;
use crate::visualization::View;

pub fn show(
    ui: &mut egui::Ui,
    state: &mut OrbitState,
    view: &mut View,
    files: &mut Files,
    forecast: &Forecast,
) {
    egui::Panel::left("controls")
        .default_size(340.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                orbit_sources(ui, state, view, files);
                widgets::body_selector(ui, state);
                ui.separator();
                ui.strong(state.lang.pick("Orbital elements", "Elementos orbitales"));
                widgets::element_fields(ui, state, false);
                ui.add_space(6.0);
                ui.label(
                    state
                        .lang
                        .pick("Move the spacecraft (ν)", "Mover la nave (ν)"),
                );
                widgets::true_anomaly_slider(ui, state);
                widgets::playback_controls(ui, state);
                ui.add_space(6.0);
                let reset = state
                    .lang
                    .pick("Reset parameters", "Restablecer parámetros");
                if ui.button(reset).clicked() {
                    state.input = Default::default();
                    state.playback = None;
                }
                keyboard_help(ui, state.lang);
                if let Some(before) = state.before_gesture() {
                    let undo = state.lang.pick("Undo drag", "Deshacer arrastre");
                    if ui.button(undo).clicked() {
                        state.input = before;
                        state.gesture = None;
                        state.playback = None;
                        view.fit();
                    }
                }
            });
        });
    keyboard(ui, state);
    // The spacecraft must hold still while the drawing is being dragged.
    if view.is_dragging() {
        state.playback = None;
    }
    state.refresh();
    // After the controls, so that an edit made this frame is picked up.
    let frame_seconds = ui.input(|i| i.stable_dt);
    state.animate(frame_seconds);
    egui::Panel::right("results")
        .default_size(290.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.strong(state.lang.pick("Results", "Resultados"));
                    widgets::summary(ui, state);
                    ui.add_space(6.0);
                    widgets::warnings(ui, state);
                    ui.separator();
                    comparison::show(ui, state);
                });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        let ghost = state.pinned.as_ref();
        let future = state
            .solved
            .as_ref()
            .ok()
            .and_then(|solution| forecast.mark(state.lang, solution));
        let edit = view.show(
            ui,
            state.lang,
            &state.input,
            &state.solved,
            ghost,
            future.as_ref(),
        );
        if let Some(edit) = edit {
            state.input = edit.new;
            state.playback = None;
            if edit.finished {
                state.gesture = Some((edit.before, edit.new));
            }
        }
    });
}

/// `P` plays or pauses; `,` and `.` move the spacecraft a degree; other letters
/// move what can be dragged on the drawing. Only while no control has the
/// keyboard.
fn keyboard(ui: &egui::Ui, state: &mut OrbitState) {
    if ui.memory(|m| m.focused()).is_some() {
        return;
    }
    reshape(ui, state);
    let pressed = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
    if pressed(egui::Key::P) {
        state.toggle_playback();
    }
    let step =
        f64::from(i8::from(pressed(egui::Key::Period)) - i8::from(pressed(egui::Key::Comma)));
    if step != 0.0 {
        let mut input = state.input;
        input.true_anomaly_deg += step;
        // Open orbits stop before their asymptotes.
        if input.solve().is_ok() {
            state.input = input;
        }
    }
}

/// The keyboard's way of dragging the apsides and the velocity arrow. With
/// Shift the step is ten times larger.
fn reshape(ui: &egui::Ui, state: &mut OrbitState) {
    use egui::Key;
    let (shift, other) = ui.input(|i| (i.modifiers.shift, i.modifiers.command || i.modifiers.alt));
    if other {
        return;
    }
    let size = if shift { 10.0 } else { 1.0 };
    let part = 0.01 * size;
    let turn = size * 1_f64.to_radians();
    for (key, step) in [
        (Key::Z, Nudge::Periapsis(-part)),
        (Key::X, Nudge::Periapsis(part)),
        (Key::C, Nudge::Apoapsis(-part)),
        (Key::V, Nudge::Apoapsis(part)),
        (Key::K, Nudge::Speed(-part)),
        (Key::I, Nudge::Speed(part)),
        (Key::J, Nudge::Turn(turn)),
        (Key::L, Nudge::Turn(-turn)),
    ] {
        if !ui.input(|i| i.key_pressed(key)) {
            continue;
        }
        // A step that would give no valid orbit does nothing.
        let Ok(new) = nudge(&state.input, step) else {
            continue;
        };
        if new != state.input {
            // A run of steps is undone as one.
            let before = state.before_gesture().unwrap_or(state.input);
            state.input = new;
            state.playback = None;
            state.gesture = Some((before, new));
        }
    }
}

fn keyboard_help(ui: &mut egui::Ui, lang: Lang) {
    ui.collapsing(lang.pick("Keyboard", "Teclado"), |ui| {
        ui.label(lang.pick(
            "After clicking an empty part of the window:",
            "Después de hacer clic en una zona vacía de la ventana:",
        ));
        egui::Grid::new("keys").num_columns(2).show(ui, |ui| {
            for (keys, (en, es)) in [
                ("P", ("Play or pause", "Reproducir o pausar")),
                (", .", ("Move the spacecraft", "Mover la nave")),
                (
                    "Z X",
                    ("Lower or raise the periapsis", "Bajar o subir el periapsis"),
                ),
                (
                    "C V",
                    ("Lower or raise the apoapsis", "Bajar o subir el apoapsis"),
                ),
                (
                    "K I",
                    (
                        "Launch slower or faster",
                        "Lanzar más despacio o más rápido",
                    ),
                ),
                ("J L", ("Turn the velocity", "Girar la velocidad")),
                (
                    "W A S D",
                    ("Move or turn the view", "Mover o girar la vista"),
                ),
                ("+ − 0", ("Zoom and fit", "Zoom y encuadre")),
            ] {
                ui.monospace(keys);
                ui.label(lang.pick(en, es));
                ui.end_row();
            }
        });
        ui.weak(lang.pick(
            "With Shift, Z to L take steps ten times larger.",
            "Con Mayús, de Z a L los pasos son diez veces mayores.",
        ));
    });
}

/// Example orbits and orbit files.
fn orbit_sources(ui: &mut egui::Ui, state: &mut OrbitState, view: &mut View, files: &mut Files) {
    let lang = state.lang;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("examples")
            .selected_text(lang.pick("Examples", "Ejemplos"))
            .show_ui(ui, |ui| {
                for example in Example::ALL {
                    if ui
                        .selectable_label(false, lang.term(example.name()))
                        .clicked()
                    {
                        state.input = example.input();
                        state.playback = None;
                        view.fit();
                    }
                }
            });
        if ui.button(lang.pick("Share…", "Compartir…")).clicked() {
            files.open = true;
        }
    });
    ui.separator();
}
