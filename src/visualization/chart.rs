//! Small drawings of the added models: the ground track, decay curves and
//! plane views. Points are given in data units.

use eframe::egui::{self, Align2, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use super::palette::colors;

/// A rectangle of the canvas that shows `x` and `y` ranges.
pub struct Chart {
    pub painter: Painter,
    plot: Rect,
    x: [f64; 2],
    y: [f64; 2],
}

impl Chart {
    /// Takes `size` from the page. With `square` units, both axes keep the same
    /// scale and the ranges grow to fill the space.
    pub fn new(ui: &mut egui::Ui, size: Vec2, x: [f64; 2], y: [f64; 2], square: bool) -> Self {
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        painter.rect_filled(response.rect, 4.0, colors().canvas);
        let plot = response.rect.shrink2(Vec2::new(44.0, 22.0));
        let (mut x, mut y) = (x, y);
        if square {
            let per_point = ((x[1] - x[0]) / f64::from(plot.width()))
                .max((y[1] - y[0]) / f64::from(plot.height()));
            let grow = |range: [f64; 2], length: f32| {
                let middle = 0.5 * (range[0] + range[1]);
                let half = 0.5 * per_point * f64::from(length);
                [middle - half, middle + half]
            };
            x = grow(x, plot.width());
            y = grow(y, plot.height());
        }
        Self {
            painter,
            plot,
            x,
            y,
        }
    }

    pub fn at(&self, [x, y]: [f64; 2]) -> Pos2 {
        let across = (x - self.x[0]) / (self.x[1] - self.x[0]);
        let up = (y - self.y[0]) / (self.y[1] - self.y[0]);
        Pos2::new(
            self.plot.left() + across as f32 * self.plot.width(),
            self.plot.bottom() - up as f32 * self.plot.height(),
        )
    }

    pub fn line(&self, points: &[[f64; 2]], stroke: Stroke) {
        let points: Vec<Pos2> = points.iter().map(|p| self.at(*p)).collect();
        self.painter
            .with_clip_rect(self.plot)
            .add(Shape::line(points, stroke));
    }

    pub fn dot(&self, point: [f64; 2], radius: f32, color: egui::Color32) {
        self.painter.circle_filled(self.at(point), radius, color);
    }

    pub fn text(&self, point: [f64; 2], align: Align2, text: impl ToString) {
        let offset = Vec2::new(
            4.0 * if align.x() == egui::Align::Max {
                -1.0
            } else {
                1.0
            },
            0.0,
        );
        self.painter.text(
            self.at(point) + offset,
            align,
            text,
            FontId::proportional(12.0),
            colors().text,
        );
    }

    /// Lines and numbers every `step_x` and `step_y`.
    pub fn grid(&self, step_x: f64, step_y: f64, label: impl Fn(f64) -> String) {
        let faint = Stroke::new(1.0, colors().faint);
        let marks = |range: [f64; 2], step: f64| {
            let first = (range[0] / step).ceil() as i64;
            let last = (range[1] / step).floor() as i64;
            (first..=last.min(first + 100)).map(move |k| k as f64 * step)
        };
        let font = FontId::proportional(11.0);
        for x in marks(self.x, step_x) {
            let (top, bottom) = (self.at([x, self.y[1]]), self.at([x, self.y[0]]));
            self.painter.line_segment([top, bottom], faint);
            self.painter.text(
                bottom + Vec2::new(0.0, 3.0),
                Align2::CENTER_TOP,
                label(x),
                font.clone(),
                colors().caption,
            );
        }
        for y in marks(self.y, step_y) {
            let (left, right) = (self.at([self.x[0], y]), self.at([self.x[1], y]));
            self.painter.line_segment([left, right], faint);
            self.painter.text(
                left - Vec2::new(4.0, 0.0),
                Align2::RIGHT_CENTER,
                label(y),
                font.clone(),
                colors().caption,
            );
        }
    }
}
