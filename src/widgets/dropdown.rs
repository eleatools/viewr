//! A choice from a list that opens.

use crate::theme::{Overrides, Theme, carry};
use egui::{
    Align2, Frame, Popup, Pos2, Response, Role, ScrollArea, Sense, Shape, Stroke, Ui, UiKind, UiStackInfo, WidgetInfo,
    containers::menu::MenuConfig, pos2, text::LayoutJob, text::TextWrapping, vec2,
};

/// A field that opens a list to choose from.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, size: &mut u32) {
/// viewr::Dropdown::new(size, &[10, 20, 50], |n| format!("{n} rows")).show(ui);
/// # }
/// ```
pub struct Dropdown<'a, T> {
    value: &'a mut T,
    options: &'a [T],
    name: Box<dyn Fn(&T) -> String + 'a>,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq + Clone] Dropdown<'a, T>);

/// The tallest a list gets before it scrolls.
const LIST_HEIGHT: f32 = 320.0;

/// Text on one line, shortened to fit.
fn line(ui: &Ui, t: &Theme, text: String, left: Pos2, width: f32) {
    let mut job = LayoutJob::simple_singleline(text, t.text_font(), t.palette.text);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let at = Align2::LEFT_CENTER.anchor_size(left, galley.size()).min;
    ui.painter().galley(at, galley, t.palette.text);
}

impl<'a, T: PartialEq + Clone> Dropdown<'a, T> {
    /// A choice of one of `options`. `name` gives the text of each.
    pub fn new(value: &'a mut T, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self { value, options, name: Box::new(name), width: None, over: Overrides::default() }
    }
    /// The width in points. Without it, the field takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Draws the field, and its list while open. The response is `changed` when another option was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, options, name, width, over } = self;
        over.enter(ui, |ui, t| {
            let (height, pad) = (t.control_height(), t.style.padding.x);
            let width = width.unwrap_or_else(|| ui.available_width()).max(height + 2.0 * pad);
            let (rect, mut r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let shown = name(value);
            r.widget_info(|| WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &shown));
            let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
            ui.painter().add(t.field(rect, (open || r.hovered()).then_some(t.palette.accent)));
            line(ui, t, shown, rect.left_center() + vec2(pad, 0.0), width - 2.0 * pad - 14.0);
            let c = pos2(rect.right() - pad - 2.0, rect.center().y);
            let arrow = vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)];
            ui.painter().add(Shape::line(arrow, Stroke::new(1.5, t.palette.muted)));
            if r.has_focus() {
                t.focus_ring(ui.painter(), rect);
            }

            // The list opens outside the section, so the theme is handed to it.
            let info = UiStackInfo::new(UiKind::Menu).with_tag_value(MenuConfig::MENU_CONFIG_TAG, MenuConfig::new());
            let style = t.clone();
            let popup = Popup::menu(&r)
                .gap(4.0)
                .width(width)
                .info(carry(info, t))
                .style(move |s: &mut egui::Style| style.apply(s))
                .frame(Frame::NONE);
            let picked = popup.show(|ui| {
                let slot = ui.painter().add(Shape::Noop);
                let list = Frame::NONE.inner_margin(6).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.set_width(width - 12.0);
                    ScrollArea::vertical().max_height(LIST_HEIGHT).show(ui, |ui| rows(ui, t, value, options, &name)).inner
                });
                ui.painter().set(slot, t.card(list.response.rect, true));
                list.inner
            });
            if let Some(option) = picked.and_then(|p| p.inner)
                && option != value
            {
                *value = option.clone();
                r.mark_changed();
            }
            r
        })
    }
}

/// The options of an open list. Returns the one that was clicked.
fn rows<'o, T: PartialEq>(ui: &mut Ui, t: &Theme, value: &T, options: &'o [T], name: &dyn Fn(&T) -> String) -> Option<&'o T> {
    let mut picked = None;
    for option in options {
        let (row, r) = ui.allocate_exact_size(vec2(ui.available_width(), t.control_height()), Sense::click());
        let (label, chosen) = (name(option), option == value);
        r.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), chosen, &label));
        let here = r.hovered() || r.has_focus();
        if here || chosen {
            let fill = t.palette.accent.gamma_multiply(if here { 0.22 } else { 0.12 });
            ui.painter().add(t.surface(row, t.style.corner, fill, Stroke::NONE));
        }
        line(ui, t, label, row.left_center() + vec2(8.0, 0.0), row.width() - 16.0);
        if r.clicked() {
            picked = Some(option);
        }
    }
    picked
}
