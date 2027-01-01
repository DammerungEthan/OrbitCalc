//! Interactive 2D view of the orbital plane.

mod annotations;
mod camera;
mod curve;
mod orbit_renderer;

use eframe::egui::{self, Color32, FontId, Sense, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{InputError, Solution};

use camera::Camera;
use orbit_renderer::Layers;

/// Zoom factor of the toolbar buttons.
const ZOOM_STEP: f64 = 1.3;

/// Camera and layer choices, kept while the user changes pages.
#[derive(Default)]
pub struct View {
    camera: Camera,
    layers: Layers,
}

impl View {
    pub fn show(&mut self, ui: &mut egui::Ui, lang: Lang, solved: &Result<Solution, InputError>) {
        let mut button_zoom = 1.0;
        ui.horizontal_wrapped(|ui| {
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
                self.camera.auto_fit = true;
            }
            ui.separator();
            ui.checkbox(
                &mut self.layers.reference,
                lang.pick("Reference lines", "Líneas de referencia"),
            );
            ui.checkbox(&mut self.layers.labels, lang.pick("Labels", "Etiquetas"));
            ui.checkbox(
                &mut self.layers.radius_vector,
                lang.pick("Radius vector", "Radio vector"),
            );
            ui.checkbox(
                &mut self.layers.velocity,
                lang.pick("Velocity", "Velocidad"),
            );
        });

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

        self.camera.frame(orbit_renderer::bounds(solution), canvas);
        if response.double_clicked() {
            self.camera.auto_fit = true;
        }
        self.camera.pan(response.drag_delta());
        self.camera.zoom(button_zoom, canvas.center(), canvas);
        if let Some(pointer) = response.hover_pos() {
            // Mouse wheel, or pinch and Ctrl+wheel.
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
            let factor = f64::from(pinch) * (f64::from(scroll) * 0.005).exp();
            self.camera.zoom(factor, pointer, canvas);
        }

        orbit_renderer::draw(&painter, canvas, self.camera, lang, solution, self.layers);
    }
}
