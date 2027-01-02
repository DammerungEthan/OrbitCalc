//! Draws one solved orbit in its own plane (perifocal frame): the focus with the
//! central body is the origin and periapsis points right.

use super::palette::colors;
use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Solution, compare};
use orbitcalc::physics::anomalies::{eccentric_from_true, hyperbolic_from_true};
use orbitcalc::physics::orbital_period::time_from_periapsis;
use orbitcalc::physics::representations::equal_times;
use orbitcalc::physics::{ConicKind, OrbitShape, orbital_velocity};

use super::Future;
use super::annotations::{Labels, Priority, arrow_head, cross, diamond, scale_bar};
use super::camera::{Bounds, Camera};
use super::curve::{sample, trace};
use crate::ui::widgets::{format_duration, format_number};

/// Length of the velocity arrow at the present speed, points. Dragging its tip
/// scales the speed by the same ratio.
pub const VELOCITY_ARROW: f32 = 100.0;

/// Smallest drawn radius of the central body, points.
const MIN_BODY_RADIUS: f64 = 4.0;

/// Equal-time sectors drawn. Even, so that periapsis is a boundary and no
/// sector reaches half a turn: each one is then a convex polygon.
const SECTORS: u32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Layers {
    pub reference: bool,
    pub labels: bool,
    pub radius_vector: bool,
    pub velocity: bool,
    /// 3D only: reference plane and axes.
    pub plane: bool,
    /// 3D only: arcs of the angular elements.
    pub angles: bool,
    /// 2D only: areas swept in equal times.
    pub areas: bool,
}

impl Default for Layers {
    fn default() -> Self {
        Self {
            reference: true,
            labels: true,
            radius_vector: true,
            velocity: true,
            plane: true,
            angles: true,
            areas: false,
        }
    }
}

/// Curve parameter of the spacecraft.
pub fn spacecraft_parameter(shape: OrbitShape, nu: f64) -> f64 {
    let e = shape.eccentricity();
    if e < 1.0 {
        eccentric_from_true(nu, e)
    } else if e == 1.0 {
        (nu / 2.0).tan()
    } else {
        hyperbolic_from_true(nu, e)
    }
}

/// The pinned orbit as it looks in the plane of `solution`: curve parameter to
/// `[x, y]`, exact, and foreshortened if the planes differ.
fn ghost_curve(solution: &Solution, ghost: &Solution) -> impl Fn(f64) -> [f64; 2] {
    let view = solution.elements.orientation();
    let frame = ghost.elements.orientation();
    let shape = ghost.shape();
    move |u| view.project(frame.to_reference(shape.point_at_parameter(u)))
}

/// What a fitted view must contain.
pub fn bounds(solution: &Solution, ghost: Option<&Solution>) -> Bounds {
    let shape = solution.shape();
    let mut bounds = Bounds::around([0.0, 0.0]);
    if shape.eccentricity() < 1.0 {
        // The ends of both axes.
        let quarter = std::f64::consts::FRAC_PI_2;
        for u in [0.0, quarter, 2.0 * quarter, 3.0 * quarter] {
            bounds.include(shape.point_at_parameter(u));
        }
    } else {
        // Open orbits are framed around periapsis and the spacecraft.
        let reach = (5.0 * shape.periapsis()).max(1.3 * solution.radius);
        let u = shape.parameter_at_radius(reach);
        for u in [-u, 0.0, u] {
            bounds.include(shape.point_at_parameter(u));
        }
    }
    if let Some(radius) = solution.body_radius {
        bounds.include([-radius, -radius]);
        bounds.include([radius, radius]);
    }
    if let Some(ghost) = ghost {
        let shape = ghost.shape();
        let reach = (5.0 * shape.periapsis()).max(1.3 * ghost.radius);
        let limit = shape.parameter_at_radius(reach);
        let point = ghost_curve(solution, ghost);
        for k in -16..=16 {
            bounds.include(point(limit * f64::from(k) / 16.0));
        }
    }
    bounds
}

