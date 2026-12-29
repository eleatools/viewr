//! A value picked along a line.

use super::form_field::told_by_field;
use crate::theme::{Overrides, THICK, Theme, mix, usable};
use egui::{EventFilter, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo, emath::Numeric, pos2, vec2};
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
    name: String,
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
/// The digits that are said of a step after its first, such as the 5 of 0.25, and the most after the point that are rounded.
const STEP_DIGITS: f64 = 2.0;
const MOST_DIGITS: f64 = 12.0;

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
        Self { value, range, step: None, width: None, name: String::new(), over: Overrides::default() }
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

    /// What a screen reader calls it. In a [`FormField`](crate::FormField) it has the name of that.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Draws the slider. The response is `changed` when the value was moved. A value outside the range is drawn at the nearest end
    /// and left as it is until then.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, range, step, width, name, over } = self;
        let scale = Scale::new(&range, step);
        over.show(ui, |ui, t| {
            let (track, mut r) = Track::new(ui, t, width, Sense::click_and_drag());
            let before = value.to_f64();
            let mut now = before;
            if scale.sound {
                if let Some(at) = r.interact_pointer_pos() {
                    now = scale.at(track.part(at.x));
                }
                now = scale.keyed(ui, r.id, now);
            }
            if now != before && scale.sound && now.is_finite() {
                *value = N::from_f64(now);
                r.mark_changed();
            }
            r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), scale.said(value.to_f64()), &name));

            if ui.is_rect_visible(track.rect) {
                let part = scale.part(now);
                track.line(ui, t, 0.0, part);
                track.handle(ui, t, part, &r, r.hovered() || r.dragged());
            }
            r
        })
    }
}

/// A range of values picked along a line that has a handle at each end of it. A click moves the nearest handle, and the left and
/// right arrow keys the one that has the keyboard.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, from: &mut u32, to: &mut u32) {
/// viewr::RangeSlider::new(from, to, 0..=100).step(5.0).show(ui);
/// # }
/// ```
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct RangeSlider<'a, N> {
    low: &'a mut N,
    high: &'a mut N,
    range: RangeInclusive<N>,
    step: Option<f64>,
    width: Option<f32>,
    names: [String; 2],
    pub(super) over: Overrides,
}

component!(['a, N: Numeric] RangeSlider<'a, N>);

impl<'a, N: Numeric> RangeSlider<'a, N> {
    /// A slider for the values from `low` to `high`, from the start to the end of `range`.
    pub fn new(low: &'a mut N, high: &'a mut N, range: RangeInclusive<N>) -> Self {
        Self { low, high, range, step: None, width: None, names: Default::default(), over: Overrides::default() }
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

    /// What a screen reader calls the two handles, such as "From" and "To". In a [`FormField`](crate::FormField) the name of that
    /// comes before them.
    pub fn names(mut self, low: impl Into<String>, high: impl Into<String>) -> Self {
        self.names = [low.into(), high.into()];
        self
    }

    /// Draws the slider. The response is `changed` when a value was moved. One never passes the other.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { low, high, range, step, width, names, over } = self;
        let scale = Scale::new(&range, step);
        over.show(ui, |ui, t| {
            let (track, r) = Track::new(ui, t, width, Sense::CLICK | Sense::DRAG);
            let before = [low.to_f64(), high.to_f64()];
            let mut now = before;
            // Which handle the pointer has hold of, from when it is pressed until after it is let go.
            let pressed = ui.input(|i| i.pointer.any_pressed());
            let id = r.id.with("held");
            let mut held = ui.data(|d| d.get_temp::<usize>(id)).filter(|_| r.interact_pointer_pos().is_some() && !pressed);
            if scale.sound
                && let Some(at) = r.interact_pointer_pos()
            {
                held = held.or_else(|| track.nearest(at.x, now.map(|v| scale.part(v))));
                if let Some(held) = held {
                    now[held] = scale.at(track.part(at.x));
                }
            }
            ui.data_mut(|d| {
                if let Some(held) = held {
                    d.insert_temp(id, held);
                } else {
                    d.remove::<usize>(id);
                }
            });
            let handles = [0, 1].map(|i| {
                let place = track.place(t, scale.part(now[i]));
                let handle = ui.interact(place, r.id.with(i), Sense::focusable_noninteractive());
                if scale.sound {
                    now[i] = scale.keyed(ui, handle.id, now[i]);
                }
                handle
            });
            // The one that moved stops at the other.
            if now[0] != before[0] {
                now[0] = now[0].min(if now[1].is_finite() { now[1].max(scale.low) } else { scale.high });
            }
            if now[1] != before[1] {
                now[1] = now[1].max(if now[0].is_finite() { now[0].min(scale.high) } else { scale.low });
            }
            let mut changed = false;
            for (i, value) in [low, high].into_iter().enumerate() {
                if now[i] != before[i] && scale.sound && now[i].is_finite() {
                    *value = N::from_f64(now[i]);
                    changed = true;
                }
                handles[i].widget_info(|| WidgetInfo::slider(ui.is_enabled(), scale.said(value.to_f64()), &names[i]));
            }

            told_by_field(ui, handles[1].id);

            if ui.is_rect_visible(track.rect) {
                let parts = now.map(|v| scale.part(v));
                track.line(ui, t, parts[0], parts[1]);
                let near = r.hover_pos().and_then(|at| track.nearest(at.x, parts));
                for i in [0, 1] {
                    track.handle(ui, t, parts[i], &handles[i], held.or(near) == Some(i));
                }
            }
            let [first, second] = handles;
            let mut r = first.union(second).union(r);
            if changed {
                r.mark_changed();
            }
            r
        })
    }
}

/// The values of a slider.
struct Scale {
    low: f64,
    high: f64,
    step: Option<f64>,
    /// Whether there is anything between its ends.
    sound: bool,
}

impl Scale {
    fn new<N: Numeric>(range: &RangeInclusive<N>, step: Option<f64>) -> Self {
        let (low, high) = (range.start().to_f64(), range.end().to_f64());
        let sound = low.is_finite() && high.is_finite() && low < high;
        Self { low, high, step: step.or(N::INTEGRAL.then_some(1.0)), sound }
    }
    /// The value at a part of the way.
    fn at(&self, part: f64) -> f64 {
        settle(self.low + part * (self.high - self.low), self.low, self.high, self.step)
    }
    /// The part of the way at which a value is.
    fn part(&self, value: f64) -> f32 {
        if self.sound && value.is_finite() { ((value - self.low) / (self.high - self.low)).clamp(0.0, 1.0) as f32 } else { 0.0 }
    }
    /// The value as a screen reader says it, without more digits than make a difference here.
    fn said(&self, value: f64) -> f64 {
        if !self.sound || !value.is_finite() {
            return value;
        }
        let (finest, more) = self.step.map_or(((self.high - self.low) / PRESSES, 0.0), |step| (step, STEP_DIGITS));
        let digits = (-finest.log10()).ceil().max(0.0) + more;
        if digits > MOST_DIGITS { value } else { egui::emath::round_to_decimals(value, digits as usize) }
    }
    /// The value after the keys that were pressed, if this has the keyboard.
    fn keyed(&self, ui: &Ui, id: Id, now: f64) -> f64 {
        if !ui.memory(|m| m.has_focus(id)) {
            return now;
        }
        let keys = EventFilter { horizontal_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, keys));
        let count = |key| ui.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key)) as f64;
        let moves = count(Key::ArrowRight) - count(Key::ArrowLeft);
        if moves == 0.0 {
            return now;
        }
        let from = if now.is_finite() { now } else { self.low };
        settle(from + moves * self.step.unwrap_or((self.high - self.low) / PRESSES), self.low, self.high, self.step)
    }
}

