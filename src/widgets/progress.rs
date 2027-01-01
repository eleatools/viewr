//! How far something is, or that it goes on.

use super::one_line;
use crate::theme::{Bar, Overrides, Theme, mix, usable};
use egui::{Color32, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, vec2};
use std::{f32::consts::TAU, time::Duration};

/// How far something is, from 0 to 1, as a bar or a ring.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, done: f32) {
/// use viewr::Progress;
///
/// Progress::new(done).show(ui);
/// Progress::new(done).ring().text(format!("{:.0} %", done * 100.0)).show(ui);
/// // Nobody knows how long it takes:
/// Progress::endless().show(ui);
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Progress {
    /// None when it is not known.
    fraction: Option<f32>,
    width: Option<f32>,
    ring: bool,
    text: String,
    pub(super) over: Overrides,
}

component!([] Progress);

/// Shows that something is being done, as a small turning ring. The app is drawn anew for as long as it can be seen.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// ui.horizontal(|ui| {
///     viewr::Spinner::new().show(ui);
///     ui.label("Reading the folder");
/// });
/// # }
/// ```
///
/// A [`Button`](crate::Button) shows one by itself while it is `busy`.
#[derive(Debug, Clone, Default)]
#[must_use = "nothing is drawn without `show`"]
pub struct Spinner {
    size: Option<f32>,
    pub(super) over: Overrides,
}

component!([] Spinner);

/// How far the part still to come is from the panel's colour to that of text.
const AHEAD: f32 = 0.16;
/// A smooth bar is lower than the others by this at the top and the bottom, and at most this round.
const SMOOTH_IN: f32 = 1.0;
const SMOOTH_ROUNDEST: f32 = 4.0;
/// Space between a frame and what fills it.
const FRAME_IN: f32 = 1.5;
/// The width of a block and the space between two.
const BLOCK: f32 = 7.0;
const BLOCK_GAP: f32 = 2.0;
/// How much of an endless bar or ring is filled.
const PART: f32 = 0.3;
/// The seconds an endless one takes from one end to the other and back, or around.
const SWEEP: f64 = 2.4;
const TURN: f64 = 1.1;
/// The time between two pictures of what glides, which is as slow as it can be without being seen to jump.
const GLIDE: Duration = Duration::from_millis(33);
/// The thickness of a ring, as a part of its size.
const THICKNESS: f32 = 0.11;
/// The least thickness of a ring with a frame, in lines of it.
const FRAMED: f32 = 3.0;
/// The parts of a ring of blocks, and how much of each is the space to the next.
const BLOCKS: usize = 12;
const BLOCKS_GAP: f32 = 0.3;
/// The length of the lines that a ring is made of, and the fewest there are.
const CHORD: f32 = 2.5;
const FEWEST: f32 = 12.0;
/// The size of a spinner, as a part of ordinary text.
const SPINNER: f32 = 1.25;

/// How far something that repeats every so many seconds is, from 0 to 1.
pub(super) fn phase(ui: &Ui, seconds: f64) -> f32 {
    (ui.input(|i| i.time) / seconds).fract() as f32
}

/// Has the app draw the next picture of something that moves, in its own time.
pub(super) fn moves(ui: &Ui, bar: Bar, blocks: usize, seconds: f64) {
    ui.ctx().request_repaint_after(if bar == Bar::Blocks { Duration::from_secs_f64(seconds / blocks.max(1) as f64) } else { GLIDE });
}

impl Progress {
    /// Progress at this fraction. One outside 0 to 1 is drawn at the nearest end.
    pub fn new(fraction: f32) -> Self {
        Self { fraction: Some(if fraction.is_nan() { 0.0 } else { fraction.clamp(0.0, 1.0) }), ..Self::endless() }
    }
    /// Progress of something that takes nobody knows how long. The app is drawn anew for as long as it can be seen.
    pub fn endless() -> Self {
        Self { fraction: None, width: None, ring: false, text: String::new(), over: Overrides::default() }
    }

    /// Draws a ring in place of a bar.
    pub fn ring(mut self) -> Self {
        self.ring = true;
        self
    }
    /// The text in the middle of a ring. A bar has no room for one.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
    /// The width in points. Without it, a bar takes the width there is and a ring that of the theme.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the progress.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { fraction, width, ring: round, text, over } = self;
        over.show(ui, |ui, t| {
            let height = t.size(|s| s.progress);
            let size = if round {
                Vec2::splat(width.unwrap_or_else(|| t.size(|s| s.ring)).max(1.0))
            } else {
                vec2(width.unwrap_or_else(|| ui.available_width()).max(height), height)
            };
            let (rect, r) = ui.allocate_exact_size(size, Sense::hover());
            r.widget_info(|| {
                let said = fraction.map_or_else(|| text.clone(), |f| format!("{:.0} %", f * 100.0));
                WidgetInfo::labeled(Role::ProgressIndicator, ui.is_enabled(), said)
            });
            if !ui.is_rect_visible(rect) {
                return r;
            }
            if round {
                ring(ui, t, rect, fraction, t.palette.accent);
                if !text.is_empty() {
                    let text = one_line(ui, text, t.text_font(), t.palette.text, rect.width() * (1.0 - 3.0 * THICKNESS));
                    ui.painter().galley(rect.center() - text.size() / 2.0, text, t.palette.text);
                }
            } else {
                bar(ui, t, rect, fraction);
            }
            r
        })
    }
}

