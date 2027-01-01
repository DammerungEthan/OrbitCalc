//! Interactive 2D and 3D views of the orbit.

mod annotations;
mod camera;
mod camera3d;
mod curve;
mod orbit_renderer;
mod renderer3d;

use eframe::egui::{self, Color32, FontId, Sense, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{InputError, Solution};
use serde::{Deserialize, Serialize};

use camera::Camera;
use camera3d::{Camera3, Preset};
use orbit_renderer::Layers;

/// Zoom factor of the toolbar buttons.
const ZOOM_STEP: f64 = 1.3;

/// Camera and layer choices, kept while the user changes pages.
#[derive(Default)]
pub struct View {
    three_d: bool,
    camera3: Camera3,
    camera: Camera,
    layers: Layers,
}

/// The choices of a [`View`] that are remembered between sessions.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct ViewSettings {
    three_d: bool,
    /// Viewing direction of the 3D view: azimuth and elevation, radians.
    direction: [f64; 2],
    layers: Layers,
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
        }
    }

    pub fn apply(&mut self, settings: ViewSettings) {
        self.three_d = settings.three_d;
        self.camera3.set_direction(settings.direction);
        self.layers = settings.layers;
    }

    /// Fits both views to the orbit again, keeping the viewing direction.
    pub fn fit(&mut self) {
        self.camera.auto_fit = true;
        self.camera3.fit();
    }

    pub fn show(&mut self, ui: &mut egui::Ui, lang: Lang, solved: &Result<Solution, InputError>) {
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
            if self.three_d {
                ui.checkbox(
                    &mut layers.plane,
                    lang.pick("Plane and axes", "Plano y ejes"),
                );
                ui.checkbox(&mut layers.angles, lang.pick("Angles", "Ángulos"));
            }
        });
        if self.three_d {
            self.preset_buttons(ui, lang, solved.as_ref().ok());
        }

        let size = ui.available_size().max(Vec2::splat(50.0));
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
                return;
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

        if self.three_d {
            self.camera3
                .frame(renderer3d::framing_radius(solution), canvas);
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
            renderer3d::draw(&painter, canvas, self.camera3, lang, solution, self.layers);
        } else {
            self.camera.frame(orbit_renderer::bounds(solution), canvas);
            self.camera.pan(response.drag_delta());
            self.camera.zoom(button_zoom, canvas.center(), canvas);
            if let Some((factor, pointer)) = wheel {
                self.camera.zoom(factor, pointer, canvas);
            }
            orbit_renderer::draw(&painter, canvas, self.camera, lang, solution, self.layers);
        }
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
