//! A choice from a list that opens.

use super::{
    TextInput,
    list::{back, height, walk},
    marks::{ARROW_ROOM, arrow},
    options::{Chosen, Found, label, line},
    popup::{Opens, list, scrolled, staying},
    search::{has, lower},
    visible::ELLIPSIS,
};
use crate::theme::{Overrides, Theme, usable};
use egui::{Popup, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

/// A field that opens a list to choose from.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, size: &mut u32, days: &mut Vec<&'static str>) {
/// use viewr::Dropdown;
///
/// Dropdown::new(size, &[10, 20, 50], |n| format!("{n} rows")).show(ui);
/// // Any number of them:
/// Dropdown::many(days, &["Monday", "Tuesday", "Wednesday"], |day| day.to_string()).hint("No days").show(ui);
/// # }
/// ```
///
/// With [`search`](Self::search), a long list can be narrowed down by typing. For a text that need not be in the list, there is
/// [`TextInput::suggestions`](crate::TextInput::suggestions).
#[must_use = "nothing is drawn without `show`"]
pub struct Dropdown<'a, T> {
    value: Chosen<'a, T>,
    options: &'a [T],
    name: Box<dyn Fn(&T) -> String + 'a>,
    hint: String,
    width: Option<f32>,
    search: Option<String>,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq + Clone] Dropdown<'a, T>);

/// Space between the arrow and the padding.
const ARROW_IN: f32 = 2.0;
/// The most bytes of the names of what is chosen that a field shows, more than it has room for.
const MOST: usize = 1000;

impl<'a, T: PartialEq + Clone> Dropdown<'a, T> {
    /// A choice of one of `options`. `name` gives the text of each.
    pub fn new(value: &'a mut T, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self::of(Chosen::One(value), options, name)
    }
    /// A choice of any number of `options`. The list stays open while the user picks, each with a tick, and the field names them.
    /// `chosen` has them in the order they were picked.
    pub fn many(chosen: &'a mut Vec<T>, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self::of(Chosen::Many(chosen), options, name)
    }
    fn of(value: Chosen<'a, T>, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self { value, options, name: Box::new(name), hint: String::new(), width: None, search: None, over: Overrides::default() }
    }
    /// The text shown while nothing is chosen of [`many`](Self::many).
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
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

    /// Draws the field, and its list while open. The response is `changed` when another option was chosen, or one was left out.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { mut value, options, name, hint, width, search, over } = self;
        over.show(ui, |ui, t| {
            let (height, pad) = (t.control_height(), t.padding().x);
            let width = width.unwrap_or_else(|| ui.available_width()).max(height + 2.0 * pad);
            let (rect, mut r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let (shown, color) = match &value {
                Chosen::One(value) => (name(value), t.palette.text),
                Chosen::Many(values) if values.is_empty() => (hint, t.palette.muted),
                Chosen::Many(values) => (names(values, &name), t.palette.text),
            };
            r.widget_info(|| WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &shown));
            let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
            ui.painter().add(t.field(rect, (open || r.hovered()).then_some(t.palette.accent)));
            line(ui, t, shown, &[], color, rect.left_center() + vec2(pad, 0.0), width - 2.0 * pad - t.scaled(ARROW_ROOM));
            let c = pos2(rect.right() - pad - t.scaled(ARROW_IN), rect.center().y);
            ui.painter().add(arrow(t, c, Vec2::DOWN, t.palette.muted));
            if r.has_focus() {
                t.focus_ring(ui.painter(), rect);
            }

            let many = value.many();
            let picked = match search {
                None if many => staying(t, &r, Opens::Under, width, |ui| scrolled(ui, t, |ui| rows(ui, t, &value, options, &name))),
                None => list(t, &r, Opens::Under, width, |ui| rows(ui, t, &value, options, &name)),
                Some(hint) => {
                    let id = r.id.with("viewr.search");
                    let picked = staying(t, &r, Opens::Under, width, |ui| searched(ui, t, id, &value, options, &name, hint));
                    if picked.is_none() {
                        // It starts afresh the next time.
                        ui.data_mut(|d| d.remove::<Search>(id));
                    }
                    if picked.flatten().is_some() && !many {
                        r.request_focus();
                    }
                    picked
                }
            };
            if picked.flatten().is_some_and(|option| value.pick(option)) {
                r.mark_changed();
            }
            r
        })
    }
}

/// The names of what is chosen, as many as a field can show.
fn names<T>(values: &[T], name: &dyn Fn(&T) -> String) -> String {
    let mut all = String::new();
    for value in values {
        if !all.is_empty() {
            all.push_str(", ");
        }
        if all.len() > MOST {
            all.push(ELLIPSIS);
            break;
        }
        all.push_str(&name(value));
    }
    all
}

/// The options of an open list. Returns the one that was clicked.
fn rows<'o, T: PartialEq + Clone>(
    ui: &mut Ui,
    t: &Theme,
    value: &Chosen<'_, T>,
    options: &'o [T],
    name: &dyn Fn(&T) -> String,
) -> Option<&'o T> {
    let mut picked = None;
    for option in options {
        let (row, r) = ui.allocate_exact_size(vec2(ui.available_width(), t.control_height()), Sense::click());
        let (text, chosen) = (name(option), value.has(option));
        r.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), chosen, &text));
        back(ui, t, row, chosen, r.hovered() || r.has_focus(), false);
        label(ui, t, row, text, &[], (chosen, value.many()));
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
fn searched<'o, T: PartialEq + Clone>(
    ui: &mut Ui,
    t: &Theme,
    id: egui::Id,
    value: &Chosen<'_, T>,
    options: &'o [T],
    name: &dyn Fn(&T) -> String,
    hint: String,
) -> Option<&'o T> {
    let opening = ui.data(|d| d.get_temp::<Search>(id));
    let first = opening.is_none();
    let mut search = opening.unwrap_or_default();
    let find = |text: &str| -> Vec<&'o T> {
        let text = lower(text.trim());
        options.iter().filter(|o| text.is_empty() || has(&name(o), &text)).collect()
    };
    let mut found = find(&search.text);
    if first {
        search.at = value.place(options);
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
    let many = value.many();
    let list = Found {
        field: field.id,
        typed: &lower(search.text.trim()),
        count: found.len(),
        at: search.at,
        to,
        // As high as all of them, or the field would move while the user types when the list is above.
        high: height(t, options.len()).max(t.control_height()).min(seen),
        many,
    };
    if let Some(at) = list.show(ui, t, |i| (name(found[i]), value.has(found[i]))) {
        picked = Some(found[at]);
        search.at = Some(at);
        if many {
            // For the next one to be typed.
            field.request_focus();
        }
    }
    ui.data_mut(|d| d.insert_temp(id, search));
    if picked.is_some() && !many {
        ui.close();
    }
    picked
}
