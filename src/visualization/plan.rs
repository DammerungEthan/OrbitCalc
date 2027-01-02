//! A chain of orbits left by burns, drawn in the plane of the first one.

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Shape, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::Solution;

use super::annotations::{Labels, Priority};
use super::annotations::{cross, diamond, scale_bar};
use super::camera::{Bounds, Camera};
use super::curve::sample;
use super::orbit_renderer::{BODY, GHOST, ORBIT, SPACECRAFT, TEXT};

/// Draws `orbits`: the start, then the one after each burn. Every orbit begins
/// where its burn happened. `target` is a point to mark, m, reference frame.
pub fn draw_plan(painter: &Painter, lang: Lang, orbits: &[Solution], target: Option<[f64; 3]>) {
    let canvas = painter.clip_rect();
    painter.rect_filled(canvas, 4.0, Color32::from_rgb(12, 14, 20));
    let Some(first) = orbits.first() else {
        return;
    };
    let view = first.elements.orientation();
    // Curve parameter to the drawing plane, exact; tilted orbits foreshorten.
    let curve = |orbit: &Solution| {
        let frame = orbit.elements.orientation();
        let shape = orbit.shape();
        move |u| view.project(frame.to_reference(shape.point_at_parameter(u)))
    };
    let reach = |orbit: &Solution| {
        let shape = orbit.shape();
        shape.parameter_at_radius((5.0 * shape.periapsis()).max(1.3 * orbit.radius))
    };

    let body = first.body_radius.unwrap_or(0.0);
    let mut bounds = Bounds::around([-body, -body]);
    bounds.include([body, body]);
    for orbit in orbits {
        let (point, limit) = (curve(orbit), reach(orbit));
        for k in -32..=32 {
            bounds.include(point(limit * f64::from(k) / 32.0));
        }
    }
    if let Some(target) = target {
        bounds.include(view.project(target));
    }
    let mut camera = Camera::default();
    camera.frame(bounds, canvas);
    let at = |world| camera.to_screen(world, canvas);

    let focus = at([0.0, 0.0]);
    painter.circle_filled(focus, ((body * camera.scale()) as f32).max(4.0), BODY);
    cross(painter, focus, 3.0, Color32::WHITE);

    let mut labels = Labels::default();
    for (index, orbit) in orbits.iter().enumerate() {
        let (point, limit) = (curve(orbit), reach(orbit));
        let points: Vec<Pos2> = sample(|u| at(point(u)), -limit, limit, canvas, f32::INFINITY)
            .into_iter()
            .map(|(_, position)| position)
            .collect();
        // The one you end on stands out; the ones left behind are dashed.
        if index + 1 == orbits.len() {
            painter.add(Shape::line(points, Stroke::new(2.0, ORBIT)));
        } else {
            painter.extend(Shape::dashed_line(
                &points,
                Stroke::new(1.5, GHOST),
                8.0,
                5.0,
            ));
        }
        if let Ok(position) = orbit
            .shape()
            .position_perifocal(orbit.elements.true_anomaly())
        {
            let frame = orbit.elements.orientation();
            let spot = at(view.project(frame.to_reference(position)));
            painter.circle_filled(spot, 5.0, SPACECRAFT);
            let name = if index == 0 {
                lang.pick("start", "inicio").to_owned()
            } else {
                index.to_string()
            };
            labels.add(
                Priority::Apsis,
                spot,
                (spot - focus).normalized() * 14.0,
                name,
                SPACECRAFT,
            );
        }
    }
    if let Some(target) = target {
        let spot = at(view.project(target));
        diamond(painter, spot, 7.0, Color32::WHITE);
        let name = lang.pick("target", "objetivo");
        labels.add(
            Priority::Spacecraft,
            spot,
            Vec2::new(0.0, -16.0),
            name,
            TEXT,
        );
    }
    let caption = painter.text(
        canvas.left_top() + Vec2::new(10.0, 8.0),
        Align2::LEFT_TOP,
        lang.pick(
            "Plane of the starting orbit",
            "Plano de la órbita de partida",
        ),
        FontId::proportional(12.0),
        Color32::from_gray(140),
    );
    labels.reserve(caption);
    scale_bar(painter, &mut labels, canvas, camera.scale(), TEXT);
    labels.draw(painter);
}
