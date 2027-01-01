//! Draws the orbit in the reference frame, showing what `i`, `Ω` and `ω` do.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::Solution;
use orbitcalc::physics::{ConicKind, Orientation, orbital_velocity};

use super::annotations::{Labels, Priority, arrow_head, diamond, scale_bar};
use super::camera3d::Camera3;
use super::curve::sample;
use super::orbit_renderer::{
    APSIS, BODY, Layers, ORBIT, REFERENCE, SPACECRAFT, TEXT, VELOCITY, spacecraft_parameter,
};
use crate::ui::widgets::format_number;

const PLANE: Color32 = Color32::from_gray(75);
const ANGLE: Color32 = Color32::from_rgb(200, 160, 255);
/// Longest segment, so that hidden parts start and end close to the truth.
const MAX_SEGMENT: f32 = 5.0;
/// Opacity of what lies behind the central body.
const HIDDEN: f32 = 0.22;
/// Opacity of the orbit below the reference plane.
const BELOW: f32 = 0.55;

type Vector = [f64; 3];

fn scaled(v: Vector, k: f64) -> Vector {
    v.map(|x| x * k)
}

/// `a·cos t + b·sin t` for perpendicular unit vectors: a point of a circle.
fn turned(a: Vector, b: Vector, t: f64) -> Vector {
    let (s, c) = t.sin_cos();
    std::array::from_fn(|i| a[i] * c + b[i] * s)
}

const X: Vector = [1.0, 0.0, 0.0];
const Y: Vector = [0.0, 1.0, 0.0];
const Z: Vector = [0.0, 0.0, 1.0];
const ORIGIN: Vector = [0.0, 0.0, 0.0];

/// Radius of the sphere around the focus that a fitted view must contain.
pub fn framing_radius(solution: &Solution) -> f64 {
    let shape = solution.shape();
    let orbit = shape
        .apoapsis()
        .unwrap_or_else(|| (5.0 * shape.periapsis()).max(1.3 * solution.radius));
    orbit.max(solution.body_radius.unwrap_or(0.0))
}

struct Scene<'a> {
    painter: &'a Painter,
    canvas: Rect,
    camera: Camera3,
    /// Central body radius, m (0 when unknown).
    body: f64,
    /// Length in metres of one screen point.
    point: f64,
}

impl Scene<'_> {
    fn at(&self, world: Vector) -> Pos2 {
        self.camera.to_screen(world, self.canvas)
    }

    /// Draws a curve, fading what the body hides and, if `shade_below`, what is
    /// under the reference plane.
    fn curve(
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

    fn line(&self, points: Vec<Pos2>, stroke: Stroke, opacity: Option<f32>) {
        let colour = stroke.color.gamma_multiply(opacity.unwrap_or(1.0));
        self.painter
            .add(Shape::line(points, Stroke::new(stroke.width, colour)));
    }

    fn segment(&self, from: Vector, to: Vector, stroke: Stroke) {
        let world = |t: f64| std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
        self.curve(world, 0.0, 1.0, stroke, false);
    }

    fn arrow(&self, from: Vector, to: Vector, stroke: Stroke) {
        self.segment(from, to, stroke);
        let (tail, tip) = (self.at(from), self.at(to));
        arrow_head(self.painter, tip, tip - tail, 9.0, stroke.color);
    }

    /// Offset pointing away from the focus on screen, for a label at `at`.
    fn outward(&self, at: Pos2, distance: f32) -> Vec2 {
        let direction = (at - self.at(ORIGIN)).normalized();
        if direction == Vec2::ZERO {
            Vec2::new(distance, -distance)
        } else {
            direction * distance
        }
    }
}

pub fn draw(
    painter: &Painter,
    canvas: Rect,
    camera: Camera3,
    lang: Lang,
    solution: &Solution,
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
        Color32::from_gray(140),
    );
    labels.reserve(caption);

    let frame = solution.elements.orientation();
    let size = framing_radius(solution) * 1.1;
    if layers.plane {
        reference_plane(&scene, &mut labels, lang, layers, size);
    }
    central_body(&scene, &mut labels, lang, solution, layers.labels);
    if layers.plane {
        axes(&scene, &mut labels, layers, size);
    }
    orbit(&scene, solution, &frame);
    if layers.reference {
        orbit_references(&scene, &mut labels, lang, solution, &frame, layers.labels);
    }
    if layers.angles {
        angles(&scene, &mut labels, solution, &frame, layers.labels);
    }
    spacecraft(&scene, &mut labels, lang, solution, &frame, layers);
    scale_bar(painter, &mut labels, canvas, camera.scale(), TEXT);
    labels.draw(painter);
}

/// Rings and spokes of the `XY` plane.
fn reference_plane(scene: &Scene<'_>, labels: &mut Labels, lang: Lang, layers: Layers, size: f64) {
    let stroke = Stroke::new(1.0, PLANE);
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
            REFERENCE,
        );
    }
}

fn axes(scene: &Scene<'_>, labels: &mut Labels, layers: Layers, size: f64) {
    for (axis, name) in [(X, "X"), (Y, "Y"), (Z, "Z")] {
        let end = scaled(axis, size);
        scene.arrow(ORIGIN, end, Stroke::new(1.0, REFERENCE));
        if layers.labels {
            let at = scene.at(end);
            labels.add(Priority::Apsis, at, scene.outward(at, 10.0), name, TEXT);
        }
    }
}