/// What the picture is, and what to keep in mind about a pinned orbit in it.
fn caption_text(lang: Lang, solution: &Solution, ghost: Option<&Solution>) -> String {
    let Some(ghost) = ghost else {
        return lang
            .pick(
                "Orbital plane (i, Ω, ω do not change this view)",
                "Plano orbital (i, Ω, ω no cambian esta vista)",
            )
            .into();
    };
    let tilt = compare(ghost, solution).plane_angle.to_degrees();
    let mut text = if tilt > 1e-4 {
        let tilt = format!("{tilt:.1}");
        lang.fill(
            "Orbital plane; pinned orbit tilted {tilt}°, seen in projection",
            "Plano orbital; la fijada está inclinada {tilt}° y se ve proyectada",
            &[("tilt", &tilt.to_string())],
        )
    } else {
        lang.pick(
            "Orbital plane, shared with the pinned orbit",
            "Plano orbital, el mismo que el de la fijada",
        )
        .into()
    };
    if ghost.body_name != solution.body_name {
        let body = lang.term(ghost.body_name);
        text.push_str(&lang.fill(
            " (around {body})",
            " (alrededor de: {body})",
            &[("body", body)],
        ));
    }
    text
}

/// What is drawn besides the orbit itself.
#[derive(Default)]
pub struct Others<'a> {
    pub ghost: Option<&'a Solution>,
    pub future: Option<&'a Future>,
    pub aim: Option<Aim<'a>>,
    /// Replaces the caption while the orbit is being changed by hand.
    pub caption: Option<&'a str>,
}

/// A launch being aimed: the arrow under the pointer and what it leads to.
pub struct Aim<'a> {
    /// Screen vector from the spacecraft to the tip of the arrow.
    pub arrow: Vec2,
    pub result: Option<&'a Solution>,
}

/// Screen positions of the spacecraft and of the tip of its velocity arrow.
pub fn velocity_handle(solution: &Solution, camera: Camera, canvas: Rect) -> Option<(Pos2, Pos2)> {
    let shape = solution.shape();
    let nu = solution.elements.true_anomaly();
    let [vx, vy] = orbital_velocity::velocity_perifocal(solution.mu, shape, nu).ok()?;
    let at = camera.to_screen(
        shape.point_at_parameter(spacecraft_parameter(shape, nu)),
        canvas,
    );
    // True direction; fixed length, the magnitude is in the label.
    let direction = Vec2::new(vx as f32, -vy as f32).normalized();
    Some((at, at + direction * VELOCITY_ARROW))
}

struct Scene<'a> {
    painter: &'a Painter,
    canvas: Rect,
    camera: Camera,
    shape: OrbitShape,
    lang: Lang,
    /// Distance from the focus beyond which nothing is on screen.
    reach: f64,
}

impl Scene<'_> {
    fn at(&self, world: [f64; 2]) -> Pos2 {
        self.camera.to_screen(world, self.canvas)
    }

    fn line(&self, labels: &mut Labels, from: [f64; 2], to: [f64; 2]) {
        let ends = [self.at(from), self.at(to)];
        labels.avoid_line(&ends);
        self.painter.extend(Shape::dashed_line(
            &ends,
            Stroke::new(1.0, colors().reference),
            6.0,
            4.0,
        ));
    }
}

