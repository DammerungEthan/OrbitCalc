//! Interactive 2D and 3D views of the orbit.

mod annotations;
mod camera;
mod camera3d;
pub mod chart;
mod curve;
mod gesture;
pub mod math;
mod orbit_renderer;
pub mod palette;
mod plan;
mod renderer3d;
mod spaces;

use eframe::egui::{self, FontId, Sense, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{InputError, OrbitInput, Solution};
use palette::colors;
use serde::{Deserialize, Serialize};

use camera::Camera;
use camera3d::{Camera3, Preset};
pub use gesture::Edit;
use gesture::Gesture;
use orbit_renderer::{Aim, Layers, Others};
pub use plan::draw_plan;

/// A predicted position to mark on the orbit.
pub struct Future {
    /// Radians.
    pub true_anomaly: f64,
    pub label: String,
}

/// Zoom factor of the toolbar buttons.
const ZOOM_STEP: f64 = 1.3;
/// Drag, in points, that one key press stands for.
const KEY_STEP: f32 = 30.0;

/// Camera and layer choices, kept while the user changes pages.
#[derive(Default)]
pub struct View {
    three_d: bool,
    camera3: Camera3,
    camera: Camera,
    layers: Layers,
    spaces: Spaces,
    gesture: Gesture,
    /// Where the orbit was last drawn, to save a picture of it.
    canvas: Option<egui::Rect>,
}

/// The extra representations shown under the orbit; hidden at first.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
struct Spaces {
    velocity: bool,
    energy: bool,
}

/// The choices of a [`View`] that are remembered between sessions.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct ViewSettings {
    three_d: bool,
    /// Viewing direction of the 3D view: azimuth and elevation, radians.
    direction: [f64; 2],
    layers: Layers,
    spaces: Spaces,
}

impl Default for ViewSettings {
    fn default() -> Self {
        View::default().settings()
    }
}

impl View {
    pub fn settings(&self) -> ViewSettings {
        ViewSettings {
            three_d: self.three_d,
            direction: self.camera3.direction(),
            layers: self.layers,
            spaces: self.spaces,
        }
    }

    pub fn apply(&mut self, settings: ViewSettings) {
        self.three_d = settings.three_d;
        self.camera3.set_direction(settings.direction);
        self.layers = settings.layers;
        self.spaces = settings.spaces;
    }

    /// Fits both views to the orbit again, keeping the viewing direction.
    pub fn fit(&mut self) {
        self.camera.auto_fit = true;
        self.camera3.fit();
    }

    /// Whether the user is holding a point of the drawing.
    pub fn is_dragging(&self) -> bool {
        self.gesture.holds_pointer()
    }

    /// The area of the window that holds the orbit, once drawn.
    pub fn canvas(&self) -> Option<egui::Rect> {
        self.canvas
    }

