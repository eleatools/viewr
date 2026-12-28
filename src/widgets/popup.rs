//! What opens above the rest: lists and tooltips. egui starts them from the app's theme, so the section's is handed to them.

use crate::theme::{Theme, carry, theme};
use egui::{
    Frame, Popup, PopupAnchor, Response, RichText, ScrollArea, Shape, Tooltip, Ui, UiKind, UiStackInfo, containers::menu::MenuConfig,
};
use std::sync::Arc;

/// The tallest a list gets before it scrolls.
const LIST_HEIGHT: f32 = 320.0;
/// Space around the rows of a list.
const LIST_MARGIN: f32 = 6.0;

/// How a list opens.
pub(super) enum Opens {
    /// Under a component, by clicking it.
    Under,
    /// At the pointer, by clicking with the secondary button.
    AtPointer,
}

/// A list of rows that belongs to `r`, at least `width` wide. Returns what `rows` returns while the list is open.
pub(super) fn list<R>(t: &Arc<Theme>, r: &Response, opens: Opens, width: f32, rows: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let info = UiStackInfo::new(UiKind::Menu).with_tag_value(MenuConfig::MENU_CONFIG_TAG, MenuConfig::new());
    let popup = match opens {
        Opens::Under => Popup::menu(r).gap(4.0),
        Opens::AtPointer => Popup::context_menu(r),
    };
    let style = t.clone();
    let popup = popup.width(width).info(carry(info, t)).style(move |s: &mut egui::Style| style.apply(s)).frame(Frame::NONE);
    let shown = popup.show(|ui| {
        // Rows share the width of the widest, which is known from the frame before.
        let id = ui.scope_id().with("widest");
        let inner = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0).max(width - 2.0 * LIST_MARGIN);
        let slot = ui.painter().add(Shape::Noop);
        let list = Frame::NONE.inner_margin(LIST_MARGIN).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.set_width(inner);
            let out = ScrollArea::vertical().max_height(LIST_HEIGHT).show(ui, rows).inner;
            let widest = ui.min_rect().width().ceil();
            if widest > inner {
                ui.data_mut(|d| d.insert_temp(id, widest));
                ui.ctx().request_repaint();
            }
            out
        });
        ui.painter().set(slot, t.card(list.response.rect, true));
        list.inner
    });
    shown.map(|s| s.inner)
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
    tip.width(280.0).show(|ui| {
        let slot = ui.painter().add(Shape::Noop);
        let body = Frame::NONE.inner_margin(egui::vec2(10.0, 7.0)).show(ui, |ui| {
            ui.label(RichText::new(text).font(t.text_font()).color(t.palette.text));
        });
        ui.painter().set(slot, t.floating(body.response.rect));
    });
}
