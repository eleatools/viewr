//! A number to fill in.

use super::{
    form_field::wrong,
    marks::plus,
    text_input::{END, Ends, Unit},
};
use crate::theme::{Overrides, usable};
use egui::{
    Align, Color32, DragValue, Key, Layout, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo,
    emath::{Numeric, round_to_decimals},
    pos2, vec2,
};
use std::ops::RangeInclusive;

/// How far one step is for a number that is not whole.
const STEP: f64 = 0.1;
/// How many steps the number moves when it is dragged by a point.
const DRAG: f64 = 0.25;
/// Digits after the point that are kept while stepping, so that ten steps of 0.1 make 1.
const EXACT: usize = 10;
/// The least room for the number itself.
const LEAST: f32 = 24.0;

/// A field for a number, to type in, to drag to the left and right, or to change with its buttons or the arrow keys.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, copies: &mut u32, weight: &mut f32) {
/// use viewr::NumberInput;
///
/// NumberInput::new(copies).range(1..=99).show(ui);
/// NumberInput::new(weight).step(0.5).decimals(1).unit("kg").show(ui);
/// # }
/// ```
///
/// Where the ends matter more than the exact number, use a [`Slider`](crate::Slider).
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct NumberInput<'a, N> {
    value: &'a mut N,
    range: Option<RangeInclusive<f64>>,
    step: f64,
    decimals: Option<usize>,
    unit: String,
    buttons: bool,
    names: [String; 2],
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(['a, N: Numeric] NumberInput<'a, N>);

impl<'a, N: Numeric> NumberInput<'a, N> {
    /// A field for this number.
    pub fn new(value: &'a mut N) -> Self {
        Self {
            value,
            range: None,
            step: if N::INTEGRAL { 1.0 } else { STEP },
            decimals: None,
            unit: String::new(),
            buttons: true,
            names: ["Less".into(), "More".into()],
            width: None,
            over: Overrides::default(),
        }
    }
    /// The least and the most that can be chosen. A number outside it is left as it is until it is changed.
    pub fn range(mut self, range: RangeInclusive<N>) -> Self {
        let (low, high) = (range.start().to_f64(), range.end().to_f64());
        self.range = (low <= high).then_some(low..=high);
        self
    }
    /// How far a button or an arrow key goes: 1 for whole numbers and 0.1 for others, unless it is given. Other numbers can still be
    /// typed.
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }
    /// Always shows this many digits after the point.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals.min(EXACT));
        self
    }
    /// Shows a unit after the number, such as `"kg"`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }
    /// Whether there are buttons for less and more, which there are without this.
    pub fn buttons(mut self, shown: bool) -> Self {
        self.buttons = shown;
        self
    }
    /// What a screen reader calls the buttons, instead of "Less" and "More".
    pub fn button_names(mut self, less: impl Into<String>, more: impl Into<String>) -> Self {
        self.names = [less.into(), more.into()];
        self
    }
    /// The width in points. Without it, the field takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the field. The response is `changed` when the number is another.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, range, step, decimals, unit, buttons, names, width, over } = self;
        over.show(ui, |ui, t| {
            let (height, pad) = (t.control_height(), t.padding().x);
            let unit = Unit::new(ui, t, unit);
            let end = pad + unit.room(t) + if buttons { 2.0 * t.scaled(END) + t.scaled(AFTER_UNIT) } else { 0.0 };
            let width = width.unwrap_or_else(|| ui.available_width()).max(pad + t.scaled(LEAST) + end);
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            let slot = ui.painter().add(egui::Shape::Noop);

            let layout = Layout::left_to_right(Align::Center).with_main_align(Align::Min);
            let inside = Rect::from_min_max(rect.min + vec2(pad, 0.0), rect.max - vec2(end, 0.0));
            let mut inner = ui.new_child(UiBuilder::new().max_rect(inside).layout(layout));
            inner.shrink_clip_rect(rect);
            bare(&mut inner);
            let before = value.to_f64();
            let to = |by: f64| {
                let to = round_to_decimals(before + by * step, EXACT);
                range.as_ref().map_or(to, |r| to.clamp(*r.start(), *r.end()))
            };
            // egui would go as far by a key as it does when dragged by a point.
            let id = inner.next_auto_id();
            if ui.is_enabled() && ui.memory(|m| m.has_focus(id)) {
                let count = |key| ui.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key)) as f64;
                let by = count(Key::ArrowUp) - count(Key::ArrowDown);
                if by != 0.0 {
                    *value = N::from_f64(to(by));
                }
            }
            let mut number = DragValue::new(&mut *value).speed(step * DRAG).clamp_existing_to_range(false).min_size(inside.size());
            if let Some(range) = &range {
                number = number.range(range.clone());
            }
            if let Some(decimals) = decimals {
                number = number.fixed_decimals(decimals);
            }
            let mut r = inner.add(number);
            // A screen reader says the number as it is shown, without the digits that come from how it is stored.
            ui.ctx().accesskit_node_builder(r.id, |node| {
                if let Some(shown) = node.value().and_then(|shown| shown.replace('−', "-").parse().ok()) {
                    node.set_numeric_value(shown);
                }
            });

            let mut ends = Ends { rect, at: pos2(rect.right() - pad, rect.center().y) };
            if buttons {
                for (minus, name) in [(false, &names[1]), (true, &names[0])] {
                    let id = r.id.with(minus);
                    // Without the keyboard, which has the arrow keys for this.
                    let button = ends.button(ui, t, id, Sense::CLICK, "", |c, color| plus(t, c, minus, color));
                    button.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
                    if button.clicked() && before.is_finite() {
                        *value = N::from_f64(to(if minus { -1.0 } else { 1.0 }));
                    }
                }
            }
            if buttons {
                ends.at.x -= t.scaled(AFTER_UNIT);
            }
            ends.unit(ui, t, unit);
            let now = value.to_f64();
            if now != before && !(now.is_nan() && before.is_nan()) {
                r.mark_changed();
            }

            let lit = (r.has_focus() || r.hovered() || r.dragged()).then_some(t.palette.accent);
            ui.painter().set(slot, t.field(rect, if wrong(ui) { Some(t.palette.error) } else { lit }));
            r.with_new_rect(rect)
        })
    }
}

/// The space between the unit and the buttons.
const AFTER_UNIT: f32 = 6.0;

/// Leaves nothing to see of egui's own field and button but their text.
fn bare(ui: &mut Ui) {
    ui.spacing_mut().button_padding = Vec2::ZERO;
    let v = ui.visuals_mut();
    v.extreme_bg_color = Color32::TRANSPARENT;
    v.text_edit_bg_color = Some(Color32::TRANSPARENT);
    v.selection.stroke = Stroke::NONE;
    let w = &mut v.widgets;
    for w in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open, &mut w.noninteractive] {
        (w.bg_fill, w.weak_bg_fill, w.bg_stroke) = (Color32::TRANSPARENT, Color32::TRANSPARENT, Stroke::NONE);
    }
}
