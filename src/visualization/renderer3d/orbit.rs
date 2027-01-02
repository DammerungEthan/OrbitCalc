//! The orbit, its reference lines and angles, and the spacecraft.

use super::super::palette::colors;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{Color32, Pos2, Shape, Stroke};
use orbitcalc::i18n::Lang;
use orbitcalc::models::Solution;
use orbitcalc::physics::{ConicKind, Orientation, orbital_velocity};

use super::super::annotations::{Labels, Priority, arrow_head, diamond};
use super::super::orbit_renderer::{Layers, spacecraft_parameter};
use super::framing_radius;
use super::scene::*;
use crate::ui::widgets::format_number;

/// Dashes of the pinned orbit.
const DASHES: u32 = 48;

/// Largest curve parameter to draw.
pub(super) fn parameter_limit(scene: &Scene<'_>, solution: &Solution) -> f64 {
    let far = f64::from(scene.canvas.width() + scene.canvas.height()) * scene.point;
    solution.shape().parameter_at_radius(
        (framing_radius(solution) * 1.5)
            .max(far)
            .max(solution.radius),
    )
}

pub(super) fn orbit(
    scene: &Scene<'_>,
    labels: &mut Labels,
    solution: &Solution,
    frame: &Orientation,
) {
    let shape = solution.shape();
    let world = |u| frame.to_reference(shape.point_at_parameter(u));

    // A faint fill makes the tilt of a closed orbit readable.
    if shape.eccentricity() < 1.0 {
        let points: Vec<Pos2> = (0..180)
            .map(|k| scene.at(world(TAU * f64::from(k) / 180.0)))
            .collect();
        scene.painter.add(Shape::convex_polygon(
            points,
            colors().orbit.gamma_multiply(0.07),
            Stroke::NONE,
        ));
    }

    let limit = parameter_limit(scene, solution);
    let drawn = scene.curve(world, -limit, limit, Stroke::new(2.0, colors().orbit), true);
    labels.avoid_line(&drawn);

    let places = if shape.eccentricity() < 1.0 {
        [1.1, 2.6, -1.9]
    } else {
        let near = shape.parameter_at_radius(2.5 * shape.periapsis());
        [-near, 0.5 * near, near]
    };
    let craft = spacecraft_parameter(shape, solution.elements.true_anomaly());
    let craft = scene.at(world(craft));
    for u in places {
        let (here, ahead) = (scene.at(world(u)), scene.at(world(u + 1e-4)));
        if here.distance(craft) > 30.0 && !scene.camera.hidden_by_ball(world(u), scene.body) {
            arrow_head(scene.painter, here, ahead - here, 11.0, colors().orbit);
        }
    }
}

/// The orbit kept for comparison, in its own orientation.
pub(super) fn pinned_orbit(
    scene: &Scene<'_>,
    labels: &mut Labels,
    lang: Lang,
    ghost: &Solution,
    show_labels: bool,
) {
    let shape = ghost.shape();
    let frame = ghost.elements.orientation();
    let world = |u| frame.to_reference(shape.point_at_parameter(u));
    let limit = parameter_limit(scene, ghost);
    // Dashed, to tell it apart; still faded where the body hides it.
    let dash = 2.0 * limit / f64::from(2 * DASHES);
    for k in 0..DASHES {
        let from = -limit + dash * f64::from(2 * k);
        scene.curve(
            world,
            from,
            from + dash,
            Stroke::new(1.5, colors().ghost),
            true,
        );
    }
    let at = scene.at(world(0.0));
    diamond(scene.painter, at, 4.0, colors().ghost);
    if show_labels {
        let name = lang.pick("pinned", "fijada");
        labels.add(
            Priority::Quantity,
            at,
            scene.outward(at, 10.0),
            name,
            colors().ghost,
        );
    }
}