/// The line of a slider and the room around it.
struct Track {
    rect: Rect,
    grip: f32,
}

impl Track {
    fn new(ui: &mut Ui, t: &Theme, width: Option<f32>, sense: Sense) -> (Self, Response) {
        let grip = t.size(|s| s.handle);
        let width = width.unwrap_or_else(|| ui.available_width()).max(2.0 * grip);
        let (rect, r) = ui.allocate_exact_size(vec2(width, t.control_height()), sense);
        (Self { rect, grip }, r)
    }
    fn left(&self) -> f32 {
        self.rect.left() + self.grip / 2.0
    }
    fn length(&self) -> f32 {
        self.rect.width() - self.grip
    }
    /// How far along the line this is, from 0 to 1.
    fn part(&self, x: f32) -> f64 {
        f64::from(((x - self.left()) / self.length()).clamp(0.0, 1.0))
    }
    /// The one of two handles that is nearest to the pointer. Of two in the same place, the one on that side, once it has a side.
    fn nearest(&self, x: f32, parts: [f32; 2]) -> Option<usize> {
        let [low, high] = parts.map(|part| self.left() + part * self.length());
        if high - low >= 1.0 {
            Some(usize::from((x - high).abs() < (x - low).abs()))
        } else {
            ((x - low).abs() >= 1.0).then_some(usize::from(x > low))
        }
    }
    /// Where a handle is. It is narrow where corners are square, and round where they are not.
    fn place(&self, t: &Theme, part: f32) -> Rect {
        let size = if t.style.corner * 2.0 >= self.grip { Vec2::splat(self.grip) } else { self.grip * NARROW };
        Rect::from_center_size(pos2(self.left() + part * self.length(), self.rect.center().y), size)
    }
    fn line(&self, ui: &Ui, t: &Theme, from: f32, to: f32) {
        let (p, y, half) = (&t.palette, self.rect.center().y, t.scaled(TRACK));
        let round = t.style.corner.min(half);
        let at = |part: f32| self.left() + part * self.length();
        let line = |from: f32, to: f32| Rect::from_min_max(pos2(at(from), y - half), pos2(at(to.max(from)), y + half));
        ui.painter().rect_filled(line(0.0, 1.0), round, mix(p.panel, p.text, AHEAD));
        ui.painter().rect_filled(line(from, to), round, p.accent);
    }
    fn handle(&self, ui: &Ui, t: &Theme, part: f32, r: &Response, hovered: bool) {
        let (p, handle) = (&t.palette, self.place(t, part));
        let hover = t.lit(ui, r.id, hovered);
        ui.painter().add(t.surface(handle, t.style.corner, mix(p.panel, p.accent, LIT * hover), Stroke::new(THICK, p.accent)));
        if r.has_focus() {
            t.focus_ring(ui.painter(), handle);
        }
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
