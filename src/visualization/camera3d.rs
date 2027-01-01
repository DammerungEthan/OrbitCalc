//! Orthographic view of the reference frame: no perspective, so parallel lines
//! stay parallel and lengths are not distorted with distance.

use eframe::egui::{Pos2, Rect, Vec2};

/// Zoom limits relative to the fitted view.
const MIN_ZOOM: f64 = 0.02;
const MAX_ZOOM: f64 = 1e4;
/// Fraction of the half canvas used by a fitted view.
const FIT_MARGIN: f64 = 0.85;
/// Radians of rotation per point dragged.
const DRAG_SENSITIVITY: f64 = 0.008;

/// Viewing directions offered as buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Isometric,
    /// Looking down `+Z`: `X` right, `Y` up.
    Top,
    /// Looking along `+Y`: `X` right, `Z` up.
    Front,
    /// Looking from `+X`: `Y` right, `Z` up.
    Side,
}

pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The camera looks at the focus from the direction given by two angles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3 {
    /// Angle of the viewer around `+Z`, from `+X`.
    azimuth: f64,
    /// Angle of the viewer above the reference plane.
    elevation: f64,
    /// Screen points per metre.
    scale: f64,
    fit_scale: f64,
    /// Screen offset of the focus from the middle of the canvas.
    pan: Vec2,
    /// Set once the user zooms: the scale then stays put.
    locked: bool,
}

impl Default for Camera3 {
    fn default() -> Self {
        let mut camera = Self {
            azimuth: 0.0,
            elevation: 0.0,
            scale: 1.0,
            fit_scale: 1.0,
            pan: Vec2::ZERO,
            locked: false,
        };
        camera.look(Preset::Isometric);
        camera
    }
}

impl Camera3 {
    pub fn look(&mut self, preset: Preset) {
        let quarter = std::f64::consts::FRAC_PI_2;
        (self.azimuth, self.elevation) = match preset {
            Preset::Isometric => (-quarter / 2.0, (1.0 / 2f64.sqrt()).atan()),
            Preset::Top => (-quarter, quarter),
            Preset::Front => (-quarter, 0.0),
            Preset::Side => (0.0, 0.0),
        };
    }

    /// Azimuth and elevation of the viewer.
    pub fn direction(&self) -> [f64; 2] {
        [self.azimuth, self.elevation]
    }

    pub fn set_direction(&mut self, [azimuth, elevation]: [f64; 2]) {
        if azimuth.is_finite() && elevation.is_finite() {
            let quarter = std::f64::consts::FRAC_PI_2;
            self.azimuth = azimuth;
            self.elevation = elevation.clamp(-quarter, quarter);
        }
    }

    /// Forgets the user's zoom and pan.
    pub fn fit(&mut self) {
        self.pan = Vec2::ZERO;
        self.locked = false;
    }

    /// Looks straight along `direction` (towards the viewer).
    pub fn look_from(&mut self, [x, y, z]: [f64; 3]) {
        self.elevation = z.atan2(x.hypot(y));
        // Straight above or below, keep X to the right.
        self.azimuth = if x.hypot(y) > 1e-9 {
            y.atan2(x)
        } else {
            -std::f64::consts::FRAC_PI_2
        };
    }

    /// Unit vectors `[right, up, towards the viewer]` in the reference frame.
    pub fn basis(&self) -> [[f64; 3]; 3] {
        let (sa, ca) = self.azimuth.sin_cos();
        let (se, ce) = self.elevation.sin_cos();
        [
            [-sa, ca, 0.0],
            [-se * ca, -se * sa, ce],
            [ce * ca, ce * sa, se],
        ]
    }

    /// Fits a sphere of `radius` around the focus. Being a sphere, turning the
    /// view never changes the scale.
    pub fn frame(&mut self, radius: f64, canvas: Rect) {
        let half = f64::from(canvas.width().min(canvas.height())) / 2.0;
        let scale = half / radius.max(1.0) * FIT_MARGIN;
        if scale.is_finite() && scale > 0.0 {
            self.fit_scale = scale;
            if !self.locked {
                self.scale = scale;
            }
        }
    }

