//! A value picked along a line.

use crate::theme::{Overrides, THICK, mix, usable};
use egui::{EventFilter, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo, emath::Numeric, pos2, vec2};
use std::ops::RangeInclusive;

/// A value picked along a line, by dragging, clicking, or with the left and right arrow keys.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, volume: &mut f32) {
/// viewr::Slider::new(volume, 0.0..=1.0).step(0.05).show(ui);
/// # }
/// ```
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Slider<'a, N> {
    value: &'a mut N,
    range: RangeInclusive<N>,
    step: Option<f64>,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(['a, N: Numeric] Slider<'a, N>);

/// The handle where corners are square, as a part of the round one.
const NARROW: Vec2 = vec2(0.625, 1.125);
/// Half the height of the line, and how far the part ahead of the handle is from the panel's colour to that of text.
const TRACK: f32 = 2.0;
const AHEAD: f32 = 0.2;
/// How far the handle moves to the accent under the pointer.
const LIT: f32 = 0.5;
/// How many presses of a key go from one end to the other without steps.
const PRESSES: f64 = 100.0;

/// The value nearest to `v` that is in the range and on a step.
fn settle(v: f64, low: f64, high: f64, step: Option<f64>) -> f64 {
    let v = match step {
        Some(step) => low + ((v - low) / step).round() * step,
        None => v,
    };
    v.clamp(low, high)
}

impl<'a, N: Numeric> Slider<'a, N> {
    /// A slider for this value, from the start to the end of `range`.
    pub fn new(value: &'a mut N, range: RangeInclusive<N>) -> Self {
        Self { value, range, step: None, width: None, over: Overrides::default() }
    }
    /// Allows only values this far apart, counted from the start of the range. Whole numbers are kept whole without it.
    pub fn step(mut self, step: f64) -> Self {
        self.step = (step.is_finite() && step > 0.0).then_some(step);
        self
    }
    /// The width in points. Without it, the slider takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the slider. The response is `changed` when the value was moved. A value outside the range is drawn at the nearest end
    /// and left as it is until then.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, range, step, width, over } = self;
        let step = step.or(N::INTEGRAL.then_some(1.0));
        let (low, high) = (range.start().to_f64(), range.end().to_f64());
        let sound = low.is_finite() && high.is_finite() && low < high;
        over.show(ui, |ui, t| {
            let grip = t.size(|s| s.handle);
            let width = width.unwrap_or_else(|| ui.available_width()).max(2.0 * grip);
            let (rect, mut r) = ui.allocate_exact_size(vec2(width, t.control_height()), Sense::click_and_drag());
            let (left, length) = (rect.left() + grip / 2.0, width - grip);
            let before = value.to_f64();
            let mut now = before;
            if sound {
                if let Some(at) = r.interact_pointer_pos() {
                    let part = f64::from(((at.x - left) / length).clamp(0.0, 1.0));
                    now = settle(low + part * (high - low), low, high, step);
                }
                if r.has_focus() {
                    let keys = EventFilter { horizontal_arrows: true, ..Default::default() };
                    ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keys));
                    let count = |key| ui.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key)) as f64;
                    let moves = count(Key::ArrowRight) - count(Key::ArrowLeft);
                    if moves != 0.0 {
                        let from = if now.is_finite() { now } else { low };
                        now = settle(from + moves * step.unwrap_or((high - low) / PRESSES), low, high, step);
                    }
                }
            }
            if now != before && sound && now.is_finite() {
                *value = N::from_f64(now);
                r.mark_changed();
            }
            r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), value.to_f64(), ""));

            if ui.is_rect_visible(rect) {
                let part = if sound && now.is_finite() { ((now - low) / (high - low)).clamp(0.0, 1.0) as f32 } else { 0.0 };
                let (p, y, x) = (&t.palette, rect.center().y, left + part * length);
                let half = t.scaled(TRACK);
                let round = t.style.corner.min(half);
                let track = |from: f32, to: f32| Rect::from_min_max(pos2(from, y - half), pos2(to, y + half));
                ui.painter().rect_filled(track(left, left + length), round, mix(p.panel, p.text, AHEAD));
                ui.painter().rect_filled(track(left, x), round, p.accent);
                let hover = t.lit(ui, r.id, r.hovered() || r.dragged());
                // A narrow handle where corners are square, a round one where they are not.
                let size = if t.style.corner * 2.0 >= grip { Vec2::splat(grip) } else { grip * NARROW };
                let handle = Rect::from_center_size(pos2(x, y), size);
                let edge = Stroke::new(THICK, p.accent);
                ui.painter().add(t.surface(handle, t.style.corner, mix(p.panel, p.accent, LIT * hover), edge));
                if r.has_focus() {
                    t.focus_ring(ui.painter(), handle);
                }
            }
            r
        })
    }
}

#[cfg(test)]
mod tests {
    use super::settle;

    #[test]
    fn values_settle_on_steps_within_the_range() {
        assert_eq!(settle(0.33, 0.0, 1.0, Some(0.25)), 0.25);
        assert_eq!(settle(9.0, 1.0, 8.0, Some(3.0)), 8.0, "the end is reached though no step falls on it");
        assert_eq!(settle(0.33, 0.0, 1.0, None), 0.33);
    }
}
