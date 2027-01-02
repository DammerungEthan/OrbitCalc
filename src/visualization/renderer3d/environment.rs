//! Reference plane, axes and central body.

use super::super::palette::colors;
use std::f64::consts::{PI, TAU};

use eframe::egui::{Pos2, Shape, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::Solution;

use super::super::annotations::{Labels, Priority};
use super::super::curve::sample;
use super::super::orbit_renderer::Layers;
use super::scene::*;

/// Rings and spokes of the `XY` plane.
pub(super) fn reference_plane(
    scene: &Scene<'_>,
    labels: &mut Labels,
    lang: Lang,
    layers: Layers,
    size: f64,
) {
    let stroke = Stroke::new(1.0, colors().faint);
    for ring in 1..=4 {
        let radius = size * f64::from(ring) / 4.0;
        scene.curve(|t| scaled(turned(X, Y, t), radius), 0.0, TAU, stroke, false);
    }
    for spoke in 0..12 {
        let direction = turned(X, Y, TAU * f64::from(spoke) / 12.0);
        scene.segment(ORIGIN, scaled(direction, size), stroke);
    }
    if layers.labels {
        let at = scene.at(scaled(turned(X, Y, -0.75 * PI), size));
        labels.add(
            Priority::Reference,
            at,
            scene.outward(at, 8.0),
            lang.pick("reference plane", "plano de referencia"),
            colors().reference,
        );
    }
}

pub(super) fn axes(scene: &Scene<'_>, labels: &mut Labels, layers: Layers, size: f64) {
    for (axis, name) in [(X, "X"), (Y, "Y"), (Z, "Z")] {
        let end = scaled(axis, size);
        scene.arrow(ORIGIN, end, Stroke::new(1.0, colors().reference));
        labels.avoid_line(&[scene.at(ORIGIN), scene.at(end)]);
        if layers.labels {
            let at = scene.at(end);
            labels.add(
                Priority::Apsis,
                at,
                scene.outward(at, 10.0),
                name,
                colors().text,
            );
        }
    }
}

/// An orthographic sphere is a disc; its equator and two meridians give depth.
pub(super) fn central_body(
    scene: &Scene<'_>,
    labels: &mut Labels,
    lang: Lang,
    solution: &Solution,
    show_labels: bool,
) {
    let centre = scene.at(ORIGIN);
    let radius = (scene.body * scene.camera.scale()) as f32;
    let enlarged = radius < 4.0;
    // Polygon rather than a circle shape: egui's gets coarse when very large.
    let points: Vec<Pos2> = (0..256)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 256.0;
            centre + radius.max(4.0) * Vec2::angled(angle)
        })
        .collect();
    scene
        .painter
        .add(Shape::convex_polygon(points, colors().body, Stroke::NONE));
    if !enlarged {
        let stroke = Stroke::new(1.0, colors().edge);
        let r = scene.body * 1.001;
        for (a, b) in [(X, Y), (X, Z), (Y, Z)] {
            let circle = |t| scaled(turned(a, b, t), r);
            // Only the half facing the viewer.
            let samples = sample(|t| scene.at(circle(t)), 0.0, TAU, scene.canvas, MAX_SEGMENT);
            for pair in samples.windows(2) {
                if scene.camera.depth(circle(0.5 * (pair[0].0 + pair[1].0))) > 0.0 {
                    scene.painter.line_segment([pair[0].1, pair[1].1], stroke);
                }
            }
        }
    }
    if show_labels {
        let mut text = lang.term(solution.body_name).to_owned();
        if solution.body_radius.is_none() {
            text.push_str(lang.pick(", size unknown", ", tamaño desconocido"));
        } else if enlarged {
            text.push_str(lang.pick(", marker not to scale", ", marca fuera de escala"));
        }
        labels.add(
            Priority::Body,
            centre,
            Vec2::new(0.0, 12.0),
            text,
            colors().text,
        );
    }
}