/// Line of apsides, line of nodes and the points on them.
pub(super) fn orbit_references(
    scene: &Scene<'_>,
    labels: &mut Labels,
    lang: Lang,
    solution: &Solution,
    frame: &Orientation,
    show_labels: bool,
) {
    let shape = solution.shape();
    let stroke = Stroke::new(1.0, colors().reference);
    let p = shape.semi_latus_rectum();

    if shape.kind() != ConicKind::Circular {
        let periapsis = scaled(frame.periapsis, shape.periapsis());
        let other = shape.apoapsis().unwrap_or(shape.periapsis());
        let other = scaled(frame.periapsis, -other);
        labels.avoid_line(&[scene.at(other), scene.at(periapsis)]);
    }

    let mark =
        |labels: &mut Labels, at: Vector, text: String, colour: Color32, priority: Priority| {
            let screen = scene.at(at);
            let shown = if scene.camera.hidden_by_ball(at, scene.body) {
                colour.gamma_multiply(HIDDEN)
            } else {
                colour
            };
            diamond(scene.painter, screen, 5.0, shown);
            labels.avoid_marker(screen, 5.0);
            if show_labels {
                labels.add(priority, screen, scene.outward(screen, 10.0), text, colour);
            }
        };

    if shape.kind() != ConicKind::Circular {
        let periapsis = scaled(frame.periapsis, shape.periapsis());
        let far = shape.apoapsis();
        let other = scaled(frame.periapsis, -far.unwrap_or(shape.periapsis()));
        scene.segment(other, periapsis, stroke);
        let km = |m: f64| format!("{} km", format_number(m / 1e3));
        mark(
            labels,
            periapsis,
            format!("Periapsis\n{}", km(shape.periapsis())),
            colors().apsis,
            Priority::Apsis,
        );
        if let Some(apoapsis) = far {
            mark(
                labels,
                other,
                format!("Apoapsis\n{}", km(apoapsis)),
                colors().apsis,
                Priority::Apsis,
            );
        }
    }

    // Nodes are where the orbit meets the reference plane: ν = −ω and π − ω.
    if solution.elements.inclination().sin() > 1e-8 {
        let argp = solution.elements.argument_of_periapsis();
        let node_at = |nu: f64| {
            let denominator = 1.0 + shape.eccentricity() * nu.cos();
            // Open orbits may never reach a node.
            let reached = shape.normalize_true_anomaly(nu).is_ok();
            (reached && denominator > 0.0).then_some(p / denominator)
        };
        let ascending = node_at(-argp);
        let descending = node_at(PI - argp);
        let reach = |r: Option<f64>| r.unwrap_or(shape.periapsis());
        let ends = [-reach(descending), reach(ascending)].map(|r| scaled(frame.node, r));
        scene.segment(ends[0], ends[1], Stroke::new(1.0, colors().angle));
        labels.avoid_line(&ends.map(|end| scene.at(end)));
        if let Some(r) = ascending {
            let text = lang.pick("ascending node", "nodo ascendente").to_owned();
            mark(
                labels,
                scaled(frame.node, r),
                text,
                colors().angle,
                Priority::Quantity,
            );
        }
        if let Some(r) = descending {
            let text = lang.pick("descending node", "nodo descendente").to_owned();
            mark(
                labels,
                scaled(frame.node, -r),
                text,
                colors().angle,
                Priority::Reference,
            );
        }
    }
}

