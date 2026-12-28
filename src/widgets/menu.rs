//! Lists of actions.

use super::popup::{Opens, list};
use crate::theme::{Overrides, theme};
use egui::{Color32, Response, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};

/// The narrowest a menu gets.
const WIDTH: f32 = 180.0;

/// A button that opens a list of actions. The list closes once one is chosen.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Menu, MenuItem};
/// Menu::new("File").show(ui, |ui| {
///     if MenuItem::new("Open…").shortcut("Ctrl+O").show(ui).clicked() { /* … */ }
///     ui.separator();
///     if MenuItem::new("Delete").danger().show(ui).clicked() { /* … */ }
/// });
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Menu {
    label: String,
    pub(super) over: Overrides,
}

component!(container [] Menu);

impl Menu {
    /// A menu behind a button with this text.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), over: Overrides::default() }
    }

    /// Draws the button, and the menu while open. Returns what `items` returns in the frames in which the menu is open.
    pub fn show<R>(self, ui: &mut Ui, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let Self { label, over } = self;
        over.enter(ui, |ui, t| {
            let text = ui.painter().layout_no_wrap(t.caption(&label), t.caption_font(), t.palette.text);
            let pad = t.style.padding.x;
            let (rect, r) = ui.allocate_exact_size(vec2(text.size().x + 2.0 * pad + 14.0, t.control_height()), Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &label));
            let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&r));
            let lit = if open { 1.0 } else { ui.ctx().animate_bool(r.id, r.hovered()) };
            ui.painter().add(t.surface(rect, t.style.corner, t.palette.text.gamma_multiply(0.08 * lit), Stroke::NONE));
            ui.painter().galley(pos2(rect.left() + pad, rect.center().y - text.size().y / 2.0), text, t.palette.text);
            let c = pos2(rect.right() - pad - 1.0, rect.center().y);
            ui.painter().add(super::arrow_down(c, t.palette.muted));
            if r.has_focus() {
                t.focus_ring(ui.painter(), rect);
            }
            list(t, &r, Opens::Under, WIDTH, items)
        })
    }

    /// A menu that opens at the pointer when `on` is clicked with the secondary button. `on` must take clicks: give a label
    /// `Sense::click()`.
    pub fn context<R>(ui: &Ui, on: &Response, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        list(&theme(ui), on, Opens::AtPointer, WIDTH, items)
    }
}

/// An action in a [`Menu`].
#[derive(Debug, Clone)]
pub struct MenuItem {
    label: String,
    shortcut: String,
    danger: bool,
    pub(super) over: Overrides,
}

component!([] MenuItem);

impl MenuItem {
    /// An action with this text.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), shortcut: String::new(), danger: false, over: Overrides::default() }
    }
    /// Names the keys that do the same. This only shows them: your program handles the keys.
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = keys.into();
        self
    }
    /// Marks an action that destroys something.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Draws the action.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { label, shortcut, danger, over } = self;
        over.show(ui, |ui, t| {
            let p = &t.palette;
            let (color, wash) = if danger { (p.error, p.error) } else { (p.text, p.accent) };
            let text = ui.painter().layout_no_wrap(label.clone(), t.text_font(), color);
            let keys = ui.painter().layout_no_wrap(shortcut, t.text_font(), Color32::PLACEHOLDER);
            let gap = if keys.size().x > 0.0 { 24.0 } else { 0.0 };
            let needed = text.size().x + gap + keys.size().x + 16.0;
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width().max(needed), t.control_height()), Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::MenuItem, ui.is_enabled(), &label));
            let here = r.hovered() || r.has_focus();
            let fill = if here { wash.gamma_multiply(if danger { 0.12 } else { 0.22 }) } else { Color32::TRANSPARENT };
            ui.painter().add(if here { t.surface(rect, t.style.corner, fill, Stroke::NONE) } else { Shape::Noop });
            // Secondary text would be hard to read on the highlight.
            let keys_color = if here { p.text } else { p.muted };
            let y = |height: f32| rect.center().y - height / 2.0;
            ui.painter().galley(pos2(rect.right() - 8.0 - keys.size().x, y(keys.size().y)), keys, keys_color);
            ui.painter().galley(pos2(rect.left() + 8.0, y(text.size().y)), text, color);
            r
        })
    }
}
