//! Launching the spacecraft: dragging the tip of the velocity arrow. The
//! position stays; only the velocity changes.

use eframe::egui::{self, CursorIcon, Key, PointerButton, Pos2, Rect, Response, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{OrbitInput, Solution, launch};
use orbitcalc::physics::orbital_velocity::velocity_perifocal;

use super::camera::Camera;
use super::orbit_renderer::{VELOCITY_ARROW, velocity_handle};
use crate::ui::widgets::format_number;

/// How close to the tip a drag must start, points.
const GRAB_RADIUS: f32 = 14.0;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Launcher {
    #[default]
    Idle,
    /// Holding the tip; the offset from the pointer avoids a jump on grabbing.
    Aiming(Vec2),
    /// Cancelled, until the button is released.
    Cancelled,
}

/// What the drag amounts to in this frame.
pub struct Shot {
    pub arrow: Vec2,
    pub text: String,
    /// The new orbit and its solution, if there is one.
    pub outcome: Option<(OrbitInput, Solution)>,
    /// The button was released: take the orbit.
    pub released: bool,
}

impl Launcher {
    /// Follows the pointer. `None` means that the drag, if any, is not a launch.
    pub fn update(
        &mut self,
        ui: &egui::Ui,
        response: &Response,
        camera: Camera,
        lang: Lang,
        input: &OrbitInput,
        solution: &Solution,
    ) -> Option<Shot> {
        let canvas: Rect = response.rect;
        let (craft, tip) = velocity_handle(solution, camera, canvas)?;
        let over_tip = |p: Pos2| p.distance(tip) <= GRAB_RADIUS;
        if !response.is_pointer_button_down_on() && !response.drag_stopped() {
            *self = Self::Idle;
            if response.hover_pos().is_some_and(over_tip) {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
                response.clone().on_hover_text_at_pointer(lang.pick(
                    "Drag to launch the spacecraft with another velocity",
                    "Arrastra para lanzar la nave con otra velocidad",
                ));
            }
            return None;
        }
        // Grab on pressing, so that a running animation stops under the pointer.
        if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary))
            && let Some(origin) = ui.input(|i| i.pointer.press_origin())
            && over_tip(origin)
        {
            *self = Self::Aiming(tip - origin);
        }
        let Self::Aiming(offset) = *self else {
            return None;
        };
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            *self = Self::Cancelled;
            return None;
        }
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let arrow = response.interact_pointer_pos()? + offset - craft;
        let released = response.drag_stopped();
        if released {
            *self = Self::Idle;
        }
        Some(shot(lang, input, solution, arrow, released))
    }

    /// Whether the pointer holds the arrow, or did until it was cancelled.
    pub fn holds_pointer(self) -> bool {
        self != Self::Idle
    }
}

fn shot(lang: Lang, input: &OrbitInput, solution: &Solution, arrow: Vec2, released: bool) -> Shot {
    // Screen y points down.
    let scale = solution.speed / f64::from(VELOCITY_ARROW);
    let velocity = [f64::from(arrow.x) * scale, -f64::from(arrow.y) * scale];
    let change = velocity_perifocal(
        solution.mu,
        solution.shape(),
        solution.elements.true_anomaly(),
    )
    .map_or(f64::NAN, |[x, y]| (velocity[0] - x).hypot(velocity[1] - y));

    let mut text = format!(
        "{}\nv = {} km/s, Δv = {} km/s",
        lang.pick(
            "Launching: the position stays. Release to apply, Esc to cancel.",
            "Lanzando: la posición no cambia. Suelta para aplicar, Esc cancela.",
        ),
        format_number(velocity[0].hypot(velocity[1]) / 1e3),
        format_number(change / 1e3),
    );
    let outcome = launch(input, velocity).and_then(|new| Ok((new, new.solve()?)));
    match &outcome {
        Ok((_, result)) => text.push_str(&describe(lang, result)),
        Err(error) => text.push_str(&format!("\n{}", error.message(lang))),
    }
    Shot {
        arrow,
        text,
        outcome: outcome.ok(),
        released,
    }
}

/// The figures of the orbit being aimed at.
fn describe(lang: Lang, result: &Solution) -> String {
    let shape = result.shape();
    let km = |metres: f64| format!("{} km", format_number(metres / 1e3));
    let mut text = format!(
        "\ne = {}, periapsis {}",
        format_number(shape.eccentricity()),
        km(shape.periapsis()),
    );
    match shape.apoapsis() {
        Some(apoapsis) => text.push_str(&format!(", apoapsis {}", km(apoapsis))),
        None => text.push_str(lang.pick(", open orbit", ", órbita abierta")),
    }
    if result.hits_surface() {
        text.push_str(lang.pick(
            "\nThis orbit hits the surface.",
            "\nEsta órbita choca con la superficie.",
        ));
    }
    text
}
