//! Projection and depth-aware drawing primitives of the 3D view.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use super::super::annotations::arrow_head;
use super::super::camera3d::Camera3;
use super::super::curve::sample;

pub(super) const PLANE: Color32 = Color32::from_gray(75);
pub(super) const ANGLE: Color32 = Color32::from_rgb(200, 160, 255);
/// Longest segment, so that hidden parts start and end close to the truth.
pub(super) const MAX_SEGMENT: f32 = 5.0;
/// Opacity of what lies behind the central body.
pub(super) const HIDDEN: f32 = 0.22;
/// Opacity of the orbit below the reference plane.
pub(super) const BELOW: f32 = 0.55;

pub(super) type Vector = [f64; 3];

pub(super) fn scaled(v: Vector, k: f64) -> Vector {
    v.map(|x| x * k)
}

/// `a·cos t + b·sin t` for perpendicular unit vectors: a point of a circle.
pub(super) fn turned(a: Vector, b: Vector, t: f64) -> Vector {
    let (s, c) = t.sin_cos();
    std::array::from_fn(|i| a[i] * c + b[i] * s)
}

pub(super) const X: Vector = [1.0, 0.0, 0.0];
pub(super) const Y: Vector = [0.0, 1.0, 0.0];
pub(super) const Z: Vector = [0.0, 0.0, 1.0];
pub(super) const ORIGIN: Vector = [0.0, 0.0, 0.0];

pub(super) struct Scene<'a> {
    pub(super) painter: &'a Painter,
    pub(super) canvas: Rect,
    pub(super) camera: Camera3,
    /// Central body radius, m (0 when unknown).
    pub(super) body: f64,
    /// Length in metres of one screen point.
    pub(super) point: f64,
}

impl Scene<'_> {
    pub(super) fn at(&self, world: Vector) -> Pos2 {
        self.camera.to_screen(world, self.canvas)
    }

    /// Draws a curve, fading what the body hides and, if `shade_below`, what is
    /// under the reference plane.
    pub(super) fn curve(
        &self,
        world: impl Fn(f64) -> Vector,
        from: f64,
        to: f64,
        stroke: Stroke,
        shade_below: bool,
    ) {
        let samples = sample(|u| self.at(world(u)), from, to, self.canvas, MAX_SEGMENT);
        let opacity = |u: f64| {
            let p = world(u);
            if self.camera.hidden_by_ball(p, self.body) {
                HIDDEN
            } else if shade_below && p[2] < 0.0 {
                BELOW
            } else {
                1.0
            }
        };
        // Join neighbouring segments of equal opacity into one line.
        let mut run = vec![samples[0].1];
        let mut current = None;
        for pair in samples.windows(2) {
            let value = opacity(0.5 * (pair[0].0 + pair[1].0));
            if current.is_some_and(|c| c != value) {
                let start = *run.last().expect("run is never empty");
                self.line(std::mem::replace(&mut run, vec![start]), stroke, current);
            }
            current = Some(value);
            run.push(pair[1].1);
        }
        self.line(run, stroke, current);
    }

    pub(super) fn line(&self, points: Vec<Pos2>, stroke: Stroke, opacity: Option<f32>) {
        let colour = stroke.color.gamma_multiply(opacity.unwrap_or(1.0));
        self.painter
            .add(Shape::line(points, Stroke::new(stroke.width, colour)));
    }

    pub(super) fn segment(&self, from: Vector, to: Vector, stroke: Stroke) {
        let world = |t: f64| std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
        self.curve(world, 0.0, 1.0, stroke, false);
    }

    pub(super) fn arrow(&self, from: Vector, to: Vector, stroke: Stroke) {
        self.segment(from, to, stroke);
        let (tail, tip) = (self.at(from), self.at(to));
        arrow_head(self.painter, tip, tip - tail, 9.0, stroke.color);
    }

    /// Offset pointing away from the focus on screen, for a label at `at`.
    pub(super) fn outward(&self, at: Pos2, distance: f32) -> Vec2 {
        let direction = (at - self.at(ORIGIN)).normalized();
        if direction == Vec2::ZERO {
            Vec2::new(distance, -distance)
        } else {
            direction * distance
        }
    }
}
