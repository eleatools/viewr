//! A choice from a list that opens.

use super::{
    marks::{ARROW_ROOM, arrow},
    popup::{Opens, list},
};
use crate::theme::{Overrides, Theme};
use egui::{Align2, Popup, Pos2, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, text::LayoutJob, text::TextWrapping, vec2};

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

/// Space between the arrow and the padding.
const ARROW_IN: f32 = 2.0;
/// Space beside the text of an option.
const OPTION_PAD: f32 = 8.0;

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
        over.show(ui, |ui, t| {
            let (height, pad) = (t.control_height(), t.padding().x);
            let width = width.unwrap_or_else(|| ui.available_width()).max(height + 2.0 * pad);
            let (rect, mut r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let shown = name(value);
            r.widget_info(|| WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &shown));
            let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
            ui.painter().add(t.field(rect, (open || r.hovered()).then_some(t.palette.accent)));
            line(ui, t, shown, rect.left_center() + vec2(pad, 0.0), width - 2.0 * pad - t.scaled(ARROW_ROOM));
            let c = pos2(rect.right() - pad - t.scaled(ARROW_IN), rect.center().y);
            ui.painter().add(arrow(t, c, Vec2::DOWN, t.palette.muted));
            if r.has_focus() {
                t.focus_ring(ui.painter(), rect);
            }

            let picked = list(t, &r, Opens::Under, width, |ui| rows(ui, t, value, options, &name));
            if let Some(option) = picked.flatten()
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
            let fill = if here { t.highlight(t.palette.accent) } else { t.faint(t.palette.accent) };
            ui.painter().add(t.surface(row, t.style.corner, fill, Stroke::NONE));
        }
        let pad = t.scaled(OPTION_PAD);
        line(ui, t, label, row.left_center() + vec2(pad, 0.0), row.width() - 2.0 * pad);
        if r.clicked() {
            picked = Some(option);
        }
    }
    picked
}
