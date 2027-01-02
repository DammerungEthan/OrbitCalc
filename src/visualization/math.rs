//! Draws the formulas of the lessons: display ones laid out in two dimensions,
//! inline ones as text with raised and lowered parts.

use eframe::egui::text::{CCursor, LayoutJob, TextFormat};
use eframe::egui::{
    self, Align, Color32, FontId, Galley, Painter, Pos2, Sense, Shape, Stroke, Vec2,
};
use orbitcalc::models::formula::{Accent, Math};

/// Size of a display formula, points.
const SIZE: f32 = 17.0;

enum Piece {
    Text(std::sync::Arc<Galley>),
    Line(Vec<Vec2>),
    Dot,
}

/// A laid-out part: positions count from its left end, on the baseline, with
/// `y` growing downwards.
struct Boxed {
    width: f32,
    ascent: f32,
    descent: f32,
    pieces: Vec<(Vec2, Piece)>,
}

impl Boxed {
    fn empty(width: f32) -> Self {
        Self {
            width,
            ascent: 0.0,
            descent: 0.0,
            pieces: Vec::new(),
        }
    }

    /// Adds `other` with its baseline origin at `at`.
    fn put(&mut self, other: Boxed, at: Vec2) {
        self.ascent = self.ascent.max(other.ascent - at.y);
        self.descent = self.descent.max(other.descent + at.y);
        self.width = self.width.max(at.x + other.width);
        for (offset, piece) in other.pieces {
            self.pieces.push((offset + at, piece));
        }
    }

    fn push(&mut self, other: Boxed) {
        let x = self.width;
        self.put(other, Vec2::new(x, 0.0));
    }

    fn line(&mut self, points: &[[f32; 2]]) {
        let points = points.iter().map(|&[x, y]| Vec2::new(x, y)).collect();
        self.pieces.push((Vec2::ZERO, Piece::Line(points)));
    }
}

fn glyphs(painter: &Painter, text: &str, size: f32, italic: bool) -> Boxed {
    let mut format = TextFormat::simple(FontId::proportional(size), Color32::PLACEHOLDER);
    format.italics = italic;
    let galley = painter.layout_job(LayoutJob::single_section(text.to_owned(), format));
    let height = galley.size().y;
    // Where the baseline falls in a line of the default font.
    let ascent = 0.78 * height;
    let mut found = Boxed::empty(galley.size().x);
    found.ascent = ascent;
    found.descent = height - ascent;
    found
        .pieces
        .push((Vec2::new(0.0, -ascent), Piece::Text(galley)));
    found
}

fn layout(painter: &Painter, math: &Math, size: f32) -> Boxed {
    // Fraction bars and signs sit this far above the baseline.
    let axis = 0.3 * size;
    let small = (0.72 * size).max(9.0);
    match math {
        Math::Row(items) => {
            let mut row = Boxed::empty(0.0);
            for item in items {
                row.push(layout(painter, item, size));
            }
            row
        }
        Math::Symbol { text, italic } => {
            let name = text.chars().count() > 1 && text.chars().all(char::is_alphabetic);
            let mut found = glyphs(painter, text, size, *italic);
            // Names such as ln stand a little apart from what follows.
            if name {
                found.width += 0.15 * size;
            }
            found
        }
        Math::Operator(sign) => {
            let mut row = Boxed::empty(0.25 * size);
            row.push(glyphs(painter, sign, size, false));
            row.width += 0.25 * size;
            row
        }
        Math::Space => Boxed::empty(size),
        Math::Fraction(top, bottom) => {
            let top = layout(painter, top, size);
            let bottom = layout(painter, bottom, size);
            let width = top.width.max(bottom.width) + 0.3 * size;
            let mut found = Boxed::empty(width);
            let up = -axis - top.descent - 2.0;
            let down = -axis + bottom.ascent + 2.0;
            let (x_top, x_bottom) = ((width - top.width) / 2.0, (width - bottom.width) / 2.0);
            found.put(top, Vec2::new(x_top, up));
            found.put(bottom, Vec2::new(x_bottom, down));
            found.line(&[[0.05 * size, -axis], [width - 0.05 * size, -axis]]);
            found.width = width + 0.1 * size;
            found
        }
        Math::Root(inside) => {
            let inside = layout(painter, inside, size);
            let sign = 0.6 * size;
            let top = -inside.ascent - 2.0;
            let bottom = inside.descent;
            let width = sign + inside.width + 2.0;
            let mut found = Boxed::empty(width);
            found.put(inside, Vec2::new(sign, 0.0));
            found.line(&[
                [0.0, -axis],
                [0.2 * size, -axis],
                [0.35 * size, bottom],
                [0.55 * size, top],
                [width, top],
            ]);
            found.ascent = found.ascent.max(-top + 1.0);
            found
        }
        Math::Scripts { base, sub, sup } => {
            let big = matches!(**base, Math::Big(_));
            let mut found = layout(painter, base, size);
            let x = found.width;
            let (ascent, descent) = (found.ascent, found.descent);
            if let Some(sup) = sup {
                let sup = layout(painter, sup, small);
                let y = if big {
                    -ascent + 0.6 * sup.ascent
                } else {
                    -0.45 * size
                };
                found.put(sup, Vec2::new(x, y));
            }
            if let Some(sub) = sub {
                let sub = layout(painter, sub, small);
                let y = if big { descent } else { 0.22 * size };
                found.put(sub, Vec2::new(x, y));
            }
            found.width += 0.05 * size;
            found
        }
        Math::Accent(accent, base) => {
            let mut found = layout(painter, base, size);
            let (middle, top) = (found.width / 2.0, -found.ascent + 0.12 * size);
            match accent {
                Accent::Vector => {
                    let end = found.width;
                    found.line(&[[1.0, top], [end, top]]);
                    found.line(&[[end - 3.0, top - 3.0], [end, top], [end - 3.0, top + 3.0]]);
                }
                Accent::Dot => found
                    .pieces
                    .push((Vec2::new(middle + 1.0, top), Piece::Dot)),
                Accent::Hat => found.line(&[
                    [middle - 3.0, top + 1.0],
                    [middle, top - 3.0],
                    [middle + 3.0, top + 1.0],
                ]),
            }
            found.ascent += 0.15 * size;
            found
        }
        Math::Big(sign) => glyphs(painter, &sign.to_string(), 1.7 * size, false),
    }
}