    /// Draws the view. Returns the orbit as changed by hand, if it was.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        lang: Lang,
        input: &OrbitInput,
        solved: &Result<Solution, InputError>,
        ghost: Option<&Solution>,
        future: Option<&Future>,
    ) -> Option<Edit> {
        let mut button_zoom = 1.0;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.three_d, false, "2D")
                .on_hover_text(lang.pick("Orbital plane", "Plano orbital"));
            ui.selectable_value(&mut self.three_d, true, "3D")
                .on_hover_text(lang.pick("Orientation in space", "Orientación en el espacio"));
            ui.separator();
            if ui
                .button(" − ")
                .on_hover_text(lang.pick("Zoom out", "Alejar"))
                .clicked()
            {
                button_zoom = 1.0 / ZOOM_STEP;
            }
            if ui
                .button(" + ")
                .on_hover_text(lang.pick("Zoom in", "Acercar"))
                .clicked()
            {
                button_zoom = ZOOM_STEP;
            }
            if ui
                .button(lang.pick("Reset view", "Reencuadrar"))
                .on_hover_text(lang.pick(
                    "Fit the orbit again (or double-click)",
                    "Ajustar la órbita otra vez (o doble clic)",
                ))
                .clicked()
            {
                self.reset();
            }
            ui.separator();
            let layers = &mut self.layers;
            ui.checkbox(
                &mut layers.reference,
                lang.pick("Reference lines", "Líneas de referencia"),
            );
            ui.checkbox(&mut layers.labels, lang.pick("Labels", "Etiquetas"));
            ui.checkbox(
                &mut layers.radius_vector,
                lang.pick("Radius vector", "Radio vector"),
            );
            ui.checkbox(&mut layers.velocity, lang.pick("Velocity", "Velocidad"));
            if !self.three_d {
                ui.checkbox(&mut layers.areas, lang.pick("Equal areas", "Áreas iguales"));
            } else {
                ui.checkbox(
                    &mut layers.plane,
                    lang.pick("Plane and axes", "Plano y ejes"),
                );
                ui.checkbox(&mut layers.angles, lang.pick("Angles", "Ángulos"));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(lang.pick("Also show", "Ver además"));
            ui.checkbox(
                &mut self.spaces.velocity,
                lang.pick("Hodograph", "Hodógrafo"),
            );
            ui.checkbox(&mut self.spaces.energy, lang.pick("Potential", "Potencial"));
        });
        if self.three_d {
            self.preset_buttons(ui, lang, solved.as_ref().ok());
        }

        let mut size = ui.available_size().max(Vec2::splat(50.0));
        let Spaces { velocity, energy } = self.spaces;
        // Room kept under the orbit for the other representations.
        let below = if (velocity || energy) && solved.is_ok() {
            (size.y * 0.4).clamp(180.0, 320.0)
        } else {
            0.0
        };
        size.y = (size.y - below - ui.spacing().item_spacing.y).max(50.0);
        let (response, painter) = ui.allocate_painter(size, Sense::click_and_drag());
        let canvas = response.rect;
        self.canvas = Some(canvas);
        painter.rect_filled(canvas, 4.0, colors().canvas);

        let solution = match solved {
            Ok(solution) => solution,
            Err(error) => {
                let galley = painter.layout(
                    format!(
                        "{}\n{}",
                        lang.pick("No orbit to draw.", "No hay órbita que dibujar."),
                        error.message(lang)
                    ),
                    FontId::proportional(14.0),
                    ui.visuals().error_fg_color,
                    canvas.width() - 24.0,
                );
                let corner = canvas.center() - galley.size() / 2.0;
                painter.galley(corner, galley, ui.visuals().error_fg_color);
                self.gesture.reset();
                return None;
            }
        };

        // Mouse wheel, or pinch and Ctrl+wheel, over the canvas.
        let wheel = response.hover_pos().map(|pointer| {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
            let factor = f64::from(pinch) * (f64::from(scroll) * 0.005).exp();
            (factor, pointer)
        });
        if response.double_clicked() {
            self.reset();
        }
        // W, A, S, D move or turn the view, + and − zoom, 0 fits, while no
        // control has the keyboard.
        let mut key_drag = Vec2::ZERO;
        if ui.memory(|m| m.focused()).is_none() {
            let pressed = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
            for (key, step) in [
                (egui::Key::A, Vec2::new(KEY_STEP, 0.0)),
                (egui::Key::D, Vec2::new(-KEY_STEP, 0.0)),
                (egui::Key::W, Vec2::new(0.0, KEY_STEP)),
                (egui::Key::S, Vec2::new(0.0, -KEY_STEP)),
            ] {
                if pressed(key) {
                    key_drag += step;
                }
            }
            if pressed(egui::Key::Plus) || pressed(egui::Key::Equals) {
                button_zoom = ZOOM_STEP;
            }
            if pressed(egui::Key::Minus) {
                button_zoom = 1.0 / ZOOM_STEP;
            }
            if pressed(egui::Key::Num0) {
                self.reset();
            }
        }

        let mut edit = None;
        if self.three_d {
            self.gesture.reset();
            self.camera3.frame(
                ghost
                    .map_or(0.0, renderer3d::framing_radius)
                    .max(renderer3d::framing_radius(solution)),
                canvas,
            );
            let moving = ui.input(|i| i.modifiers.shift)
                || response.dragged_by(egui::PointerButton::Secondary)
                || response.dragged_by(egui::PointerButton::Middle);
            if moving {
                self.camera3.pan(response.drag_delta());
            } else {
                self.camera3.rotate(response.drag_delta());
            }
            self.camera3.rotate(key_drag);
            self.camera3.zoom(button_zoom, canvas.center(), canvas);
            if let Some((factor, pointer)) = wheel {
                self.camera3.zoom(factor, pointer, canvas);
            }
            renderer3d::draw(
                &painter,
                canvas,
                self.camera3,
                lang,
                solution,
                ghost,
                future,
                self.layers,
            );
        } else {
            self.camera
                .frame(orbit_renderer::bounds(solution, ghost), canvas);
            let outcome = self.gesture.update(
                ui,
                &response,
                &mut self.camera,
                lang,
                input,
                solution,
                // Only a visible arrow can be grabbed.
                self.layers.velocity,
            );
            if !self.gesture.holds_pointer() && !response.drag_stopped() {
                self.camera.pan(response.drag_delta());
            }
            self.camera.pan(key_drag);
            self.camera.zoom(button_zoom, canvas.center(), canvas);
            if let Some((factor, pointer)) = wheel {
                self.camera.zoom(factor, pointer, canvas);
            }
            orbit_renderer::draw(
                &painter,
                canvas,
                self.camera,
                lang,
                solution,
                &Others {
                    ghost,
                    future,
                    aim: outcome.shot.as_ref().map(|shot| Aim {
                        arrow: shot.arrow,
                        result: shot.result.as_ref(),
                    }),
                    caption: outcome.text.as_deref(),
                },
                self.layers,
            );
            edit = outcome.edit;
            if edit.is_some_and(|edit| edit.finished) {
                ui.ctx().request_repaint();
            }
        }
        if below > 0.0 {
            show_spaces(ui, lang, solution, self.spaces, below);
        }
        edit
    }

    fn reset(&mut self) {
        if self.three_d {
            self.camera3.reset();
        } else {
            self.camera.auto_fit = true;
        }
    }

    /// Buttons for the standard viewing directions of the 3D view.
    fn preset_buttons(&mut self, ui: &mut egui::Ui, lang: Lang, solution: Option<&Solution>) {
        ui.horizontal_wrapped(|ui| {
            ui.label(lang.pick("View", "Vista"));
            for (preset, en, es) in [
                (Preset::Isometric, "Isometric", "Isométrica"),
                (Preset::Top, "Top", "Superior"),
                (Preset::Front, "Front", "Frontal"),
                (Preset::Side, "Side", "Lateral"),
            ] {
                if ui.button(lang.pick(en, es)).clicked() {
                    self.camera3.look(preset);
                }
            }
            let face_on = egui::Button::new(lang.pick("Face-on", "De frente al plano"));
            if ui.add_enabled(solution.is_some(), face_on).clicked()
                && let Some(solution) = solution
            {
                self.camera3
                    .look_from(solution.elements.orientation().normal);
            }
        });
    }
}

/// The chosen representations, side by side.
fn show_spaces(ui: &mut egui::Ui, lang: Lang, solution: &Solution, spaces: Spaces, height: f32) {
    type Draw = fn(&egui::Painter, Lang, &Solution);
    let chosen: Vec<Draw> = [
        (spaces.velocity, spaces::draw_hodograph as Draw),
        (spaces.energy, spaces::draw_potential as Draw),
    ]
    .into_iter()
    .filter_map(|(shown, draw)| shown.then_some(draw))
    .collect();
    let gap = ui.spacing().item_spacing.x;
    let count = chosen.len() as f32;
    let width = (ui.available_width() - gap * (count - 1.0)) / count;
    ui.horizontal(|ui| {
        for draw in chosen {
            let (response, painter) = ui.allocate_painter(Vec2::new(width, height), Sense::hover());
            painter.rect_filled(response.rect, 4.0, colors().canvas);
            draw(&painter, lang, solution);
        }
    });
}
