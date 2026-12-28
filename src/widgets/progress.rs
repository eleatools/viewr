//! How far something is.

use crate::theme::{Bar, Overrides, mix};
use egui::{Color32, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

/// How far something is, from 0 to 1.
#[derive(Debug, Clone)]
pub struct Progress {
    fraction: f32,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!([] Progress);

impl Progress {
    /// Progress at this fraction. One outside 0 to 1 is drawn at the nearest end.
    pub fn new(fraction: f32) -> Self {
        Self { fraction: if fraction.is_nan() { 0.0 } else { fraction.clamp(0.0, 1.0) }, width: None, over: Overrides::default() }
    }

    /// The width in points. Without it, the progress takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Draws the progress.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { fraction, width, over } = self;
        over.show(ui, |ui, t| {
            let width = width.unwrap_or_else(|| ui.available_width()).max(10.0);
            let (rect, r) = ui.allocate_exact_size(vec2(width, 10.0), Sense::hover());
            r.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, ui.is_enabled(), format!("{:.0} %", fraction * 100.0)));
            let (on, off, painter) = (t.palette.accent, mix(t.palette.panel, t.palette.text, 0.16), ui.painter());
            match t.style.bar {
                Bar::Smooth => {
                    let (bar, round) = (rect.shrink2(vec2(0.0, 1.0)), t.style.corner.min(4.0));
                    painter.rect_filled(bar, round, off);
                    if fraction > 0.0 {
                        painter.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * fraction, bar.height())), round, on);
                    }
                }
                Bar::Framed => {
                    let line = t.style.border.max(1.0);
                    painter.add(t.surface(rect, t.style.corner, Color32::TRANSPARENT, Stroke::new(line, on)));
                    let inner = rect.shrink(line + 1.5);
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
                    let (block, gap) = (7.0, 2.0);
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