    pub fn reset(&mut self) {
        *self = Self {
            fit_scale: self.fit_scale,
            scale: self.fit_scale,
            ..Self::default()
        };
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn to_screen(self, point: [f64; 3], canvas: Rect) -> Pos2 {
        let [right, up, _] = self.basis();
        let middle = canvas.center() + self.pan;
        Pos2::new(
            (f64::from(middle.x) + dot(point, right) * self.scale) as f32,
            (f64::from(middle.y) - dot(point, up) * self.scale) as f32,
        )
    }

    /// Distance of `point` in front of the focus, towards the viewer, m.
    pub fn depth(&self, point: [f64; 3]) -> f64 {
        dot(point, self.basis()[2])
    }

    /// Whether a ball of `radius` at the focus covers `point`.
    pub fn hidden_by_ball(&self, point: [f64; 3], radius: f64) -> bool {
        let depth = self.depth(point);
        let off_axis_sq = dot(point, point) - depth * depth;
        off_axis_sq < radius * radius && depth < (radius * radius - off_axis_sq).sqrt()
    }

    pub fn rotate(&mut self, drag: Vec2) {
        let quarter = std::f64::consts::FRAC_PI_2;
        self.azimuth -= f64::from(drag.x) * DRAG_SENSITIVITY;
        self.elevation =
            (self.elevation + f64::from(drag.y) * DRAG_SENSITIVITY).clamp(-quarter, quarter);
    }

    pub fn pan(&mut self, drag: Vec2) {
        self.pan += drag;
    }

    /// Zooms by `factor`, keeping what is under `anchor` in place.
    pub fn zoom(&mut self, factor: f64, anchor: Pos2, canvas: Rect) {
        if !(factor.is_finite() && factor > 0.0) || factor == 1.0 {
            return;
        }
        let scale =
            (self.scale * factor).clamp(self.fit_scale * MIN_ZOOM, self.fit_scale * MAX_ZOOM);
        let applied = (scale / self.scale) as f32;
        let from_focus = anchor - (canvas.center() + self.pan);
        self.pan -= from_focus * (applied - 1.0);
        self.scale = scale;
        self.locked = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))
    }

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
    }

    #[test]
    fn presets_show_the_expected_axes() {
        let mut camera = Camera3::default();
        for (preset, right, up) in [
            (Preset::Top, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            (Preset::Front, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            (Preset::Side, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ] {
            camera.look(preset);
            let [r, u, _] = camera.basis();
            assert!(close(r, right) && close(u, up), "{preset:?}: {r:?} {u:?}");
        }
    }

    #[test]
    fn looking_from_a_direction_puts_it_towards_the_viewer() {
        let mut camera = Camera3::default();
        for d in [[0.6, 0.0, 0.8], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]] {
            camera.look_from(d);
            assert!(close(camera.basis()[2], d), "{d:?}");
        }
    }

    #[test]
    fn ball_hides_only_what_is_behind_it() {
        let mut camera = Camera3::default();
        camera.look(Preset::Top);
        assert!(camera.hidden_by_ball([0.0, 0.0, -2.0], 1.0));
        assert!(!camera.hidden_by_ball([0.0, 0.0, 2.0], 1.0));
        assert!(!camera.hidden_by_ball([2.0, 0.0, -2.0], 1.0));
    }

    #[test]
    fn zoom_keeps_the_anchor_and_rotation_keeps_the_scale() {
        let mut camera = Camera3::default();
        camera.look(Preset::Top);
        camera.frame(1e7, canvas());
        let point = [4e6, 3e6, 0.0];
        let anchor = camera.to_screen(point, canvas());
        camera.zoom(3.0, anchor, canvas());
        assert!(camera.to_screen(point, canvas()).distance(anchor) < 0.01);
        let scale = camera.scale();
        camera.rotate(Vec2::new(40.0, -25.0));
        camera.frame(1e7, canvas());
        assert_eq!(camera.scale(), scale);
    }
}