/// Arcs for `Ω`, `i`, `ω` and `ν`, each in the plane where it is measured.
pub(super) fn angles(
    scene: &Scene<'_>,
    labels: &mut Labels,
    solution: &Solution,
    frame: &Orientation,
    show_labels: bool,
) {
    let elements = solution.elements;
    let (raan, i) = (elements.raan(), elements.inclination());
    let argp = elements.argument_of_periapsis();
    let nu = elements.true_anomaly();
    // 90° ahead of the node, in the orbital plane.
    let node = frame.node;
    let normal = frame.normal;
    let past_node: Vector = [
        normal[1] * node[2] - normal[2] * node[1],
        normal[2] * node[0] - normal[0] * node[2],
        normal[0] * node[1] - normal[1] * node[0],
    ];
    // Horizontal direction towards which the normal leans.
    let lean = turned(X, Y, raan - FRAC_PI_2);

    // Arcs go just outside the body, where they can be read; each has its own
    // distance so that arcs in the same plane stay apart.
    let clear =
        |pixels: f64, margin: f64| (pixels * scene.point).max(scene.body + margin * scene.point);
    let mut arc = |a: Vector, b: Vector, sweep: f64, radius: f64, name: &str, colour| {
        if sweep.abs() < 1e-6 {
            return;
        }
        let world = |t| scaled(turned(a, b, t), radius);
        let drawn = scene.curve(world, 0.0, sweep, Stroke::new(1.5, colour), false);
        labels.avoid_line(&drawn);
        let end = scene.at(world(sweep));
        let before = scene.at(world(sweep * 0.9));
        arrow_head(scene.painter, end, end - before, 7.0, colour);
        if show_labels {
            let at = scene.at(world(sweep / 2.0));
            labels.add(Priority::Quantity, at, scene.outward(at, 9.0), name, colour);
        }
    };
    arc(X, Y, raan, clear(58.0, 16.0), "Ω", colors().angle);
    arc(
        node,
        past_node,
        argp,
        clear(74.0, 30.0),
        "ω",
        colors().angle,
    );
    arc(Z, lean, i, clear(66.0, 24.0), "i", colors().angle);
    let sweep = if solution.shape().eccentricity() < 1.0 {
        nu.rem_euclid(TAU)
    } else {
        nu
    };
    arc(
        frame.periapsis,
        frame.ahead,
        sweep,
        clear(40.0, 9.0),
        "ν",
        colors().text,
    );

    // The orbit normal, which `i` tilts away from Z.
    let tip = scaled(normal, clear(95.0, 52.0));
    scene.arrow(ORIGIN, tip, Stroke::new(1.5, colors().angle));
    labels.avoid_line(&[scene.at(ORIGIN), scene.at(tip)]);
    if show_labels {
        let at = scene.at(tip);
        labels.add(
            Priority::Quantity,
            at,
            scene.outward(at, 9.0),
            "h",
            colors().angle,
        );
    }
}

pub(super) fn spacecraft(
    scene: &Scene<'_>,
    labels: &mut Labels,
    lang: Lang,
    solution: &Solution,
    frame: &Orientation,
    layers: Layers,
) {
    let shape = solution.shape();
    let nu = solution.elements.true_anomaly();
    let u = spacecraft_parameter(shape, nu);
    let world = frame.to_reference(shape.point_at_parameter(u));
    let at = scene.at(world);

    if layers.radius_vector {
        scene.segment(ORIGIN, world, Stroke::new(1.5, colors().spacecraft));
        labels.avoid_line(&[scene.at(ORIGIN), at]);
    }
    if layers.velocity
        && let Ok(v) = orbital_velocity::velocity_perifocal(solution.mu, shape, nu)
    {
        // Same fixed length in space, so it foreshortens with the view.
        let direction = frame.to_reference(v);
        let length = 60.0 * scene.point / v[0].hypot(v[1]);
        let tip: Vector = std::array::from_fn(|i| world[i] + direction[i] * length);
        scene.arrow(world, tip, Stroke::new(2.0, colors().velocity));
        labels.avoid_line(&[at, scene.at(tip)]);
        if layers.labels {
            let text = format!("v = {} km/s", format_number(solution.speed / 1e3));
            let end = scene.at(tip);
            let offset = (end - at).normalized() * 12.0;
            labels.add(Priority::Quantity, end, offset, text, colors().velocity);
        }
    }

    let colour = if scene.camera.hidden_by_ball(world, scene.body) {
        colors().spacecraft.gamma_multiply(0.45)
    } else {
        colors().spacecraft
    };
    scene.painter.circle_filled(at, 6.0, colour);
    labels.avoid_marker(at, 6.0);
    if layers.labels {
        let name = lang.pick("Spacecraft", "Nave");
        labels.add(
            Priority::Spacecraft,
            at,
            scene.outward(at, 14.0),
            name,
            colors().spacecraft,
        );
    }
}
