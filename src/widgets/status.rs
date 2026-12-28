//! What a message is about.

use crate::theme::Theme;
use egui::{Color32, Pos2, Shape, Stroke, pos2, vec2};

/// What a dialog or a notice is about. It sets the symbol and its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// Something to know, or a question.
    Info,
    /// Something that went well.
    Ok,
    /// Something to be careful about.
    Warn,
    /// Something that went wrong.
    Error,
}

impl Status {
    pub(super) fn color(self, t: &Theme) -> Color32 {
        let p = &t.palette;
        match self {
            Self::Info => p.accent,
            Self::Ok => p.ok,
            Self::Warn => p.warn,
            Self::Error => p.error,
        }
    }

    /// The symbol, `size` wide. It is drawn rather than written, so that it needs nothing of the font.
    pub(super) fn symbol(self, c: Pos2, size: f32, color: Color32) -> Shape {
        let u = size / 16.0;
        let at = |x: f32, y: f32| c + vec2(x, y) * u;
        let line = Stroke::new(1.6 * u, color);
        let around = Shape::circle_stroke(c, 7.0 * u, line);
        let dot = |y: f32| Shape::circle_filled(at(0.0, y), 1.1 * u, color);
        Shape::Vec(match self {
            Self::Info => vec![around, dot(-3.2), Shape::line_segment([at(0.0, -0.6), at(0.0, 3.8)], line)],
            Self::Ok => vec![around, Shape::line(vec![at(-3.2, 0.2), at(-0.9, 2.6), at(3.4, -2.4)], line)],
            Self::Warn => vec![
                Shape::closed_line(vec![at(0.0, -6.8), at(7.4, 6.2), at(-7.4, 6.2)], line),
                Shape::line_segment([at(0.0, -2.4), at(0.0, 1.6)], line),
                dot(3.9),
            ],
            Self::Error => vec![
                around,
                Shape::line_segment([at(-2.6, -2.6), at(2.6, 2.6)], line),
                Shape::line_segment([at(-2.6, 2.6), at(2.6, -2.6)], line),
            ],
        })
    }
}

/// The mark of something that can be sent away.
pub(super) fn cross(c: Pos2, color: Color32) -> Shape {
    let (r, line) = (3.5, Stroke::new(1.3, color));
    let one = Shape::line_segment([c - vec2(r, r), c + vec2(r, r)], line);
    Shape::Vec(vec![one, Shape::line_segment([pos2(c.x - r, c.y + r), pos2(c.x + r, c.y - r)], line)])
}