pub fn draw(
    painter: &Painter,
    canvas: Rect,
    camera: Camera,
    lang: Lang,
    solution: &Solution,
    others: &Others<'_>,
    mut layers: Layers,
) {
    let Others {
        ghost,
        future,
        aim,
        caption,
    } = others;
    let (ghost, aim) = (*ghost, aim.as_ref());
    // The aimed arrow takes the place of the present one, and the sectors would
    // bury the preview.
    if aim.is_some() {
        layers.velocity = false;
        layers.areas = false;
    }
    let far = [
        canvas.left_top(),
        canvas.right_top(),
        canvas.left_bottom(),
        canvas.right_bottom(),
    ]
    .into_iter()
    .map(|corner| {
        let [x, y] = camera.to_world(corner, canvas);
        x.hypot(y)
    })
    .fold(0.0, f64::max);
    let scene = Scene {
        painter,
        canvas,
        camera,
        shape: solution.shape(),
        lang,
        reach: far.max(solution.radius) * 1.1,
    };

    let mut labels = Labels::default();
    // The caption in the corner.
    let caption = painter.text(
        canvas.left_top() + Vec2::new(10.0, 8.0),
        Align2::LEFT_TOP,
        caption.map_or_else(|| caption_text(lang, solution, ghost), str::to_owned),
        FontId::proportional(12.0),
        colors().caption,
    );
    labels.reserve(caption);
    // Under everything else, so the fill does not tint the rest.
    if layers.areas {
        swept_areas(&scene, &mut labels, solution);
    }
    // The body goes first: drawn to scale it would hide the reference lines.
    central_body(&scene, &mut labels, solution, layers.labels);
    if layers.reference {
        reference_lines(&scene, &mut labels, layers.labels);
    }
    if let Some(ghost) = ghost {
        pinned_orbit(&scene, &mut labels, solution, ghost, layers.labels);
    }
    orbit_curve(&scene, &mut labels, solution);
    apsides(&scene, &mut labels, layers.labels);
    if let Some(aim) = aim {
        if let Some(result) = aim.result {
            aimed_orbit(&scene, &mut labels, solution, result);
        }
        if let Some((at, _)) = velocity_handle(solution, camera, canvas) {
            let tip = at + aim.arrow;
            labels.avoid_line(&[at, tip]);
            painter.line_segment([at, tip], Stroke::new(2.0, colors().velocity));
            arrow_head(painter, tip, aim.arrow.normalized(), 9.0, colors().velocity);
        }
    }
    // Under the spacecraft, which it may sit on.
    if let Some(future) = future {
        let shape = scene.shape;
        let u = spacecraft_parameter(shape, future.true_anomaly);
        let at = scene.at(shape.point_at_parameter(u));
        future_mark(painter, &mut labels, at, &future.label);
    }
    spacecraft(&scene, &mut labels, solution, layers);
    scale_bar(painter, &mut labels, canvas, camera.scale(), colors().text);
    labels.draw(painter);
}

/// A hollow ring: where the spacecraft will be.
pub fn future_mark(painter: &Painter, labels: &mut Labels, at: Pos2, label: &str) {
    painter.circle_stroke(at, 7.0, Stroke::new(2.0, colors().spacecraft));
    labels.avoid_marker(at, 8.0);
    labels.add(
        Priority::Apsis,
        at,
        Vec2::new(10.0, 12.0),
        label,
        colors().spacecraft,
    );
}

/// Kepler's second law: sectors of equal time, brighter where the spacecraft is.
fn swept_areas(scene: &Scene<'_>, labels_out: &mut Labels, solution: &Solution) {
    let shape = scene.shape;
    let Ok(parts) = equal_times(solution.mu, shape, SECTORS) else {
        return;
    };
    let closed = shape.eccentricity() < 1.0;
    // The sector holding the spacecraft; open orbits can be beyond all of them.
    let current = time_from_periapsis(solution.mu, shape, solution.elements.true_anomaly())
        .ok()
        .map(|time| {
            let since = time - parts.start;
            let sectors = f64::from(SECTORS);
            let since = if closed {
                since.rem_euclid(parts.step * sectors)
            } else {
                since
            };
            (since / parts.step).floor()
        });
    let focus = scene.at([0.0, 0.0]);
    for (k, pair) in (0..SECTORS).zip(parts.anomalies.windows(2)) {
        let from = spacecraft_parameter(shape, pair[0]);
        let mut to = spacecraft_parameter(shape, pair[1]);
        if closed && to <= from {
            to += std::f64::consts::TAU;
        }
        let mut points = vec![focus];
        points.extend(trace(shape, from, to, scene.camera, scene.canvas));
        let alpha = match k {
            k if current == Some(f64::from(k)) => 100,
            k if k % 2 == 0 => 45,
            _ => 20,
        };
        let [r, g, b, _] = colors().orbit.to_array();
        let fill = Color32::from_rgba_unmultiplied(r, g, b, alpha);
        scene.painter.add(Shape::convex_polygon(
            points,
            fill,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(r, g, b, 90)),
        ));
    }
    let lang = scene.lang;
    let text = format!(
        "{} Δt = {}, {} = {} km²",
        lang.pick("Equal times:", "Tiempos iguales:"),
        format_duration(parts.step),
        lang.pick("each area", "cada área"),
        format_number(parts.area / 1e6),
    );
    let line = scene.painter.text(
        scene.canvas.left_top() + Vec2::new(10.0, 26.0),
        Align2::LEFT_TOP,
        text,
        FontId::proportional(12.0),
        colors().text,
    );
    labels_out.reserve(line);
}

