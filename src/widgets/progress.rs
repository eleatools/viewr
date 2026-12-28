//! How far something is.

use crate::theme::{Bar, Overrides, mix, usable};
use egui::{Color32, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

/// How far something is, from 0 to 1.
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Progress {
    fraction: f32,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!([] Progress);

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

impl Progress {
    /// Progress at this fraction. One outside 0 to 1 is drawn at the nearest end.
    pub fn new(fraction: f32) -> Self {
        Self { fraction: if fraction.is_nan() { 0.0 } else { fraction.clamp(0.0, 1.0) }, width: None, over: Overrides::default() }
    }

    /// The width in points. Without it, the progress takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the progress.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { fraction, width, over } = self;
        over.show(ui, |ui, t| {
            let height = t.size(|s| s.progress);
            let width = width.unwrap_or_else(|| ui.available_width()).max(height);
            let (rect, r) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            r.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, ui.is_enabled(), format!("{:.0} %", fraction * 100.0)));
            let (on, off, painter) = (t.palette.accent, mix(t.palette.panel, t.palette.text, AHEAD), ui.painter());
            match t.style.bar {
                Bar::Smooth => {
                    let (bar, round) = (rect.shrink2(vec2(0.0, t.scaled(SMOOTH_IN))), t.style.corner.min(t.scaled(SMOOTH_ROUNDEST)));
                    painter.rect_filled(bar, round, off);
                    if fraction > 0.0 {
                        painter.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * fraction, bar.height())), round, on);
                    }
                }
                Bar::Framed => {
                    let line = t.border();
                    painter.add(t.surface(rect, t.style.corner, Color32::TRANSPARENT, Stroke::new(line, on)));
                    let inner = rect.shrink(line + t.scaled(FRAME_IN));
                    // Never shorter than it is high, or its round ends would not fit.
                    let length = (inner.width() * fraction).max(inner.height());
                    if fraction > 0.0 {
                        painter.add(t.surface(
                            Rect::from_min_size(inner.min, vec2(length, inner.height())),
                            t.style.corner,
                            on,
                            Stroke::NONE,
                        ));
                    }
                }
                Bar::Blocks => {
                    let (block, gap) = (t.scaled(BLOCK), t.scaled(BLOCK_GAP));
                    let count = ((rect.width() + gap) / (block + gap)).floor().max(1.0) as usize;
                    let lit = (fraction * count as f32).round() as usize;
                    for i in 0..count {
                        let at = pos2(rect.left() + i as f32 * (block + gap), rect.top());
                        painter.rect_filled(Rect::from_min_size(at, vec2(block, rect.height())), 0.0, if i < lit { on } else { off });
                    }
                }
            }
            r
        })
    }
}
