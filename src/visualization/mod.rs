//! Interactive 2D and 3D views of the orbit.

mod annotations;
mod camera;
mod camera3d;
mod curve;
mod launch;
mod orbit_renderer;
mod renderer3d;
mod spaces;

use eframe::egui::{self, Color32, FontId, Sense, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{InputError, OrbitInput, Solution};
use serde::{Deserialize, Serialize};

use camera::Camera;
use camera3d::{Camera3, Preset};
use launch::Launcher;
use orbit_renderer::{Aim, Layers, Others};

/// Zoom factor of the toolbar buttons.
const ZOOM_STEP: f64 = 1.3;

/// Camera and layer choices, kept while the user changes pages.
#[derive(Default)]
pub struct View {
    three_d: bool,
    camera3: Camera3,
    camera: Camera,
    layers: Layers,
    spaces: Spaces,
    launcher: Launcher,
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

    /// Whether the user is aiming a launch.
    pub fn is_launching(&self) -> bool {
        self.launcher.holds_pointer()
    }

    /// Draws the view. Returns the orbit the user launched, on the frame the
    /// arrow is released.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        lang: Lang,
        input: &OrbitInput,
        solved: &Result<Solution, InputError>,
        ghost: Option<&Solution>,
    ) -> Option<OrbitInput> {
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
        painter.rect_filled(canvas, 4.0, Color32::from_rgb(12, 14, 20));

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
                self.launcher = Launcher::Idle;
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

        let mut launched = None;
        if self.three_d {
            self.launcher = Launcher::Idle;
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
                self.layers,
            );
        } else {
            self.camera
                .frame(orbit_renderer::bounds(solution, ghost), canvas);
            // Only a visible arrow can be grabbed.
            let shot = if self.layers.velocity {
                self.launcher
                    .update(ui, &response, self.camera, lang, input, solution)
            } else {
                self.launcher = Launcher::Idle;
                None
            };
            if !self.launcher.holds_pointer() && shot.is_none() {
                self.camera.pan(response.drag_delta());
            }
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
                    aim: shot.as_ref().filter(|shot| !shot.released).map(|shot| Aim {
                        arrow: shot.arrow,
                        text: shot.text.clone(),
                        result: shot.outcome.as_ref().map(|(_, result)| result),
                    }),
                },
                self.layers,
            );
            if let Some(shot) = shot.filter(|shot| shot.released)
                && let Some((new, _)) = shot.outcome
            {
                // The new orbit is drawn turned to its own periapsis: fit it.
                self.camera.auto_fit = true;
                launched = Some(new);
                ui.ctx().request_repaint();
            }
        }
        if below > 0.0 {
            show_spaces(ui, lang, solution, self.spaces, below);
        }
        launched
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
            painter.rect_filled(response.rect, 4.0, Color32::from_rgb(12, 14, 20));
            draw(&painter, lang, solution);
        }
    });
}