fn central_body(scene: &Scene<'_>, labels_out: &mut Labels, solution: &Solution, labels: bool) {
    let focus = scene.at([0.0, 0.0]);
    let true_radius = solution.body_radius.unwrap_or(0.0) * scene.camera.scale();
    let enlarged = true_radius < MIN_BODY_RADIUS;
    if enlarged {
        scene
            .painter
            .circle_filled(focus, MIN_BODY_RADIUS as f32, colors().body);
    } else if let Some(radius) = solution.body_radius {
        // A circle of the body's radius, sampled like any other conic so that
        // it stays round at high zoom.
        if let Ok(circle) = OrbitShape::from_periapsis(radius, 0.0) {
            let pi = std::f64::consts::PI;
            let mut points = trace(circle, -pi, pi, scene.camera, scene.canvas);
            points.pop();
            scene
                .painter
                .add(Shape::convex_polygon(points, colors().body, Stroke::NONE));
        }
    }
    cross(scene.painter, focus, 3.0, colors().strong);
    if labels {
        let lang = scene.lang;
        let mut text = format!(
            "{} ({})",
            lang.term(solution.body_name),
            lang.pick("focus", "foco")
        );
        if solution.body_radius.is_none() {
            text.push_str(lang.pick(", size unknown", ", tamaño desconocido"));
        } else if enlarged {
            text.push_str(lang.pick(", marker not to scale", ", marca fuera de escala"));
        }
        labels_out.add(
            Priority::Body,
            focus,
            Vec2::new(0.0, 12.0),
            text,
            colors().text,
        );
    }
}

fn pinned_orbit(
    scene: &Scene<'_>,
    labels_out: &mut Labels,
    solution: &Solution,
    ghost: &Solution,
    labels: bool,
) {
    let shape = ghost.shape();
    let limit = shape.parameter_at_radius(scene.reach);
    let point = ghost_curve(solution, ghost);
    let points: Vec<Pos2> = sample(
        |u| scene.at(point(u)),
        -limit,
        limit,
        scene.canvas,
        f32::INFINITY,
    )
    .into_iter()
    .map(|(_, position)| position)
    .collect();
    labels_out.avoid_line(&points);
    scene.painter.extend(Shape::dashed_line(
        &points,
        Stroke::new(1.5, colors().ghost),
        8.0,
        5.0,
    ));
    // Its periapsis, to tell how it is turned.
    let at = scene.at(point(0.0));
    diamond(scene.painter, at, 4.0, colors().ghost);
    labels_out.avoid_marker(at, 4.0);
    if labels {
        let name = scene.lang.pick("pinned", "fijada");
        labels_out.add(
            Priority::Quantity,
            at,
            Vec2::new(-8.0, 12.0),
            name,
            colors().ghost,
        );
    }
}

/// The orbit a launch would give, in the plane of the present one.
fn aimed_orbit(scene: &Scene<'_>, labels: &mut Labels, solution: &Solution, result: &Solution) {
    let limit = result.shape().parameter_at_radius(scene.reach);
    let point = ghost_curve(solution, result);
    let points = sample(
        |u| scene.at(point(u)),
        -limit,
        limit,
        scene.canvas,
        f32::INFINITY,
    );
    let points: Vec<Pos2> = points.into_iter().map(|(_, position)| position).collect();
    labels.avoid_line(&points);
    scene
        .painter
        .add(Shape::line(points, Stroke::new(2.0, colors().velocity)));
}

