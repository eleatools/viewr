//! The small drawings in components, such as ticks and arrows. They are drawn rather than written, so that they need nothing of
//! the font. Their sizes are those beside text of the usual size.

use super::Status;
use crate::theme::{THICK, Theme};
use egui::{Color32, Pos2, Rect, Shape, Stroke, Vec2, vec2};

/// The width of the line of an arrow, and half its length and depth.
const ARROW_LINE: f32 = 1.5;
const ARROW: Vec2 = vec2(4.0, 2.0);
/// The space an arrow takes beside text.
pub(super) const ARROW_ROOM: f32 = 14.0;

/// A tick, from its middle.
const TICK: [Vec2; 3] = [vec2(-5.0, 0.0), vec2(-1.5, 3.5), vec2(5.0, -4.0)];
/// A tick in a box, in parts of the box.
const BOXED_TICK: [Vec2; 3] = [vec2(0.25, 0.52), vec2(0.43, 0.70), vec2(0.76, 0.32)];

/// Half the width of a cross, and the width of its lines.
const CROSS: f32 = 3.5;
const CROSS_LINE: f32 = 1.3;

/// Status symbols are laid out on a square with sides this long. The lengths and places below are on it, from its middle.
const SYMBOL: f32 = 16.0;
const SYMBOL_LINE: f32 = 1.6;
const SYMBOL_RING: f32 = 7.0;
const SYMBOL_DOT: f32 = 1.1;

/// An arrow that points along `to`, which is one long and level or upright.
pub(super) fn arrow(t: &Theme, c: Pos2, to: Vec2, color: Color32) -> Shape {
    let side = vec2(to.y.abs(), to.x.abs()) * t.scaled(ARROW.x);
    let tip = to * t.scaled(ARROW.y);
    Shape::line(vec![c - side - tip, c + tip, c + side - tip], Stroke::new(t.scaled(ARROW_LINE), color))
}

/// The mark of something that is on.
pub(super) fn tick(t: &Theme, c: Pos2, color: Color32) -> Shape {
    Shape::line(TICK.map(|at| c + at * t.scaled(1.0)).to_vec(), Stroke::new(t.scaled(THICK), color))
}

/// The same in a box that is ticked.
pub(super) fn boxed_tick(t: &Theme, rect: Rect, color: Color32) -> Shape {
    Shape::line(BOXED_TICK.map(|at| rect.min + at * rect.size()).to_vec(), Stroke::new(t.scaled(THICK), color))
}

/// The mark of something that can be sent away.
pub(super) fn cross(t: &Theme, c: Pos2, color: Color32) -> Shape {
    let (r, line) = (t.scaled(CROSS), Stroke::new(t.scaled(CROSS_LINE), color));
    let one = |to: Vec2| Shape::line_segment([c - to, c + to], line);
    Shape::Vec(vec![one(vec2(r, r)), one(vec2(r, -r))])
}

/// The symbol of a status, `size` wide.
pub(super) fn symbol(status: Status, c: Pos2, size: f32, color: Color32) -> Shape {
    let u = size / SYMBOL;
    let at = |x: f32, y: f32| c + vec2(x, y) * u;
    let line = Stroke::new(SYMBOL_LINE * u, color);
    let around = Shape::circle_stroke(c, SYMBOL_RING * u, line);
    let dot = |y: f32| Shape::circle_filled(at(0.0, y), SYMBOL_DOT * u, color);
    Shape::Vec(match status {
        Status::Info => vec![around, dot(-3.2), Shape::line_segment([at(0.0, -0.6), at(0.0, 3.8)], line)],
        Status::Ok => vec![around, Shape::line(vec![at(-3.2, 0.2), at(-0.9, 2.6), at(3.4, -2.4)], line)],
        Status::Warn => vec![
            Shape::closed_line(vec![at(0.0, -6.8), at(7.4, 6.2), at(-7.4, 6.2)], line),
            Shape::line_segment([at(0.0, -2.4), at(0.0, 1.6)], line),
            dot(3.9),
        ],
        Status::Error => vec![
            around,
            Shape::line_segment([at(-2.6, -2.6), at(2.6, 2.6)], line),
            Shape::line_segment([at(-2.6, 2.6), at(2.6, -2.6)], line),
        ],
    })
}
