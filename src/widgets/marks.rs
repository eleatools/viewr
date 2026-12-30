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

/// Two sheets, one behind the other: the corners of the front one and the line of what shows of the other, in parts of their square.
const SHEET: [Vec2; 2] = [vec2(0.34, 0.34), vec2(0.96, 0.96)];
const BEHIND: [Vec2; 5] = [vec2(0.14, 0.66), vec2(0.04, 0.66), vec2(0.04, 0.04), vec2(0.66, 0.04), vec2(0.66, 0.14)];
const SHEET_CORNER: f32 = 0.1;
const SHEET_LINE: f32 = 0.09;

/// The line in a box that is half ticked, as parts of the box.
const HALF: f32 = 0.26;

/// Half the length of the lines of a plus.
const PLUS: f32 = 4.0;
/// An eye: half its width, how high its lids are, its pupil, and in how many steps a lid is drawn.
const EYE: Vec2 = vec2(6.5, 4.5);
const PUPIL: f32 = 1.9;
const LID: usize = 10;

/// Half the width of a cross, and the width of its lines.
const CROSS: f32 = 3.5;
const CROSS_LINE: f32 = 1.3;

/// Half the size of the marks on the buttons of a window, the width of their lines, and how far apart the two windows of
/// “restore” are.
const WINDOW: f32 = 4.5;
const WINDOW_LINE: f32 = 1.2;
const WINDOW_BEHIND: f32 = 2.5;

/// Status symbols are laid out on a square with sides this long. The lengths and places below are on it, from its middle.
const SYMBOL: f32 = 16.0;
const SYMBOL_LINE: f32 = 1.6;
const SYMBOL_RING: f32 = 7.0;
const SYMBOL_DOT: f32 = 1.1;

