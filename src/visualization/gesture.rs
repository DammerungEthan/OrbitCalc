//! What the mouse can change on the 2D drawing: the tip of the velocity arrow
//! launches the spacecraft; the spacecraft and the apsides can be moved.

use eframe::egui::{self, CursorIcon, Key, PointerButton, Pos2, Response, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Drag, OrbitInput, Solution, drag, launch};
use orbitcalc::physics::ConicKind;
use orbitcalc::physics::orbital_velocity::velocity_perifocal;

use super::camera::Camera;
use super::orbit_renderer::{VELOCITY_ARROW, spacecraft_parameter, velocity_handle};
use crate::ui::widgets::format_number;

/// How close to a handle a drag must start, points.
const GRAB_RADIUS: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Handle {
    Velocity,
    Spacecraft,
    Periapsis,
    Apoapsis,
}

impl Handle {
    fn hint(self, lang: Lang) -> &'static str {
        match self {
            Self::Velocity => lang.pick(
                "Drag to launch the spacecraft with another velocity",
                "Arrastra para lanzar la nave con otra velocidad",
            ),
            Self::Spacecraft => lang.pick(
                "Drag to move the spacecraft along the orbit",
                "Arrastra para mover la nave por la órbita",
            ),
            Self::Periapsis => lang.pick(
                "Drag to move the periapsis",
                "Arrastra para mover el periapsis",
            ),
            Self::Apoapsis => lang.pick(
                "Drag to move the apoapsis",
                "Arrastra para mover el apoapsis",
            ),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum State {
    #[default]
    Idle,
    /// Holding a handle. The offset from the pointer avoids a jump on grabbing;
    /// `start` is the orbit being changed.
    Holding {
        handle: Handle,
        offset: Vec2,
        start: OrbitInput,
        auto_fit: bool,
    },
    /// Cancelled, until the button is released.
    Cancelled,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Gesture {
    state: State,
}

/// A launch being aimed, not applied yet.
pub struct Shot {
    pub arrow: Vec2,
    pub result: Option<Solution>,
}

/// An orbit the user changed by hand.
#[derive(Debug, Clone, Copy)]
pub struct Edit {
    pub before: OrbitInput,
    pub new: OrbitInput,
    /// The button was released: the change can be undone as one.
    pub finished: bool,
}

/// What a gesture amounts to in this frame.
#[derive(Default)]
pub struct Outcome {
    /// Lines that say what is being changed, what stays and what comes out.
    pub text: Option<String>,
    pub shot: Option<Shot>,
    pub edit: Option<Edit>,
}

/// Screen positions of the handles, the ones on top first.
fn handles(
    solution: &Solution,
    camera: Camera,
    canvas: egui::Rect,
    arrow: bool,
) -> Vec<(Handle, Pos2)> {
    let shape = solution.shape();
    let mut found = Vec::new();
    if let Some((craft, tip)) = velocity_handle(solution, camera, canvas) {
        if arrow {
            found.push((Handle::Velocity, tip));
        }
        found.push((Handle::Spacecraft, craft));
    } else {
        let nu = solution.elements.true_anomaly();
        let at = shape.point_at_parameter(spacecraft_parameter(shape, nu));
        found.push((Handle::Spacecraft, camera.to_screen(at, canvas)));
    }
    // A circle has no apsides.
    if shape.kind() != ConicKind::Circular {
        let periapsis = camera.to_screen([shape.periapsis(), 0.0], canvas);
        found.push((Handle::Periapsis, periapsis));
        if let Some(apoapsis) = shape.apoapsis() {
            let at = camera.to_screen([-apoapsis, 0.0], canvas);
            found.push((Handle::Apoapsis, at));
        }
    }
    found
}

impl Gesture {
    /// Whether the pointer holds a handle, or did until it was cancelled.
    pub fn holds_pointer(&self) -> bool {
        self.state != State::Idle
    }

    pub fn reset(&mut self) {
        self.state = State::Idle;
    }

    /// Follows the pointer. The camera stays still while a handle is held, so
    /// that the picture does not rescale under it.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        ui: &egui::Ui,
        response: &Response,
        camera: &mut Camera,
        lang: Lang,
        input: &OrbitInput,
        solution: &Solution,
        arrow: bool,
    ) -> Outcome {
        let canvas = response.rect;
        let under = |camera: Camera, p: Pos2| {
            handles(solution, camera, canvas, arrow)
                .into_iter()
                .find(|(_, at)| at.distance(p) <= GRAB_RADIUS)
        };
        if !response.is_pointer_button_down_on() && !response.drag_stopped() {
            if let State::Holding { auto_fit, .. } = self.state {
                camera.auto_fit = auto_fit;
            }
            self.state = State::Idle;
            if let Some((handle, _)) = response.hover_pos().and_then(|p| under(*camera, p)) {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
                response.clone().on_hover_text_at_pointer(handle.hint(lang));
            }
            return Outcome::default();
        }
        // Grab on pressing, so that a running animation stops under the pointer.
        if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary))
            && let Some(origin) = ui.input(|i| i.pointer.press_origin())
            && let Some((handle, at)) = under(*camera, origin)
        {
            self.state = State::Holding {
                handle,
                offset: at - origin,
                start: *input,
                auto_fit: camera.auto_fit,
            };
            camera.auto_fit = false;
        }
        let State::Holding {
            handle,
            offset,
            start,
            auto_fit,
        } = self.state
        else {
            return Outcome::default();
        };
        let finished = response.drag_stopped();
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.state = State::Cancelled;
            camera.auto_fit = auto_fit;
            // A moved point has already changed the orbit: put it back.
            let back = (handle != Handle::Velocity).then_some(Edit {
                before: start,
                new: start,
                finished: false,
            });
            return Outcome {
                edit: back,
                ..Default::default()
            };
        }
        // A press that has not moved yet changes nothing.
        let moving = response.dragged() || finished;
        let Some(pointer) = response.interact_pointer_pos().filter(|_| moving) else {
            if finished {
                self.state = State::Idle;
            }
            return Outcome::default();
        };
        if finished {
            self.state = State::Idle;
            camera.auto_fit = auto_fit;
        }
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let target = pointer + offset;
        if handle == Handle::Velocity {
            let Some((craft, _)) = velocity_handle(solution, *camera, canvas) else {
                return Outcome::default();
            };
            let (text, mut outcome) = aim(lang, input, solution, target - craft);
            if finished {
                // The new orbit is drawn turned to its own periapsis: fit it.
                if let Some((new, _)) = outcome {
                    camera.auto_fit = true;
                    return Outcome {
                        edit: Some(Edit {
                            before: start,
                            new,
                            finished: true,
                        }),
                        ..Default::default()
                    };
                }
            }
            return Outcome {
                text: Some(text),
                shot: Some(Shot {
                    arrow: target - craft,
                    result: outcome.take().map(|(_, result)| result),
                }),
                edit: None,
            };
        }

