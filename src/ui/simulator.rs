//! Main workspace: controls, orbit view and current results.

use eframe::egui;
use orbitcalc::models::Example;

use super::comparison;
use super::files::Files;
use super::widgets;
use crate::app::OrbitState;
use crate::visualization::View;

pub fn show(ui: &mut egui::Ui, state: &mut OrbitState, view: &mut View, files: &mut Files) {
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
        if let Some(edit) = view.show(ui, state.lang, &state.input, &state.solved, ghost) {
            state.input = edit.new;
            state.playback = None;
            if edit.finished {
                state.gesture = Some((edit.before, edit.new));
            }
        }
    });
}

/// `P` plays or pauses; `,` and `.` move the spacecraft a degree. Only while
/// no control has the keyboard.
fn keyboard(ui: &egui::Ui, state: &mut OrbitState) {
    if ui.memory(|m| m.focused()).is_some() {
        return;
    }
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
