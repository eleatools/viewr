//! The texts a field suggests while the user types in it.

use super::{
    list::{height, walk},
    options::Found,
    popup::{Opens, staying},
    search::{has, lower},
};
use crate::theme::Theme;
use egui::{
    EventFilter, Id, Key, Modifiers, Popup, Rect, Response, TextEdit, Ui,
    text::{CCursor, CCursorRange},
};
use std::{fmt, sync::Arc};

/// The texts there are, whatever the app keeps them in.
pub(super) struct Suggestions<'a> {
    count: usize,
    text: Box<dyn Fn(usize) -> &'a str + 'a>,
}

impl<'a> Suggestions<'a> {
    pub fn new(all: &'a [impl AsRef<str>]) -> Self {
        Self { count: all.len(), text: Box::new(|i| all[i].as_ref()) }
    }
}

impl fmt::Debug for Suggestions<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Suggestions").field("count", &self.count).finish_non_exhaustive()
    }
}

/// What is remembered of an open list.
#[derive(Clone, Copy)]
struct State {
    /// The field, which has the keyboard.
    field: Id,
    /// The row that Enter would choose. None until the user goes to one, so that Enter leaves what was typed.
    at: Option<usize>,
    /// Whether the user has typed since it opened. Until then it has all there are.
    typed: bool,
    /// How many were found, and where the list was.
    count: usize,
    place: Rect,
}

/// The keys that were for the list, which the field does not get.
pub(super) struct Keys {
    id: Id,
    state: Option<State>,
    to: Option<usize>,
    enter: bool,
    escape: bool,
}

impl Keys {
    /// Takes them, before the field sees them.
    pub fn take(ui: &Ui, t: &Theme, id: Id) -> Self {
        let mut keys = Self { id, state: ui.data(|d| d.get_temp::<State>(id)), to: None, enter: false, escape: false };
        let Some(state) = keys.state.as_mut().filter(|state| ui.memory(|m| m.has_focus(state.field))) else { return keys };
        let page = (t.size(|s| s.list_height) / t.control_height()) as usize;
        ui.input_mut(|i| {
            keys.to = walk(i, state.at, state.count, page, false);
            state.at = keys.to.or(state.at);
            keys.enter = state.at.is_some() && i.consume_key(Modifiers::NONE, Key::Enter);
            keys.escape = i.consume_key(Modifiers::NONE, Key::Escape);
        });
        keys
    }

    /// Shows the list under the field `r` while it is wanted, and puts what is chosen in the field.
    pub fn show(self, ui: &Ui, t: &Arc<Theme>, r: &mut Response, value: &mut String, all: &Suggestions<'_>) {
        let Self { id, state, mut to, enter, escape } = self;
        let typed = r.changed();
        // The click that takes the keyboard from the field may be on the list, which then is to see the end of it.
        let held = state.is_some_and(|state| {
            ui.input(|i| {
                let at = i.pointer.press_origin().or(i.pointer.interact_pos());
                (i.pointer.any_down() || i.pointer.any_released()) && at.is_some_and(|at| state.place.contains(at))
            })
        });
        let down = || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let opens = state.is_some() || typed || r.clicked() || (r.has_focus() && down());
        if !opens || escape || !(r.has_focus() || held) || !ui.is_enabled() {
            return close(ui, id, r);
        }
        let mut state = state.unwrap_or(State { field: r.id, at: None, typed: false, count: 0, place: Rect::NOTHING });
        if typed {
            (state.typed, state.at, to) = (true, None, None);
        }

        let wanted = if state.typed { lower(value.trim()) } else { String::new() };
        let fits = |i: &usize| has((all.text)(*i), &wanted);
        let found: Vec<usize> = (0..all.count).filter(fits).collect();
        let only = state.typed && found.len() == 1 && (all.text)(found[0]) == value;
        if found.is_empty() || only {
            return close(ui, id, r);
        }
        state.at = state.at.map(|at| at.min(found.len() - 1));
        state.count = found.len();
        let high = height(t, found.len()).min(t.size(|s| s.list_height));
        let list = Found { field: r.id, typed: &wanted, count: found.len(), at: state.at, to, high, many: false };
        let shown = staying(t, r, Opens::Now, r.rect.width(), |ui| {
            let clicked = list.show(ui, t, |i| {
                let text = (all.text)(found[i]);
                (text.to_owned(), text == value)
            });
            (clicked, ui.min_rect())
        });
        let clicked = shown.and_then(|(clicked, place)| {
            state.place = place;
            clicked
        });
        if let Some(at) = clicked.or(state.at.filter(|_| enter)) {
            let text = (all.text)(found[at]);
            if text != value {
                text.clone_into(value);
                r.mark_changed();
            }
            end(ui, r.id, value);
            r.request_focus();
            return close(ui, id, r);
        }
        if held && !r.has_focus() {
            // Such as after its scroll bar was dragged.
            r.request_focus();
        }
        // Escape closes the list and leaves the keyboard in the field.
        let keys = EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, ..EventFilter::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keys));
        ui.data_mut(|d| d.insert_temp(id, state));
    }
}

fn close(ui: &Ui, id: Id, r: &Response) {
    if ui.data(|d| d.get_temp::<State>(id)).is_some() {
        ui.data_mut(|d| d.remove::<State>(id));
        Popup::close_id(ui.ctx(), Popup::default_response_id(r));
        ui.ctx().request_repaint();
    }
}

/// Puts the cursor behind the text, for the user to go on.
fn end(ui: &Ui, field: Id, text: &str) {
    let mut state = TextEdit::load_state(ui.ctx(), field).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(text.chars().count()))));
    state.store(ui.ctx(), field);
}
