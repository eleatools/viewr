//! What opens above the rest: lists and tooltips. egui starts them from the app's theme, so the section's is handed to them.

use super::scroll;
use crate::theme::{Body, Theme, carry, margin, theme};
use egui::{
    Frame, Key, Popup, PopupAnchor, PopupCloseBehavior, Response, RichText, ScrollArea, SetOpenCommand, Shape, Tooltip, Ui, UiKind,
    UiStackInfo, Vec2, containers::menu::MenuConfig, vec2,
};
use std::sync::Arc;

/// Space between a component and its list, around the rows of a list and between them.
const GAP: f32 = 4.0;
const LIST_MARGIN: f32 = 6.0;
const BETWEEN: f32 = 2.0;
/// Space around the text of a tooltip.
const TIP_MARGIN: Vec2 = vec2(10.0, 7.0);

/// How a list opens.
pub(super) enum Opens {
    /// Under a component, by clicking it.
    Under,
    /// Under a component, at once.
    Now,
    /// At the pointer, by clicking with the secondary button.
    AtPointer,
}

/// A list of rows that belongs to `r`, at least `width` wide. Returns what `rows` returns while the list is open.
pub(super) fn list<R>(t: &Arc<Theme>, r: &Response, opens: Opens, width: f32, rows: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    opened(t, r, opens, width).show(|ui| list_body(ui, t, width, rows)).map(|s| s.inner)
}

/// The same for contents that scroll by themselves, and that stay until something is chosen or a click outside.
pub(super) fn staying<R>(t: &Arc<Theme>, r: &Response, opens: Opens, width: f32, contents: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let popup = opened(t, r, opens, width).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    popup.show(|ui| body(ui, t, width, contents)).map(|s| s.inner)
}

fn opened<'a>(t: &Arc<Theme>, r: &Response, opens: Opens, width: f32) -> Popup<'a> {
    let info = UiStackInfo::new(UiKind::Menu).with_tag_value(MenuConfig::MENU_CONFIG_TAG, MenuConfig::new());
    let popup = match opens {
        Opens::Under => Popup::menu(r).gap(t.scaled(GAP)),
        Opens::Now => Popup::menu(r).gap(t.scaled(GAP)).open_memory(Some(SetOpenCommand::Bool(true))),
        Opens::AtPointer => Popup::context_menu(r),
    };
    let style = t.clone();
    popup.width(width).info(carry(info, t)).style(move |s: &mut egui::Style| style.apply(s)).frame(Frame::NONE)
}

/// Leaves nothing to see of the frame egui draws around a list.
pub(super) fn bare(s: &mut egui::Style) {
    s.visuals.window_fill = egui::Color32::TRANSPARENT;
    s.visuals.window_stroke = egui::Stroke::NONE;
    s.visuals.popup_shadow = egui::Shadow::NONE;
    s.spacing.menu_margin = egui::Margin::ZERO;
}

/// The inside of a list that has opened, with its body.
pub(super) fn list_body<R>(ui: &mut Ui, t: &Theme, width: f32, rows: impl FnOnce(&mut Ui) -> R) -> R {
    body(ui, t, width, |ui| scrolled(ui, t, rows))
}

/// Rows that are scrolled when there are more than a list is high.
pub(super) fn scrolled<R>(ui: &mut Ui, t: &Theme, rows: impl FnOnce(&mut Ui) -> R) -> R {
    scroll(ui, ScrollArea::vertical().max_height(t.size(|s| s.list_height)), rows)
}

fn body<R>(ui: &mut Ui, t: &Theme, width: f32, contents: impl FnOnce(&mut Ui) -> R) -> R {
    // Rows share the width of the widest, which is known from the frame before.
    let (id, around) = (ui.scope_id().with("widest"), t.scaled(LIST_MARGIN));
    let inner = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0).max(width - 2.0 * around);
    let slot = ui.painter().add(Shape::Noop);
    let list = Frame::NONE.inner_margin(margin(around, around)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = t.scaled(BETWEEN);
        ui.set_width(inner);
        let out = contents(ui);
        let widest = ui.min_rect().width().ceil();
        if widest > inner {
            ui.data_mut(|d| d.insert_temp(id, widest));
            ui.ctx().request_repaint();
        }
        out
    });
    ui.painter().set(slot, t.card(list.response.rect, Body::List));
    list.inner
}

