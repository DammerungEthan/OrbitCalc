//! The same orbit in velocity space and in energy, following the spacecraft.

use super::palette::colors;
use std::f64::consts::PI;

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::Solution;
use orbitcalc::physics::orbital_velocity::velocity_perifocal;
use orbitcalc::physics::representations::{effective_potential, hodograph};

use super::annotations::arrow_head;
use crate::ui::widgets::format_number;

const SAMPLES: u32 = 360;

fn text(painter: &Painter, at: Pos2, anchor: Align2, value: impl ToString, colour: Color32) {
    painter.text(at, anchor, value, FontId::proportional(12.0), colour);
}

fn title(painter: &Painter, value: &str) {
    let corner = painter.clip_rect().left_top() + Vec2::new(10.0, 6.0);
    text(painter, corner, Align2::LEFT_TOP, value, colors().text);
}

/// The tip of the velocity vector runs along a circle of radius `μ/h`.
pub fn draw_hodograph(painter: &Painter, lang: Lang, solution: &Solution) {
    title(
        painter,
        lang.pick(
            "Velocity space (hodograph)",
            "Espacio de velocidades (hodógrafo)",
        ),
    );
    let shape = solution.shape();
    let Ok(circle) = hodograph(solution.mu, shape) else {
        return;
    };
    let canvas = painter.clip_rect();
    // Room for the circle and for the origin, which open orbits leave outside.
    let low = (circle.center_y - circle.radius).min(0.0);
    let high = circle.center_y + circle.radius;
    let scale = (f64::from(canvas.height() - 60.0) / (high - low))
        .min(f64::from(canvas.width() - 20.0) / (2.0 * circle.radius));
    let middle = canvas.center() + Vec2::new(0.0, 4.0);
    let at = |[x, y]: [f64; 2]| {
        middle
            + Vec2::new(
                (x * scale) as f32,
                (-(y - 0.5 * (low + high)) * scale) as f32,
            )
    };
    let origin = at([0.0, 0.0]);
    let axis = Stroke::new(1.0, colors().faint);
    painter.hline(canvas.x_range(), origin.y, axis);
    painter.vline(origin.x, canvas.y_range(), axis);

    let round = |k: u32| {
        let t = 2.0 * PI * f64::from(k) / f64::from(SAMPLES);
        at([
            circle.radius * t.cos(),
            circle.center_y + circle.radius * t.sin(),
        ])
    };
    let whole: Vec<Pos2> = (0..=SAMPLES).map(round).collect();
    painter.add(Shape::line(whole, Stroke::new(1.0, colors().faint)));
    // The part the spacecraft can reach.
    let limit = shape.true_anomaly_limit().map_or(PI, |l| 0.999 * l);
    let reached: Vec<Pos2> = (0..=SAMPLES)
        .filter_map(|k| {
            let nu = limit * (2.0 * f64::from(k) / f64::from(SAMPLES) - 1.0);
            velocity_perifocal(solution.mu, shape, nu).ok().map(at)
        })
        .collect();
    painter.add(Shape::line(reached, Stroke::new(2.0, colors().orbit)));

    let centre = at([0.0, circle.center_y]);
    painter.circle_stroke(centre, 3.0, Stroke::new(1.0, colors().reference));
    text(
        painter,
        centre + Vec2::new(-6.0, 0.0),
        Align2::RIGHT_CENTER,
        "eμ/h",
        colors().reference,
    );
    if let Ok(v) = velocity_perifocal(solution.mu, shape, solution.elements.true_anomaly()) {
        let tip = at(v);
        painter.line_segment([origin, tip], Stroke::new(2.0, colors().velocity));
        arrow_head(painter, tip, tip - origin, 9.0, colors().velocity);
        painter.circle_filled(tip, 4.0, colors().spacecraft);
    }
    let kms = |v: f64| format!("{} km/s", format_number(v / 1e3));
    let values = format!("v = {}   μ/h = {}", kms(solution.speed), kms(circle.radius));
    let corner = canvas.left_bottom() + Vec2::new(10.0, -6.0);
    text(painter, corner, Align2::LEFT_BOTTOM, values, colors().text);
}

/// `h²/2r² − μ/r` with the energy line: the radius stays where the curve is
/// below the line.
pub fn draw_potential(painter: &Painter, lang: Lang, solution: &Solution) {
    title(
        painter,
        lang.pick("Effective potential", "Potencial efectivo"),
    );
    let shape = solution.shape();
    let (mu, h) = (solution.mu, solution.specific_angular_momentum);
    let energy = solution.specific_energy;
    let canvas = painter.clip_rect();
    let plot = Rect::from_min_max(
        canvas.min + Vec2::new(12.0, 28.0),
        canvas.max - Vec2::new(12.0, 22.0),
    );
    let periapsis = shape.periapsis();
    let far = match shape.apoapsis() {
        Some(apoapsis) => (1.3 * apoapsis).max(2.5 * shape.semi_latus_rectum()),
        None => (6.0 * periapsis).max(1.2 * solution.radius),
    };
    let near = 0.6 * periapsis;
    // The valley bottom sets the vertical scale.
    let depth = 0.5 * mu / shape.semi_latus_rectum();
    let bottom = -1.25 * depth;
    let top = energy.max(0.0) + 0.75 * depth;
    let x = |r: f64| plot.left() + (r / far) as f32 * plot.width();
    let y = |u: f64| plot.bottom() - ((u - bottom) / (top - bottom)) as f32 * plot.height();

    painter.hline(plot.x_range(), y(0.0), Stroke::new(1.0, colors().faint));
    text(
        painter,
        Pos2::new(plot.right(), y(0.0)),
        Align2::RIGHT_BOTTOM,
        "0",
        colors().reference,
    );
    let curve: Vec<Pos2> = (0..=SAMPLES)
        .filter_map(|k| {
            let r = near + (far - near) * f64::from(k) / f64::from(SAMPLES);
            let u = effective_potential(mu, h, r).ok()?;
            Some(Pos2::new(x(r), y(u)))
        })
        .collect();
    let inside = painter.with_clip_rect(plot);
    inside.add(Shape::line(curve, Stroke::new(2.0, colors().orbit)));

    painter.hline(
        plot.x_range(),
        y(energy),
        Stroke::new(1.5, colors().spacecraft),
    );
    text(
        painter,
        Pos2::new(plot.right(), y(energy)),
        Align2::RIGHT_TOP,
        "ε",
        colors().spacecraft,
    );
    let apsides = [Some((periapsis, "rp")), shape.apoapsis().map(|r| (r, "ra"))];
    for (r, name) in apsides.into_iter().flatten() {
        let ends = [Pos2::new(x(r), y(energy)), Pos2::new(x(r), plot.bottom())];
        painter.extend(Shape::dashed_line(
            &ends,
            Stroke::new(1.0, colors().apsis),
            4.0,
            4.0,
        ));
        text(painter, ends[1], Align2::CENTER_TOP, name, colors().apsis);
    }
    // The drop from the energy line to the curve is the radial kinetic energy.
    let radius = solution.radius;
    if let Ok(u) = effective_potential(mu, h, radius)
        && radius <= far
    {
        let ball = Pos2::new(x(radius), y(u));
        let level = Pos2::new(x(radius), y(energy));
        painter.line_segment([ball, level], Stroke::new(1.5, colors().velocity));
        painter.circle_filled(ball, 5.0, colors().spacecraft);
    }
    let values = format!("ε = {} MJ/kg", format_number(energy / 1e6));
    let corner = canvas.right_top() + Vec2::new(-10.0, 6.0);
    text(painter, corner, Align2::RIGHT_TOP, values, colors().text);
}
