//! A message that stays in the page.

use super::{
    Button, Status,
    marks::{cross, symbol},
};
use crate::theme::{HAIRLINE, Overrides, usable};
use egui::{Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2};

/// Space around the contents, after the symbol and between what stands at the end.
const PAD: Vec2 = vec2(14.0, 10.0);
const AFTER_SYMBOL: f32 = 10.0;
/// The size of the symbol, as a part of ordinary text, and the space for the cross.
const SYMBOL: f32 = 1.3;
const CROSS: f32 = 20.0;
/// The least room for the text beside a button. With less, the button goes below.
const LEAST: f32 = 180.0;
/// How strongly the body shows the colour of the status, and its edge.
const FILL: f32 = 0.08;
const EDGE: f32 = 0.5;

/// A message that stays in the page for as long as it holds, such as that there is no connection. For what is over in a moment, use
/// [`notify`](crate::notify).
///
/// ```
/// # fn draw(ui: &mut egui::Ui, offline: bool, update: &mut bool) {
/// use viewr::{Banner, Status};
///
/// if offline && Banner::new(Status::Warn, "You are offline").action("Try again").show(ui) { /* … */ }
/// // With a cross that sends it away:
/// Banner::new(Status::Info, "A new version is out").open(update).show(ui);
/// # }
/// ```
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Banner<'a> {
    status: Status,
    text: String,
    action: Option<String>,
    open: Option<&'a mut bool>,
    close: String,
    over: Overrides,
}

component!(container ['a] Banner<'a>);

impl<'a> Banner<'a> {
    /// A message with the symbol and the colour of this status.
    pub fn new(status: Status, text: impl Into<String>) -> Self {
        Self { status, text: text.into(), action: None, open: None, close: "Close".into(), over: Overrides::default() }
    }
    /// Adds a button for what to do about it.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }
    /// Whether it is there. The user can send it away with a cross.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// What a screen reader calls the cross, instead of "Close".
    pub fn close_name(mut self, name: impl Into<String>) -> Self {
        self.close = name.into();
        self
    }

    /// Draws the message across the width there is. Returns whether the button was pressed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let Self { status, text, action, open, close: close_name, over } = self;
        if open.as_ref().is_some_and(|open| !**open) {
            return false;
        }
        over.section(ui, |ui, t| {
            let (pad, sign, height) = (PAD * t.scaled(1.0), t.text_size * SYMBOL, t.control_height());
            let left = pad.x + sign + t.scaled(AFTER_SYMBOL);
            let close = if open.is_some() { t.scaled(CROSS) } else { 0.0 };
            let button = action.map(Button::new);
            let wide = button.as_ref().map_or(0.0, |b| b.width(ui, t));
            let width = usable(ui.available_width()).unwrap_or(0.0).max(left + pad.x + close);
            let room = width - left - pad.x - close;
            let beside = wide + t.gap();
            let below = button.is_some() && room - beside < t.scaled(LEAST);
            let room = if button.is_some() && !below { room - beside } else { room };

            let shown = ui.painter().layout(text.clone(), t.text_font(), t.palette.text, room.max(1.0));
            let line = shown.size().y.max(sign).max(if button.is_some() && !below { height } else { 0.0 });
            let under = if below { t.gap() + height } else { 0.0 };
            let (rect, r) = ui.allocate_exact_size(vec2(width, (line + under + 2.0 * pad.y).ceil()), Sense::hover());
            let urgent = matches!(status, Status::Warn | Status::Error);
            r.widget_info(|| WidgetInfo::labeled(if urgent { Role::Alert } else { Role::Status }, ui.is_enabled(), &text));

            let (color, y) = (status.color(t), rect.top() + pad.y + line / 2.0);
            let edge =
                if t.style.border > 0.0 { Stroke::new(t.style.border.max(HAIRLINE), color.gamma_multiply(EDGE)) } else { Stroke::NONE };
            ui.painter().add(t.surface(rect, t.style.corner, color.gamma_multiply(FILL), edge));
            // Beside the first line of a long text.
            let first = y - line / 2.0 + if line > shown.size().y { line / 2.0 } else { t.text_size * crate::theme::LINE / 2.0 };
            ui.painter().add(symbol(status, pos2(rect.left() + pad.x + sign / 2.0, first), sign, color));
            ui.painter().galley(pos2(rect.left() + left, y - shown.size().y / 2.0), shown, t.palette.text);

            if let Some(open) = open {
                let place = Rect::from_center_size(pos2(rect.right() - pad.x - close / 2.0, first), Vec2::splat(close));
                let r = ui.interact(place, r.id.with("close"), Sense::click());
                r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &close_name));
                ui.painter().add(cross(t, place.center(), if r.hovered() { t.palette.text } else { t.palette.muted }));
                if r.has_focus() {
                    t.focus_ring(ui.painter(), place.shrink(2.0));
                }
                *open = !r.clicked();
            }
            button.is_some_and(|button| {
                let place = if below {
                    Rect::from_min_size(
                        pos2(rect.left() + left, rect.top() + pad.y + line + t.gap()),
                        vec2(wide.min(room.max(1.0)), height),
                    )
                } else {
                    Rect::from_min_size(pos2(rect.right() - pad.x - close - wide, y - height / 2.0), vec2(wide, height))
                };
                at(ui, place, button).clicked()
            })
        })
    }
}

/// Draws a button in its place, without moving what comes after.
fn at(ui: &mut Ui, place: Rect, button: Button) -> Response {
    ui.new_child(egui::UiBuilder::new().max_rect(place)).add(button)
}