/// Shows `contents` beside something while it is open: a click on `response` opens and closes it, and Escape or a click outside
/// closes it. It returns what `contents` returns while it is open. `ui.close()` closes it from the inside.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, wrap: &mut bool) {
/// use viewr::{Button, Switch};
///
/// let r = Button::new("View").show(ui);
/// viewr::popover(ui, &r, |ui| Switch::new(wrap, "Wrap lines").show(ui));
/// # }
/// ```
pub fn popover<R>(ui: &Ui, response: &Response, contents: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let (t, id) = (theme(ui), response.id.with("viewr.popover"));
    let State { open: before, inner } = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut open = before != response.clicked();
    if !open && !before {
        return None;
    }
    // While a list inside it is open, a click or Escape is for that.
    let behavior = if inner { PopupCloseBehavior::IgnoreClicks } else { PopupCloseBehavior::CloseOnClickOutside };
    let (width, style) = (t.size(|s| s.popover_width), t.clone());
    let out = Popup::from_response(response)
        .id(id.with("popup"))
        .open_bool(&mut open)
        .close_behavior(behavior)
        .gap(t.scaled(GAP))
        .width(width)
        .info(carry(UiStackInfo::new(UiKind::Popup), &t))
        .style(move |s: &mut egui::Style| style.apply(s))
        .frame(Frame::NONE)
        .show(|ui| {
            let slot = ui.painter().add(Shape::Noop);
            let around = t.card_padding();
            let highest = (ui.ctx().content_rect().height() - 2.0 * (around + t.scaled(GAP))).max(t.control_height());
            let body = Frame::NONE.inner_margin(margin(around, around)).show(ui, |ui| {
                ui.set_max_width(width);
                scroll(ui, ScrollArea::vertical().max_height(highest), contents)
            });
            ui.painter().set(slot, t.card(body.response.rect, Body::List));
            body.inner
        });
    open |= inner && ui.input(|i| i.key_pressed(Key::Escape));
    let now = State { open, inner: open && Popup::is_any_open(ui.ctx()) };
    ui.data_mut(|d| d.insert_temp(id, now));
    out.map(|out| out.inner)
}

/// Whether a popover is open, and a list in it.
#[derive(Clone, Copy, Default)]
struct State {
    open: bool,
    inner: bool,
}

/// Shows `text` while the pointer rests on something, also when that is switched off. viewr's components have a `tooltip`
/// method; this is for everything else, such as egui's own widgets:
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// let r = ui.label("Quota");
/// viewr::tooltip(ui, &r, "Resets every month");
/// # }
/// ```
pub fn tooltip(ui: &Ui, response: &Response, text: impl Into<String>) {
    show_tooltip(&theme(ui), response, &text.into());
}

pub(super) fn show_tooltip(t: &Arc<Theme>, r: &Response, text: &str) {
    let mut tip = if r.enabled() { Tooltip::for_enabled(r) } else { Tooltip::for_disabled(r) };
    let style = t.clone();
    tip.popup = tip
        .popup
        .anchor(PopupAnchor::from(r))
        .info(carry(UiStackInfo::new(UiKind::Tooltip), t))
        .style(move |s: &mut egui::Style| style.apply(s))
        .frame(Frame::NONE);
    tip.width(t.size(|s| s.tooltip_width)).show(|ui| {
        let slot = ui.painter().add(Shape::Noop);
        let body = Frame::NONE.inner_margin(margin(t.scaled(TIP_MARGIN.x), t.scaled(TIP_MARGIN.y))).show(ui, |ui| {
            ui.label(RichText::new(text).font(t.text_font()).color(t.palette.text));
        });
        ui.painter().set(slot, t.floating(body.response.rect));
    });
}