fn orbit_curve(scene: &Scene<'_>, labels: &mut Labels, solution: &Solution) {
    let shape = scene.shape;
    let u = shape.parameter_at_radius(scene.reach);
    let points = trace(shape, -u, u, scene.camera, scene.canvas);
    labels.avoid_line(&points);
    scene
        .painter
        .add(Shape::line(points, Stroke::new(2.0, colors().orbit)));

    // Arrow heads showing the direction of motion.
    let places = if shape.eccentricity() < 1.0 {
        [1.1, 2.6, -1.9]
    } else {
        let near = shape.parameter_at_radius(2.5 * shape.periapsis());
        [-near, 0.5 * near, near]
    };
    let nu = solution.elements.true_anomaly();
    let craft = scene.at(shape.point_at_parameter(spacecraft_parameter(shape, nu)));
    for u in places {
        let here = scene.at(shape.point_at_parameter(u));
        // An arrow head here would be confused with the spacecraft.
        if here.distance(craft) < 30.0 {
            continue;
        }
        let ahead = scene.at(shape.point_at_parameter(u + 1e-4));
        arrow_head(scene.painter, here, ahead - here, 11.0, colors().orbit);
    }
}

fn reference_lines(scene: &Scene<'_>, labels_out: &mut Labels, labels: bool) {
    let shape = scene.shape;
    let e = shape.eccentricity();
    let periapsis = [shape.periapsis(), 0.0];

    // Line of apsides (major axis).
    match shape.apoapsis() {
        Some(apoapsis) => scene.line(labels_out, [-apoapsis, 0.0], periapsis),
        None => scene.line(labels_out, [-scene.reach, 0.0], periapsis),
    }

    let (Some(a), Some(b)) = (shape.semi_major_axis(), shape.semi_minor_axis()) else {
        return;
    };
    // Geometric centre, distinct from the focus unless the orbit is circular.
    let centre = [-a * e, 0.0];
    let middle = scene.at(centre);
    cross(scene.painter, middle, 6.0, colors().reference);
    labels_out.avoid_marker(middle, 6.0);
    if labels {
        // Keep clear of the periapsis label, on the other side for hyperbolas.
        let offset = if e < 1.0 {
            Vec2::new(-6.0, -8.0)
        } else {
            Vec2::new(8.0, 10.0)
        };
        labels_out.add(
            Priority::Reference,
            middle,
            offset,
            scene.lang.pick("centre", "centro"),
            colors().reference,
        );
    }

    if e < 1.0 {
        scene.line(labels_out, [centre[0], -b], [centre[0], b]);
        if e > 0.0 {
            let empty = scene.at([-2.0 * a * e, 0.0]);
            scene
                .painter
                .circle_stroke(empty, 3.0, Stroke::new(1.0, colors().reference));
            if labels {
                labels_out.add(
                    Priority::Reference,
                    empty,
                    Vec2::new(0.0, 12.0),
                    scene.lang.pick("empty focus", "foco vacío"),
                    colors().reference,
                );
            }
        }
        // Only when the orbit is large enough on screen to keep them apart.
        if labels && a * scene.camera.scale() > 150.0 {
            let along_b = scene.at([centre[0], 0.5 * b]);
            labels_out.add(
                Priority::Quantity,
                along_b,
                Vec2::new(6.0, 0.0),
                "b",
                colors().text,
            );
            let along_a = scene.at([centre[0] - 0.65 * a, 0.0]);
            labels_out.add(
                Priority::Quantity,
                along_a,
                Vec2::new(0.0, -8.0),
                "a",
                colors().text,
            );
        }
    } else {
        // Asymptotes of the hyperbola.
        let (sin, cos) = (-1.0 / e).acos().sin_cos();
        let length = 2.0 * (scene.reach + centre[0]);
        for side in [1.0, -1.0] {
            let end = [centre[0] + length * cos, side * length * sin];
            scene.line(labels_out, centre, end);
        }
    }
}