/// An orthographic sphere is a disc; its equator and two meridians give depth.
fn central_body(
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
        .add(Shape::convex_polygon(points, BODY, Stroke::NONE));
    if !enlarged {
        let stroke = Stroke::new(1.0, Color32::from_rgb(150, 185, 230));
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
        labels.add(Priority::Body, centre, Vec2::new(0.0, 12.0), text, TEXT);
    }
}

/// Largest curve parameter to draw.
fn parameter_limit(scene: &Scene<'_>, solution: &Solution) -> f64 {
    let far = f64::from(scene.canvas.width() + scene.canvas.height()) * scene.point;
    solution.shape().parameter_at_radius(
        (framing_radius(solution) * 1.5)
            .max(far)
            .max(solution.radius),
    )
}

fn orbit(scene: &Scene<'_>, solution: &Solution, frame: &Orientation) {
    let shape = solution.shape();
    let world = |u| frame.to_reference(shape.point_at_parameter(u));

    // A faint fill makes the tilt of a closed orbit readable.
    if shape.eccentricity() < 1.0 {
        let points: Vec<Pos2> = (0..180)
            .map(|k| scene.at(world(TAU * f64::from(k) / 180.0)))
            .collect();
        scene.painter.add(Shape::convex_polygon(
            points,
            ORBIT.gamma_multiply(0.07),
            Stroke::NONE,
        ));
    }

    let limit = parameter_limit(scene, solution);
    scene.curve(world, -limit, limit, Stroke::new(2.0, ORBIT), true);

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
            arrow_head(scene.painter, here, ahead - here, 11.0, ORBIT);
        }
    }
}

/// Line of apsides, line of nodes and the points on them.
fn orbit_references(
    scene: &Scene<'_>,
    labels: &mut Labels,
    lang: Lang,
    solution: &Solution,
    frame: &Orientation,
    show_labels: bool,
) {
    let shape = solution.shape();
    let stroke = Stroke::new(1.0, REFERENCE);
    let p = shape.semi_latus_rectum();

    let mut mark = |at: Vector, text: String, colour: Color32, priority: Priority| {
        let screen = scene.at(at);
        let shown = if scene.camera.hidden_by_ball(at, scene.body) {
            colour.gamma_multiply(HIDDEN)
        } else {
            colour
        };
        diamond(scene.painter, screen, 5.0, shown);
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
            periapsis,
            format!("Periapsis\n{}", km(shape.periapsis())),
            APSIS,
            Priority::Apsis,
        );
        if let Some(apoapsis) = far {
            mark(
                other,
                format!("Apoapsis\n{}", km(apoapsis)),
                APSIS,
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
        scene.segment(
            scaled(frame.node, -reach(descending)),
            scaled(frame.node, reach(ascending)),
            Stroke::new(1.0, ANGLE),
        );
        if let Some(r) = ascending {
            let text = lang.pick("ascending node", "nodo ascendente").to_owned();
            mark(scaled(frame.node, r), text, ANGLE, Priority::Quantity);
        }
        if let Some(r) = descending {
            let text = lang.pick("descending node", "nodo descendente").to_owned();
            mark(scaled(frame.node, -r), text, ANGLE, Priority::Reference);
        }
    }
}

/// Arcs for `Ω`, `i`, `ω` and `ν`, each in the plane where it is measured.
fn angles(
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
        scene.curve(world, 0.0, sweep, Stroke::new(1.5, colour), false);
        let end = scene.at(world(sweep));
        let before = scene.at(world(sweep * 0.9));
        arrow_head(scene.painter, end, end - before, 7.0, colour);
        if show_labels {
            let at = scene.at(world(sweep / 2.0));
            labels.add(Priority::Quantity, at, scene.outward(at, 9.0), name, colour);
        }
    };
    arc(X, Y, raan, clear(58.0, 16.0), "Ω", ANGLE);
    arc(node, past_node, argp, clear(74.0, 30.0), "ω", ANGLE);
    arc(Z, lean, i, clear(66.0, 24.0), "i", ANGLE);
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
        TEXT,
    );

    // The orbit normal, which `i` tilts away from Z.
    let tip = scaled(normal, clear(95.0, 52.0));
    scene.arrow(ORIGIN, tip, Stroke::new(1.5, ANGLE));
    if show_labels {
        let at = scene.at(tip);
        labels.add(Priority::Quantity, at, scene.outward(at, 9.0), "h", ANGLE);
    }
}

fn spacecraft(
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
        scene.segment(ORIGIN, world, Stroke::new(1.5, SPACECRAFT));
    }
    if layers.velocity
        && let Ok(v) = orbital_velocity::velocity_perifocal(solution.mu, shape, nu)
    {
        // Same fixed length in space, so it foreshortens with the view.
        let direction = frame.to_reference(v);
        let length = 60.0 * scene.point / v[0].hypot(v[1]);
        let tip: Vector = std::array::from_fn(|i| world[i] + direction[i] * length);
        scene.arrow(world, tip, Stroke::new(2.0, VELOCITY));
        if layers.labels {
            let text = format!("v = {} km/s", format_number(solution.speed / 1e3));
            let end = scene.at(tip);
            let offset = (end - at).normalized() * 12.0;
            labels.add(Priority::Quantity, end, offset, text, VELOCITY);
        }
    }

    let colour = if scene.camera.hidden_by_ball(world, scene.body) {
        SPACECRAFT.gamma_multiply(0.45)
    } else {
        SPACECRAFT
    };
    scene.painter.circle_filled(at, 6.0, colour);
    if layers.labels {
        let name = lang.pick("Spacecraft", "Nave");
        labels.add(
            Priority::Spacecraft,
            at,
            scene.outward(at, 14.0),
            name,
            SPACECRAFT,
        );
    }
}
