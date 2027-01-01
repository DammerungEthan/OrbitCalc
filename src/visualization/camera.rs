//! Mapping between the orbital plane (metres, y up) and the screen (points,
//! y down). Computed in `f64` and converted to `f32` only at the end.

use eframe::egui::{Pos2, Rect, Vec2};

/// Zoom limits relative to the fitted view.
const MIN_ZOOM: f64 = 0.02;
const MAX_ZOOM: f64 = 1e4;
/// Fraction of the canvas used by a fitted view.
const FIT_MARGIN: f64 = 0.74;

/// Axis-aligned bounds in the orbital plane, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Bounds {
    pub fn around(point: [f64; 2]) -> Self {
        Self {
            min: point,
            max: point,
        }
    }

    pub fn include(&mut self, [x, y]: [f64; 2]) {
        self.min = [self.min[0].min(x), self.min[1].min(y)];
        self.max = [self.max[0].max(x), self.max[1].max(y)];
    }
}

/// Follows the orbit automatically until the user pans or zooms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// World point shown at the middle of the canvas.
    center: [f64; 2],
    /// Screen points per metre.
    scale: f64,
    fit_scale: f64,
    pub auto_fit: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center: [0.0, 0.0],
            scale: 1.0,
            fit_scale: 1.0,
            auto_fit: true,
        }
    }
}

impl Camera {
    /// Records what a fitted view of `bounds` would be, and applies it while
    /// `auto_fit` is on.
    pub fn frame(&mut self, bounds: Bounds, canvas: Rect) {
        let width = (bounds.max[0] - bounds.min[0]).max(1.0);
        let height = (bounds.max[1] - bounds.min[1]).max(1.0);
        let scale = (f64::from(canvas.width()) / width).min(f64::from(canvas.height()) / height)
            * FIT_MARGIN;
        if !(scale.is_finite() && scale > 0.0) {
            return;
        }
        self.fit_scale = scale;
        if self.auto_fit {
            self.scale = scale;
            self.center = [
                0.5 * (bounds.min[0] + bounds.max[0]),
                0.5 * (bounds.min[1] + bounds.max[1]),
            ];
        }
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn to_screen(self, [x, y]: [f64; 2], canvas: Rect) -> Pos2 {
        let middle = canvas.center();
        Pos2::new(
            (f64::from(middle.x) + (x - self.center[0]) * self.scale) as f32,
            (f64::from(middle.y) - (y - self.center[1]) * self.scale) as f32,
        )
    }

    pub fn to_world(self, position: Pos2, canvas: Rect) -> [f64; 2] {
        let offset = position - canvas.center();
        [
            self.center[0] + f64::from(offset.x) / self.scale,
            self.center[1] - f64::from(offset.y) / self.scale,
        ]
    }

    /// Moves the picture by a screen-space drag.
    pub fn pan(&mut self, delta: Vec2) {
        if delta != Vec2::ZERO {
            self.center[0] -= f64::from(delta.x) / self.scale;
            self.center[1] += f64::from(delta.y) / self.scale;
            self.auto_fit = false;
        }
    }

    /// Zooms by `factor`, keeping the world point under `anchor` in place.
    pub fn zoom(&mut self, factor: f64, anchor: Pos2, canvas: Rect) {
        if !(factor.is_finite() && factor > 0.0) || factor == 1.0 {
            return;
        }
        let fixed = self.to_world(anchor, canvas);
        self.scale =
            (self.scale * factor).clamp(self.fit_scale * MIN_ZOOM, self.fit_scale * MAX_ZOOM);
        let moved = self.to_world(anchor, canvas);
        self.center[0] += fixed[0] - moved[0];
        self.center[1] += fixed[1] - moved[1];
        self.auto_fit = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas() -> Rect {
        Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(800.0, 600.0))
    }

    fn fitted() -> Camera {
        let mut camera = Camera::default();
        let mut bounds = Bounds::around([-3e7, -1e7]);
        bounds.include([1e7, 1e7]);
        camera.frame(bounds, canvas());
        camera
    }

    #[test]
    fn fit_keeps_bounds_inside_with_equal_axis_scales() {
        let camera = fitted();
        for corner in [[-3e7, -1e7], [1e7, 1e7]] {
            assert!(canvas().contains(camera.to_screen(corner, canvas())));
        }
        let origin = camera.to_screen([0.0, 0.0], canvas());
        let right = camera.to_screen([1e7, 0.0], canvas()).x - origin.x;
        let up = origin.y - camera.to_screen([0.0, 1e7], canvas()).y;
        assert!((right - up).abs() < 1e-3);
    }

    #[test]
    fn zoom_keeps_the_anchor_fixed_and_is_limited() {
        let mut camera = fitted();
        let anchor = Pos2::new(700.0, 200.0);
        let before = camera.to_world(anchor, canvas());
        camera.zoom(3.0, anchor, canvas());
        let after = camera.to_world(anchor, canvas());
        assert!((before[0] - after[0]).abs() < 1.0 && (before[1] - after[1]).abs() < 1.0);
        assert!(!camera.auto_fit);
        camera.zoom(1e30, anchor, canvas());
        assert!(camera.scale <= camera.fit_scale * MAX_ZOOM);
    }

    #[test]
    fn pan_follows_the_pointer() {
        let mut camera = fitted();
        let start = camera.to_screen([0.0, 0.0], canvas());
        camera.pan(Vec2::new(30.0, -20.0));
        let end = camera.to_screen([0.0, 0.0], canvas());
        assert!((end - start - Vec2::new(30.0, -20.0)).length() < 1e-3);
    }
}