fn apsides(scene: &Scene<'_>, labels_out: &mut Labels, labels: bool) {
    let shape = scene.shape;
    if shape.kind() == ConicKind::Circular {
        // A circle has no apsides; only mark where ν is measured from.
        let at = scene.at([shape.periapsis(), 0.0]);
        diamond(scene.painter, at, 4.0, colors().reference);
        if labels {
            labels_out.add(
                Priority::Apsis,
                at,
                Vec2::new(10.0, 0.0),
                "ν = 0",
                colors().reference,
            );
        }
        return;
    }
    let mut mark = |world: [f64; 2], name: &str, distance: f64, side: f32| {
        let at = scene.at(world);
        diamond(scene.painter, at, 5.0, colors().apsis);
        labels_out.avoid_marker(at, 5.0);
        if labels {
            let text = format!("{name}\n{} km", format_number(distance / 1e3));
            labels_out.add(
                Priority::Apsis,
                at,
                Vec2::new(10.0 * side, -10.0),
                text,
                colors().apsis,
            );
        }
    };
    mark(
        [shape.periapsis(), 0.0],
        "Periapsis",
        shape.periapsis(),
        1.0,
    );
    if let Some(apoapsis) = shape.apoapsis() {
        mark([-apoapsis, 0.0], "Apoapsis", apoapsis, -1.0);
    }
}

fn spacecraft(scene: &Scene<'_>, labels_out: &mut Labels, solution: &Solution, layers: Layers) {
    let shape = scene.shape;
    let nu = solution.elements.true_anomaly();
    let focus = scene.at([0.0, 0.0]);
    let position = shape.point_at_parameter(spacecraft_parameter(shape, nu));
    let at = scene.at(position);
    // Screen direction away from the focus.
    let outward = (at - focus).normalized();

    labels_out.avoid_marker(at, 6.0);
    if layers.radius_vector {
        labels_out.avoid_line(&[focus, at]);
        scene
            .painter
            .line_segment([focus, at], Stroke::new(1.5, colors().spacecraft));
        if layers.labels && focus.distance(at) > 90.0 {
            let half = focus + (at - focus) * 0.5;
            labels_out.add(
                Priority::Quantity,
                half,
                outward.rot90() * -10.0,
                "r",
                colors().spacecraft,
            );
        }
    }

    if layers.reference {
        // Arc of the true anomaly, from periapsis to the spacecraft.
        let sweep = if shape.eccentricity() < 1.0 {
            nu.rem_euclid(std::f64::consts::TAU)
        } else {
            nu
        };
        let points: Vec<Pos2> = (0..=48)
            .map(|i| {
                let angle = (sweep * f64::from(i) / 48.0) as f32;
                focus + 32.0 * Vec2::new(angle.cos(), -angle.sin())
            })
            .collect();
        labels_out.avoid_line(&points);
        scene
            .painter
            .add(Shape::line(points, Stroke::new(1.0, colors().text)));
        if layers.labels {
            let half = (sweep / 2.0) as f32;
            let direction = Vec2::new(half.cos(), -half.sin());
            labels_out.add(
                Priority::Quantity,
                focus + 32.0 * direction,
                9.0 * direction,
                "ν",
                colors().text,
            );
        }
    }

    if layers.velocity
        && let Some((_, tip)) = velocity_handle(solution, scene.camera, scene.canvas)
    {
        let direction = (tip - at).normalized();
        scene
            .painter
            .line_segment([at, tip], Stroke::new(2.0, colors().velocity));
        arrow_head(scene.painter, tip, direction, 9.0, colors().velocity);
        labels_out.avoid_line(&[at, tip]);
        labels_out.avoid_marker(tip, 6.0);
        if layers.labels {
            let text = format!("v = {} km/s", format_number(solution.speed / 1e3));
            labels_out.add(
                Priority::Quantity,
                tip,
                direction * 12.0,
                text,
                colors().velocity,
            );
        }
    }

    scene.painter.circle_filled(at, 6.0, colors().spacecraft);
    if layers.labels {
        labels_out.add(
            Priority::Spacecraft,
            at,
            outward * 14.0,
            scene.lang.pick("Spacecraft", "Nave"),
            colors().spacecraft,
        );
    }
}
