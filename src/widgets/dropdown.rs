//! A choice from a list that opens.

use super::{
    TextInput,
    highlight::marked_line,
    list::{back, current, height, rows as visible, walk},
    marks::{ARROW_ROOM, arrow},
    popup::{Opens, list, staying},
    search::{lower, places},
};
use crate::theme::{Overrides, Theme, usable};
use egui::{Align2, Popup, Pos2, Response, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::ops::Range;

/// A field that opens a list to choose from.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, size: &mut u32) {
/// viewr::Dropdown::new(size, &[10, 20, 50], |n| format!("{n} rows")).show(ui);
/// # }
/// ```
///
/// With [`search`](Self::search), a long list can be narrowed down by typing.
#[must_use = "nothing is drawn without `show`"]
pub struct Dropdown<'a, T> {
    value: &'a mut T,
    options: &'a [T],
    name: Box<dyn Fn(&T) -> String + 'a>,
    width: Option<f32>,
    search: Option<String>,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq + Clone] Dropdown<'a, T>);

/// Space between the arrow and the padding.
const ARROW_IN: f32 = 2.0;
/// Space beside the text of an option.
const OPTION_PAD: f32 = 8.0;

/// Text on one line that starts here, with these parts marked.
fn line(ui: &Ui, t: &Theme, text: String, parts: &[Range<usize>], left: Pos2, width: f32) {
    let galley = marked_line(ui, t, text, parts, t.palette.text, width);
    let at = Align2::LEFT_CENTER.anchor_size(left, galley.size()).min;
    ui.painter().galley(at, galley, t.palette.text);
}

impl<'a, T: PartialEq + Clone> Dropdown<'a, T> {
    /// A choice of one of `options`. `name` gives the text of each.
    pub fn new(value: &'a mut T, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self { value, options, name: Box::new(name), width: None, search: None, over: Overrides::default() }
    }
    /// The width in points. Without it, the field takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Puts a field above the list that leaves only the options with the text typed in it, and marks that text in them. The up and
    /// down keys and Enter choose among them. `hint` is shown while it is empty.
    pub fn search(mut self, hint: impl Into<String>) -> Self {
        self.search = Some(hint.into());
        self
    }

    /// Draws the field, and its list while open. The response is `changed` when another option was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, options, name, width, search, over } = self;
        over.show(ui, |ui, t| {
            let (height, pad) = (t.control_height(), t.padding().x);
            let width = width.unwrap_or_else(|| ui.available_width()).max(height + 2.0 * pad);
            let (rect, mut r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let shown = name(value);
            r.widget_info(|| WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &shown));
            let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
            ui.painter().add(t.field(rect, (open || r.hovered()).then_some(t.palette.accent)));
            line(ui, t, shown, &[], rect.left_center() + vec2(pad, 0.0), width - 2.0 * pad - t.scaled(ARROW_ROOM));
            let c = pos2(rect.right() - pad - t.scaled(ARROW_IN), rect.center().y);
            ui.painter().add(arrow(t, c, Vec2::DOWN, t.palette.muted));
            if r.has_focus() {
                t.focus_ring(ui.painter(), rect);
            }

            let picked = match search {
                None => list(t, &r, Opens::Under, width, |ui| rows(ui, t, value, options, &name)),
                Some(hint) => {
                    let id = r.id.with("viewr.search");
                    let picked = staying(t, &r, width, |ui| searched(ui, t, id, value, options, &name, hint));
                    if picked.is_none() {
                        // It starts afresh the next time.
                        ui.data_mut(|d| d.remove::<Search>(id));
                    }
                    if picked.flatten().is_some() {
                        r.request_focus();
                    }
                    picked
                }
            };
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
        back(ui, t, row, chosen, r.hovered() || r.has_focus(), false);
        let pad = t.scaled(OPTION_PAD);
        line(ui, t, label, &[], row.left_center() + vec2(pad, 0.0), row.width() - 2.0 * pad);
        if r.clicked() {
            picked = Some(option);
        }
    }
    picked
}

/// What was typed to find an option, and which of those found Enter would choose.
#[derive(Clone, Default)]
struct Search {
    text: String,
    at: Option<usize>,
}

/// An open list with a field to search it.
fn searched<'o, T: PartialEq>(
    ui: &mut Ui,
    t: &Theme,
    id: egui::Id,
    value: &T,
    options: &'o [T],
    name: &dyn Fn(&T) -> String,
    hint: String,
) -> Option<&'o T> {
    let opening = ui.data(|d| d.get_temp::<Search>(id));
    let first = opening.is_none();
    let mut search = opening.unwrap_or_default();
    let find = |text: &str| -> Vec<&'o T> {
        let text = lower(text.trim());
        options.iter().filter(|o| text.is_empty() || lower(&name(o)).contains(&text)).collect()
    };
    let mut found = find(&search.text);
    if first {
        search.at = found.iter().position(|o| *o == value);
    }
    // Before the field sees the keys.
    let (seen, last) = (t.size(|s| s.list_height), found.len().checked_sub(1));
    let page = (seen / t.control_height()) as usize;
    search.at = search.at.and_then(|at| last.map(|last| at.min(last)));
    let (mut to, enter) =
        ui.input_mut(|i| (walk(i, search.at, found.len(), page, false), i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)));
    search.at = to.or(search.at);
    // The Enter that opened the list is not one that chooses.
    let mut picked = if enter && !first { search.at.map(|at| found[at]) } else { None };

    let field = TextInput::new(&mut search.text).hint(hint).autofocus().show(ui);
    if field.changed() {
        found = find(&search.text);
        search.at = (!found.is_empty()).then_some(0);
        to = search.at;
    }
    if first {
        to = search.at;
    }
    let typed = lower(search.text.trim());
    let high = height(t, found.len()).max(t.control_height());
    // As high as all of them, or the field would move while the user types when the list is above.
    let room = height(t, options.len()).max(t.control_height()).min(seen);
    ScrollArea::vertical().id_salt("found").auto_shrink(false).max_height(room).show(ui, |ui| {
        let (rect, all) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::hover());
        all.widget_info(|| WidgetInfo::new(Role::ListBox));
        if found.is_empty() {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, "–", t.text_font(), t.palette.muted);
        }
        visible(ui, t, (all.id, rect), found.len(), to, |ui, i, row| {
            // It takes clicks but not the keyboard, which stays in the field.
            let r = ui.interact(row, id.with(i), Sense::CLICK);
            let (label, chosen) = (name(found[i]), found[i] == value);
            r.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), chosen, &label));
            if search.at == Some(i) {
                current(ui, field.id, r.id, i);
            }
            back(ui, t, row, chosen, r.hovered() || search.at == Some(i), false);
            let pad = t.scaled(OPTION_PAD);
            let parts = places(&label, [typed.as_str()]);
            line(ui, t, label, &parts, row.left_center() + vec2(pad, 0.0), row.width() - 2.0 * pad);
            if r.clicked() {
                picked = Some(found[i]);
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(id, search));
    if picked.is_some() {
        ui.close();
    }
    picked
}