/// An arrow that points along `to`, which is one long.
pub(super) fn arrow(t: &Theme, c: Pos2, to: Vec2, color: Color32) -> Shape {
    let side = to.rot90() * t.scaled(ARROW.x);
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

/// The mark of something that copies, or a tick once it did, in this square.
pub(super) fn copy(rect: Rect, done: bool, color: Color32) -> Shape {
    let (at, line) = (|at: Vec2| rect.min + at * rect.size(), Stroke::new(rect.width() * SHEET_LINE, color));
    if done {
        return Shape::line(BOXED_TICK.map(at).to_vec(), line);
    }
    let front = Rect::from_min_max(at(SHEET[0]), at(SHEET[1]));
    let front = Shape::rect_stroke(front, rect.width() * SHEET_CORNER, line, egui::StrokeKind::Middle);
    Shape::Vec(vec![front, Shape::line(BEHIND.map(at).to_vec(), line)])
}

/// The mark in a box of which only a part is ticked.
pub(super) fn half_tick(t: &Theme, rect: Rect, color: Color32) -> Shape {
    let (c, x) = (rect.center(), rect.width() * HALF);
    Shape::line_segment([c - vec2(x, 0.0), c + vec2(x, 0.0)], Stroke::new(t.scaled(THICK), color))
}

/// A plus, or a minus.
pub(super) fn plus(t: &Theme, c: Pos2, minus: bool, color: Color32) -> Shape {
    let (r, line) = (t.scaled(PLUS), Stroke::new(t.scaled(ARROW_LINE), color));
    let level = Shape::line_segment([c - vec2(r, 0.0), c + vec2(r, 0.0)], line);
    if minus { level } else { Shape::Vec(vec![level, Shape::line_segment([c - vec2(0.0, r), c + vec2(0.0, r)], line)]) }
}

/// An eye, crossed out while it sees nothing.
pub(super) fn eye(t: &Theme, c: Pos2, open: bool, color: Color32) -> Shape {
    let (size, line) = (EYE * t.scaled(1.0), Stroke::new(t.scaled(CROSS_LINE), color));
    let lid = |up: f32| {
        let at = |i: usize| {
            let x = i as f32 / LID as f32 * 2.0 - 1.0;
            c + vec2(x, up * (1.0 - x * x)) * size
        };
        Shape::line((0..=LID).map(at).collect(), line)
    };
    let mut parts = vec![lid(1.0), lid(-1.0), Shape::circle_filled(c, t.scaled(PUPIL), color)];
    if !open {
        parts.push(Shape::line_segment([c + vec2(-size.x, size.y), c + vec2(size.x, -size.y)], line));
    }
    Shape::Vec(parts)
}

/// The mark of something that can be sent away.
pub(super) fn cross(t: &Theme, c: Pos2, color: Color32) -> Shape {
    crossed(c, t.scaled(CROSS), Stroke::new(t.scaled(CROSS_LINE), color))
}

fn crossed(c: Pos2, r: f32, line: Stroke) -> Shape {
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

/// What the buttons of a window show.
#[derive(Clone, Copy)]
pub(super) enum WindowMark {
    Minimize,
    Maximize,
    Restore,
    Close,
}

pub(super) fn window_mark(t: &Theme, c: Pos2, mark: WindowMark, color: Color32) -> Shape {
    let (r, line) = (t.scaled(WINDOW), Stroke::new(t.scaled(WINDOW_LINE), color));
    match mark {
        WindowMark::Minimize => Shape::line_segment([c - vec2(r, 0.0), c + vec2(r, 0.0)], line),
        WindowMark::Maximize => Shape::closed_line([(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| c + vec2(x, y)).to_vec(), line),
        WindowMark::Restore => {
            let d = t.scaled(WINDOW_BEHIND);
            let front = [(-r, d - r), (r - d, d - r), (r - d, r), (-r, r)];
            let behind = [(d - r, d - r), (d - r, -r), (r, -r), (r, r - d), (r - d, r - d)];
            let place = |(x, y)| c + vec2(x, y);
            Shape::Vec(vec![Shape::closed_line(front.map(place).to_vec(), line), Shape::line(behind.map(place).to_vec(), line)])
        }
        WindowMark::Close => crossed(c, r, line),
    }
}

/// The width of the mark of a file or a folder, the space it takes before text, and the width of its lines.
#[cfg(feature = "file-picker")]
pub(super) const MARK_SIZE: f32 = 14.0;
#[cfg(feature = "file-picker")]
pub(super) const MARK_ROOM: f32 = 22.0;
#[cfg(feature = "file-picker")]
const MARK_LINE: f32 = 1.2;
/// How strongly a folder is filled.
#[cfg(feature = "file-picker")]
const FOLDER: f32 = 0.35;

#[cfg(feature = "file-picker")]
pub(super) fn folder(t: &Theme, c: Pos2, color: Color32) -> Shape {
    let points = [(-6.5, -5.0), (-1.5, -5.0), (0.0, -3.0), (6.5, -3.0), (6.5, 5.0), (-6.5, 5.0)];
    let at = |(x, y)| c + vec2(x, y) * t.scaled(1.0);
    // Filled in two parts, as a shape with a corner that turns inwards cannot be filled as one.
    let body = Rect::from_min_max(at((-6.5, -3.0)), at((6.5, 5.0)));
    let tab = Rect::from_min_max(at((-6.5, -5.0)), at((-1.0, -3.0)));
    let fill = color.gamma_multiply(FOLDER);
    let line = Shape::closed_line(points.map(at).to_vec(), Stroke::new(t.scaled(MARK_LINE), color));
    Shape::Vec(vec![Shape::rect_filled(body, 0.0, fill), Shape::rect_filled(tab, 0.0, fill), line])
}

#[cfg(feature = "file-picker")]
pub(super) fn file(t: &Theme, c: Pos2, color: Color32) -> Shape {
    let at = |(x, y)| c + vec2(x, y) * t.scaled(1.0);
    let line = Stroke::new(t.scaled(MARK_LINE), color);
    let page = [(-4.5, -6.5), (1.5, -6.5), (4.5, -3.5), (4.5, 6.5), (-4.5, 6.5)];
    let fold = [(1.5, -6.5), (1.5, -3.5), (4.5, -3.5)];
    Shape::Vec(vec![Shape::closed_line(page.map(at).to_vec(), line), Shape::line(fold.map(at).to_vec(), line)])
}