impl Spinner {
    /// A spinner as high as a line of text.
    pub fn new() -> Self {
        Self::default()
    }
    /// The size in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = usable(size);
        self
    }

    /// Draws the spinner.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { size, over } = self;
        over.show(ui, |ui, t| {
            let size = size.unwrap_or_else(|| Self::beside_text(t)).max(1.0);
            let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            r.widget_info(|| WidgetInfo::new(Role::ProgressIndicator));
            if ui.is_rect_visible(rect) {
                ring(ui, t, rect, None, t.palette.accent);
            }
            r
        })
    }

    pub(super) fn beside_text(t: &Theme) -> f32 {
        (t.text_size * SPINNER).round()
    }
}

/// The part of the way that is filled: up to the fraction, or a piece that moves along.
fn bar(ui: &Ui, t: &Theme, rect: Rect, fraction: Option<f32>) {
    let (on, off, painter) = (t.palette.accent, mix(t.palette.panel, t.palette.text, AHEAD), ui.painter());
    let blocks = |inner: f32| (inner / t.scaled(BLOCK + BLOCK_GAP)).floor().max(1.0);
    let (from, to) = fraction.map_or_else(
        || {
            moves(ui, t.style.bar, 2 * blocks(rect.width()) as usize, SWEEP);
            // There and back.
            let from = (1.0 - (2.0 * phase(ui, SWEEP) - 1.0).abs()) * (1.0 - PART);
            (from, from + PART)
        },
        |fraction| (0.0, fraction),
    );
    let part = |inner: Rect| Rect::from_x_y_ranges(egui::lerp(inner.x_range(), from)..=egui::lerp(inner.x_range(), to), inner.y_range());
    match t.style.bar {
        Bar::Smooth => {
            let (bar, round) = (rect.shrink2(vec2(0.0, t.scaled(SMOOTH_IN))), t.style.corner.min(t.scaled(SMOOTH_ROUNDEST)));
            painter.rect_filled(bar, round, off);
            if to > from {
                painter.rect_filled(part(bar), round, on);
            }
        }
        Bar::Framed => {
            let line = t.border();
            painter.add(t.surface(rect, t.style.corner, Color32::TRANSPARENT, Stroke::new(line, on)));
            let inner = rect.shrink(line + t.scaled(FRAME_IN));
            if to > from && inner.is_positive() {
                painter.add(t.surface(part(inner), t.style.corner, on, Stroke::NONE));
            }
        }
        Bar::Blocks => {
            let (count, gap) = (blocks(rect.width()), t.scaled(BLOCK_GAP));
            let step = (rect.width() + gap) / count;
            let (first, last) = ((from * count).round() as usize, (to * count).round() as usize);
            for i in 0..count as usize {
                let block = Rect::from_min_size(rect.min + vec2(i as f32 * step, 0.0), vec2(step - gap, rect.height()));
                painter.rect_filled(block, 0.0, if (first..last).contains(&i) { on } else { off });
            }
        }
    }
}

/// A ring, filled from the top on, or with a piece that goes around.
pub(super) fn ring(ui: &Ui, t: &Theme, rect: Rect, fraction: Option<f32>, on: Color32) {
    let size = rect.width().min(rect.height());
    let (c, thick, painter) = (rect.center(), size * THICKNESS, ui.painter());
    let (radius, off) = ((size - thick) / 2.0, on.gamma_multiply(AHEAD));
    let turn = if fraction.is_none() {
        moves(ui, t.style.bar, BLOCKS, TURN);
        phase(ui, TURN)
    } else {
        0.0
    };
    match t.style.bar {
        Bar::Blocks => {
            let (first, filled) = match fraction {
                Some(fraction) => (0, (fraction * BLOCKS as f32).round() as usize),
                None => ((turn * BLOCKS as f32) as usize, (PART * BLOCKS as f32).round() as usize),
            };
            for i in 0..BLOCKS {
                let color = if (i + BLOCKS - first % BLOCKS) % BLOCKS < filled { on } else { off };
                let from = (i as f32 + BLOCKS_GAP / 2.0) / BLOCKS as f32;
                arc(painter, c, radius, from, (1.0 - BLOCKS_GAP) / BLOCKS as f32, Stroke::new(thick, color));
            }
        }
        kind => {
            let line = Stroke::new(t.border(), on);
            // A small one has no room inside its frame.
            if kind == Bar::Framed && thick > FRAMED * line.width {
                arc(painter, c, size / 2.0 - line.width / 2.0, 0.0, 1.0, line);
                arc(painter, c, radius - thick / 2.0, 0.0, 1.0, line);
            } else {
                arc(painter, c, radius, 0.0, 1.0, Stroke::new(thick, off));
            }
            arc(painter, c, radius, turn, fraction.unwrap_or(PART), Stroke::new(thick, on));
        }
    }
}

/// A part of a circle, both its start and its length in turns, from the top on.
fn arc(painter: &Painter, c: Pos2, radius: f32, from: f32, length: f32, line: Stroke) {
    if length <= 0.0 {
        return;
    }
    let steps = (radius * TAU * length / CHORD).max(FEWEST * length).ceil().max(1.0) as usize;
    let at = |i: usize| {
        let (sin, cos) = ((from + length * i as f32 / steps as f32) * TAU).sin_cos();
        c + radius * vec2(sin, -cos)
    };
    // Closed when it is whole, or there would be a gap where it starts.
    painter.add(if length >= 1.0 {
        Shape::closed_line((0..steps).map(at).collect(), line)
    } else {
        Shape::line((0..=steps).map(at).collect::<Vec<Pos2>>(), line)
    });
}