/// A formula on a line of its own.
pub fn display(ui: &mut egui::Ui, math: &Math) {
    let boxed = layout(ui.painter(), math, SIZE);
    let size = Vec2::new(boxed.width + 24.0, boxed.ascent + boxed.descent + 8.0);
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let origin: Pos2 = response.rect.left_top() + Vec2::new(16.0, boxed.ascent + 4.0);
    let color = ui.visuals().strong_text_color();
    for (offset, piece) in boxed.pieces {
        match piece {
            Piece::Text(galley) => {
                painter.galley(origin + offset, galley, color);
            }
            Piece::Line(points) => {
                let points = points.into_iter().map(|p| origin + offset + p).collect();
                painter.add(Shape::line(points, Stroke::new(1.2, color)));
            }
            Piece::Dot => {
                painter.circle_filled(origin + offset, 1.5, color);
            }
        }
    }
}

/// A mark to draw over a character of an inline formula: the font has no
/// combining accents.
pub struct Mark {
    /// Index of the character in the text of the job.
    at: usize,
    accent: Accent,
}

/// Adds an inline formula to a line of text. The marks go on with [`marks`].
pub fn inline(job: &mut LayoutJob, math: &Math, size: f32, color: Color32, found: &mut Vec<Mark>) {
    append(job, math, size, Align::BOTTOM, color, found);
}

/// Draws the accents over a laid-out text whose top left corner is `at`.
pub fn marks(painter: &Painter, at: Pos2, galley: &Galley, list: &[Mark], color: Color32) {
    for mark in list {
        let from = galley.pos_from_cursor(CCursor::new(mark.at));
        let to = galley.pos_from_cursor(CCursor::new(mark.at + 1));
        let top = at.y + from.top() + 2.0;
        let (left, right) = (at.x + from.left(), at.x + to.left());
        let middle = 0.5 * (left + right);
        let stroke = Stroke::new(1.0, color);
        match mark.accent {
            Accent::Dot => {
                painter.circle_filled(Pos2::new(middle, top + 1.0), 1.3, color);
            }
            Accent::Vector => {
                let tip = Pos2::new(right, top);
                painter.line_segment([Pos2::new(left, top), tip], stroke);
                painter.line_segment([tip + Vec2::new(-3.0, -2.0), tip], stroke);
                painter.line_segment([tip + Vec2::new(-3.0, 2.0), tip], stroke);
            }
            Accent::Hat => {
                let peak = Pos2::new(middle, top - 1.0);
                painter.line_segment([peak + Vec2::new(-3.0, 3.0), peak], stroke);
                painter.line_segment([peak + Vec2::new(3.0, 3.0), peak], stroke);
            }
        }
    }
}

fn append(
    job: &mut LayoutJob,
    math: &Math,
    size: f32,
    level: Align,
    color: Color32,
    found: &mut Vec<Mark>,
) {
    let text = |job: &mut LayoutJob, text: &str, italic: bool| {
        let mut format = TextFormat::simple(FontId::proportional(size), color);
        format.italics = italic;
        format.valign = level;
        job.append(text, 0.0, format);
    };
    match math {
        Math::Row(items) => {
            for item in items {
                append(job, item, size, level, color, found);
            }
        }
        Math::Symbol { text: t, italic } => {
            text(job, t, *italic);
            // Names such as ln stand a little apart from what follows.
            if t.chars().count() > 1 && t.chars().all(char::is_alphabetic) {
                text(job, "\u{2009}", false);
            }
        }
        Math::Operator(sign) => text(job, &format!(" {sign} "), false),
        Math::Space => text(job, " ", false),
        Math::Fraction(top, bottom) => {
            for (k, part) in [top, bottom].into_iter().enumerate() {
                if k == 1 {
                    text(job, "/", false);
                }
                let grouped = matches!(&**part, Math::Row(items) if items.len() > 1);
                if grouped {
                    text(job, "(", false);
                }
                append(job, part, size, level, color, found);
                if grouped {
                    text(job, ")", false);
                }
            }
        }
        Math::Root(inside) => {
            text(job, "√(", false);
            append(job, inside, size, level, color, found);
            text(job, ")", false);
        }
        Math::Scripts { base, sub, sup } => {
            append(job, base, size, level, color, found);
            let small = 0.72 * size;
            if let Some(sub) = sub {
                append(job, sub, small, Align::BOTTOM, color, found);
            }
            if let Some(sup) = sup {
                append(job, sup, small, Align::TOP, color, found);
            }
        }
        Math::Accent(accent, base) => {
            found.push(Mark {
                at: job.text.chars().count(),
                accent: *accent,
            });
            append(job, base, size, level, color, found);
        }
        Math::Big(sign) => text(job, &sign.to_string(), false),
    }
}
