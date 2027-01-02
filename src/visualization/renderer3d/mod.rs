//! Draws the orbit in the reference frame, showing what `i`, `Ω` and `ω` do.

mod environment;
mod orbit;
mod scene;

use super::palette::colors;
use eframe::egui::{Align2, FontId, Painter, Rect, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::Solution;

use super::Future;
use super::annotations::{Labels, scale_bar};
use super::camera3d::Camera3;
use super::orbit_renderer::{Layers, future_mark, spacecraft_parameter};
use environment::{axes, central_body, reference_plane};
use orbit::{angles, orbit, orbit_references, pinned_orbit, spacecraft};
use scene::Scene;

/// Radius of the sphere around the focus that a fitted view must contain.
pub fn framing_radius(solution: &Solution) -> f64 {
    let shape = solution.shape();
    let orbit = shape
        .apoapsis()
        .unwrap_or_else(|| (5.0 * shape.periapsis()).max(1.3 * solution.radius));
    orbit.max(solution.body_radius.unwrap_or(0.0))
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    painter: &Painter,
    canvas: Rect,
    camera: Camera3,
    lang: Lang,
    solution: &Solution,
    ghost: Option<&Solution>,
    future: Option<&Future>,
    layers: Layers,
) {
    let scene = Scene {
        painter,
        canvas,
        camera,
        body: solution.body_radius.unwrap_or(0.0),
        point: 1.0 / camera.scale(),
    };
    let mut labels = Labels::default();
    let caption = painter.text(
        canvas.left_top() + Vec2::new(10.0, 8.0),
        Align2::LEFT_TOP,
        lang.pick(
            "Reference frame: drag to rotate, right-drag to move",
            "Sistema de referencia: arrastra para girar, clic derecho para mover",
        ),
        FontId::proportional(12.0),
        colors().caption,
    );
    labels.reserve(caption);

    let frame = solution.elements.orientation();
    let size = ghost
        .map_or(0.0, framing_radius)
        .max(framing_radius(solution))
        * 1.1;
    if layers.plane {
        reference_plane(&scene, &mut labels, lang, layers, size);
    }
    central_body(&scene, &mut labels, lang, solution, layers.labels);
    if layers.plane {
        axes(&scene, &mut labels, layers, size);
    }
    if let Some(ghost) = ghost {
        pinned_orbit(&scene, &mut labels, lang, ghost, layers.labels);
    }
    orbit(&scene, &mut labels, solution, &frame);
    if layers.reference {
        orbit_references(&scene, &mut labels, lang, solution, &frame, layers.labels);
    }
    if layers.angles {
        angles(&scene, &mut labels, solution, &frame, layers.labels);
    }
    if let Some(future) = future {
        let shape = solution.shape();
        let u = spacecraft_parameter(shape, future.true_anomaly);
        let at = scene.at(frame.to_reference(shape.point_at_parameter(u)));
        future_mark(painter, &mut labels, at, &future.label);
    }
    spacecraft(&scene, &mut labels, lang, solution, &frame, layers);
    scale_bar(painter, &mut labels, canvas, camera.scale(), colors().text);
    labels.draw(painter);
}
