//! Markers, arrows, labels and the scale bar.

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use crate::ui::widgets::format_number;

/// Text placed `offset` away from `at`, growing away from it.
pub fn label(painter: &Painter, at: Pos2, offset: Vec2, text: &str, color: Color32) {
    let anchor = Align2([
        if offset.x > 4.0 {
            eframe::egui::Align::Min
        } else if offset.x < -4.0 {
            eframe::egui::Align::Max
        } else {
            eframe::egui::Align::Center
        },
        if offset.y > 4.0 {
            eframe::egui::Align::Min
        } else if offset.y < -4.0 {
            eframe::egui::Align::Max
        } else {
            eframe::egui::Align::Center
        },
    ]);
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(12.5), color);
    let mut rect = anchor.anchor_size(at + offset, galley.size());
    // Keep the label of a point that is on the canvas fully readable.
    let canvas = painter.clip_rect().shrink(3.0);
    if canvas.contains(at) {
        let dx = (canvas.left() - rect.left()).max(0.0) + (canvas.right() - rect.right()).min(0.0);
        let dy = (canvas.top() - rect.top()).max(0.0) + (canvas.bottom() - rect.bottom()).min(0.0);
        rect = rect.translate(Vec2::new(dx, dy));
    }
    painter.galley(rect.min, galley, color);
}

pub fn diamond(painter: &Painter, at: Pos2, size: f32, color: Color32) {
    let points = vec![
        at + Vec2::new(0.0, -size),
        at + Vec2::new(size, 0.0),
        at + Vec2::new(0.0, size),
        at + Vec2::new(-size, 0.0),
    ];
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

pub fn cross(painter: &Painter, at: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    for d in [Vec2::new(size, 0.0), Vec2::new(0.0, size)] {
        painter.line_segment([at - d, at + d], stroke);
    }
}

/// Filled arrow head with its tip `size` ahead of `at` along `direction`.
pub fn arrow_head(painter: &Painter, at: Pos2, direction: Vec2, size: f32, color: Color32) {
    let forward = direction.normalized();
    if forward == Vec2::ZERO {
        return;
    }
    let side = forward.rot90() * size * 0.6;
    let back = at - forward * size * 0.5;
    let points = vec![at + forward * size, back + side, back - side];
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// A bar of round length (1, 2 or 5 × 10ⁿ km) in the lower left corner.
pub fn scale_bar(painter: &Painter, canvas: Rect, points_per_metre: f64, color: Color32) {
    let km_per_point = 1e-3 / points_per_metre;
    let target = 120.0 * km_per_point;
    if !(target.is_finite() && target > 0.0) {
        return;
    }
    let decade = 10_f64.powf(target.log10().floor());
    let length = [5.0, 2.0, 1.0]
        .into_iter()
        .map(|m| m * decade)
        .find(|&l| l <= target)
        .unwrap_or(decade);
    let width = (length / km_per_point) as f32;
    let start = canvas.left_bottom() + Vec2::new(12.0, -14.0);
    let end = start + Vec2::new(width, 0.0);
    let stroke = Stroke::new(1.5, color);
    painter.line_segment([start, end], stroke);
    for x in [start, end] {
        painter.line_segment([x - Vec2::new(0.0, 4.0), x + Vec2::new(0.0, 4.0)], stroke);
    }
    let middle = start + Vec2::new(width / 2.0, 0.0);
    let text = format!("{} km", trim(&format_number(length)));
    label(painter, middle, Vec2::new(0.0, -7.0), &text, color);
}

fn trim(number: &str) -> &str {
    if number.contains('.') && !number.contains('e') {
        number.trim_end_matches('0').trim_end_matches('.')
    } else {
        number
    }
}
