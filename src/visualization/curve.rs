//! Screen polylines of conic sections, refined according to the zoom level.

use eframe::egui::{Pos2, Rect};
use orbitcalc::physics::OrbitShape;

use super::camera::Camera;

/// Largest allowed distance between the polyline and the true curve, points.
const TOLERANCE: f32 = 0.25;
const INITIAL_SEGMENTS: u32 = 64;
const MAX_DEPTH: u32 = 24;

/// Samples the conic for curve parameters in `[from, to]`. Parts off the canvas
/// are left coarse.
pub fn trace(shape: OrbitShape, from: f64, to: f64, camera: Camera, canvas: Rect) -> Vec<Pos2> {
    let point = |u| camera.to_screen(shape.point_at_parameter(u), canvas);
    sample(point, from, to, canvas, f32::INFINITY)
        .into_iter()
        .map(|(_, position)| position)
        .collect()
}

/// Screen polyline of any parametric curve, as `(parameter, position)`. Visible
/// segments follow the curve within the tolerance and are no longer than
/// `max_length` points.
pub fn sample(
    point: impl Fn(f64) -> Pos2,
    from: f64,
    to: f64,
    canvas: Rect,
    max_length: f32,
) -> Vec<(f64, Pos2)> {
    let tracer = Tracer {
        point,
        canvas,
        max_length,
    };
    let step = (to - from) / f64::from(INITIAL_SEGMENTS);
    let at = |u| (u, (tracer.point)(u));
    let mut points = vec![at(from)];
    for i in 0..INITIAL_SEGMENTS {
        let u0 = from + step * f64::from(i);
        let u1 = from + step * f64::from(i + 1);
        tracer.refine(at(u0), at(u1), 0, &mut points);
    }
    points
}

struct Tracer<F> {
    point: F,
    canvas: Rect,
    max_length: f32,
}

impl<F: Fn(f64) -> Pos2> Tracer<F> {
    /// Appends the points after `a` up to and including `b`.
    fn refine(&self, a: (f64, Pos2), b: (f64, Pos2), depth: u32, out: &mut Vec<(f64, Pos2)>) {
        let u = 0.5 * (a.0 + b.0);
        let middle = (u, (self.point)(u));
        let deviation = distance_to_segment(middle.1, a.1, b.1);
        let mut extent = Rect::from_two_pos(a.1, b.1);
        extent.extend_with(middle.1);
        let visible = extent.expand(deviation + 2.0).intersects(self.canvas);
        let coarse = deviation > TOLERANCE || a.1.distance(b.1) > self.max_length;
        if visible && coarse && depth < MAX_DEPTH {
            self.refine(a, middle, depth + 1, out);
            self.refine(middle, b, depth + 1, out);
        } else {
            out.push(middle);
            out.push(b);
        }
    }
}

fn distance_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let length_sq = ab.length_sq();
    let t = if length_sq > 0.0 {
        ((p - a).dot(ab) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    p.distance(a + ab * t)
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use eframe::egui::Vec2;

    use super::*;
    use crate::visualization::camera::Bounds;

    /// The polyline must stay on the true conic even when zoomed far in.
    #[test]
    fn polyline_stays_on_the_curve_when_zoomed() {
        let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let shape = OrbitShape::from_periapsis(7e6, 0.7).unwrap();
        let mut camera = Camera::default();
        let mut bounds = Bounds::around([-4e7, -2e7]);
        bounds.include([7e6, 2e7]);
        camera.frame(bounds, canvas);
        let periapsis = camera.to_screen([7e6, 0.0], canvas);
        camera.zoom(500.0, periapsis, canvas);
        camera.pan(canvas.center() - periapsis);

        let points = trace(shape, -PI, PI, camera, canvas);
        let mut checked = 0;
        for pair in points.windows(2) {
            let mid = pair[0] + (pair[1] - pair[0]) * 0.5;
            if canvas.contains(mid) {
                let [x, y] = camera.to_world(mid, canvas);
                // r − (p − e·x) = 0 on the conic; convert the error to points.
                let error = (x.hypot(y) - (shape.semi_latus_rectum() - 0.7 * x)) * camera.scale();
                assert!(error.abs() < 1.0, "off by {error} points");
                checked += 1;
            }
        }
        assert!(checked > 2, "the curve should cross the canvas");
    }
}
