//! Markers, arrows, labels and the scale bar.

use eframe::egui::{Align, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use crate::ui::widgets::format_number;

/// Which label wins when two would overlap: earlier variants are placed first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Spacecraft,
    Apsis,
    Body,
    Quantity,
    Reference,
}

struct Label {
    priority: Priority,
    at: Pos2,
    offset: Vec2,
    text: String,
    color: Color32,
}

/// Labels are collected while drawing and placed last, so that they sit on top
/// and do not cover each other.
#[derive(Default)]
pub struct Labels {
    pending: Vec<Label>,
    taken: Vec<Rect>,
}

impl Labels {
    /// Keeps labels out of an area already in use.
    pub fn reserve(&mut self, area: Rect) {
        self.taken.push(area);
    }

    pub fn add(
        &mut self,
        priority: Priority,
        at: Pos2,
        offset: Vec2,
        text: impl Into<String>,
        color: Color32,
    ) {
        self.pending.push(Label {
            priority,
            at,
            offset,
            text: text.into(),
            color,
        });
    }

    /// Draws the labels. One with no free place around its point is left out.
    pub fn draw(mut self, painter: &Painter) {
        self.pending.sort_by_key(|label| label.priority);
        let canvas = painter.clip_rect().shrink(3.0);
        for label in self.pending {
            let galley =
                painter.layout_no_wrap(label.text, FontId::proportional(12.5), label.color);
            if let Some(rect) = place(label.at, label.offset, galley.size(), canvas, &self.taken) {
                self.taken.push(rect);
                painter.galley(rect.min, galley, label.color);
            }
        }
    }
}

/// First free rectangle for a label of `size`: at `offset` from `at`, else
/// mirrored around the point, else one line further away.
fn place(at: Pos2, offset: Vec2, size: Vec2, canvas: Rect, taken: &[Rect]) -> Option<Rect> {
    let mirrors = [
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(-1.0, -1.0),
    ];
    let line = Vec2::new(0.0, size.y);
    [Vec2::ZERO, line, -line]
        .into_iter()
        .flat_map(|shift| mirrors.map(|mirror| offset * mirror + shift))
        .find_map(|offset| {
            let side = |v: f32| {
                if v > 4.0 {
                    Align::Min
                } else if v < -4.0 {
                    Align::Max
                } else {
                    Align::Center
                }
            };
            let anchor = Align2([side(offset.x), side(offset.y)]);
            let mut rect = anchor.anchor_size(at + offset, size);
            // Keep the label of a point that is on the canvas fully readable.
            if canvas.contains(at) {
                let dx = (canvas.left() - rect.left()).max(0.0)
                    + (canvas.right() - rect.right()).min(0.0);
                let dy = (canvas.top() - rect.top()).max(0.0)
                    + (canvas.bottom() - rect.bottom()).min(0.0);
                rect = rect.translate(Vec2::new(dx, dy));
            }
            (!taken.iter().any(|other| other.intersects(rect))).then_some(rect)
        })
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
pub fn scale_bar(
    painter: &Painter,
    labels: &mut Labels,
    canvas: Rect,
    points_per_metre: f64,
    color: Color32,
) {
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
    painter.text(
        middle - Vec2::new(0.0, 7.0),
        Align2::CENTER_BOTTOM,
        text,
        FontId::proportional(12.5),
        color,
    );
    labels.reserve(Rect::from_min_max(
        start - Vec2::new(0.0, 24.0),
        end + Vec2::new(0.0, 6.0),
    ));
}

fn trim(number: &str) -> &str {
    if number.contains('.') && !number.contains('e') {
        number.trim_end_matches('0').trim_end_matches('.')
    } else {
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::new(60.0, 14.0);

    fn canvas() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))
    }

    #[test]
    fn second_label_at_a_point_moves_out_of_the_way() {
        let at = Pos2::new(200.0, 150.0);
        let offset = Vec2::new(8.0, -8.0);
        let first = place(at, offset, SIZE, canvas(), &[]).unwrap();
        let second = place(at, offset, SIZE, canvas(), &[first]).unwrap();
        assert!(!first.intersects(second));
    }

    #[test]
    fn label_stays_on_the_canvas_or_is_dropped() {
        let edge = Pos2::new(398.0, 2.0);
        let rect = place(edge, Vec2::new(8.0, -8.0), SIZE, canvas(), &[]).unwrap();
        assert!(canvas().contains_rect(rect));
        assert_eq!(place(edge, Vec2::ZERO, SIZE, canvas(), &[canvas()]), None);
    }
}