        let [x, y] = camera.to_world(target, canvas);
        let (to, kept) = match handle {
            Handle::Periapsis if solution.period.is_none() => (
                Drag::Periapsis(x.max(1.0)),
                lang.pick(
                    "Moving periapsis: e, the plane and ν stay.",
                    "Moviendo el periapsis: no cambian e, el plano ni ν.",
                ),
            ),
            Handle::Periapsis => (
                Drag::Periapsis(x.max(1.0)),
                lang.pick(
                    "Moving periapsis: the apoapsis, the plane and ν stay.",
                    "Moviendo el periapsis: no cambian el apoapsis, el plano ni ν.",
                ),
            ),
            Handle::Apoapsis => (
                Drag::Apoapsis((-x).max(1.0)),
                lang.pick(
                    "Moving apoapsis: the periapsis, the plane and ν stay.",
                    "Moviendo el apoapsis: no cambian el periapsis, el plano ni ν.",
                ),
            ),
            _ => (
                Drag::Spacecraft(y.atan2(x)),
                lang.pick(
                    "Moving the spacecraft: the orbit stays.",
                    "Moviendo la nave: la órbita no cambia.",
                ),
            ),
        };
        let Ok(new) = drag(&start, to) else {
            return Outcome::default();
        };
        Outcome {
            text: Some(format!(
                "{kept}\n{}",
                lang.pick("Esc to cancel.", "Esc cancela.")
            )),
            shot: None,
            edit: Some(Edit {
                before: start,
                new,
                finished,
            }),
        }
    }
}

/// The text and result of a launch with the arrow as dragged.
fn aim(
    lang: Lang,
    input: &OrbitInput,
    solution: &Solution,
    arrow: Vec2,
) -> (String, Option<(OrbitInput, Solution)>) {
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
    (text, outcome.ok())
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
