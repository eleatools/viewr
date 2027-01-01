//! What is chosen of some options, and the list of those that were found by typing.

use super::{
    highlight::marked_line,
    list::{back, current, height, rows},
    marks::tick,
    menu::{AFTER_TICK, TICK_AT},
    scroll,
    search::places,
};
use crate::theme::Theme;
use egui::{Align2, Color32, Id, Pos2, Rect, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2, vec2};
use std::ops::Range;

/// Space beside the text of an option.
pub(super) const PAD: f32 = 8.0;

/// What the app has chosen: one, or any number.
pub(super) enum Chosen<'a, T> {
    One(&'a mut T),
    Many(&'a mut Vec<T>),
}

impl<T: PartialEq + Clone> Chosen<'_, T> {
    pub fn many(&self) -> bool {
        matches!(self, Self::Many(_))
    }
    pub fn has(&self, option: &T) -> bool {
        match self {
            Self::One(value) => **value == *option,
            Self::Many(values) => values.contains(option),
        }
    }
    /// The place of the first that is chosen.
    pub fn place(&self, options: &[T]) -> Option<usize> {
        let first = match self {
            Self::One(value) => &**value,
            Self::Many(values) => values.first()?,
        };
        options.iter().position(|option| option == first)
    }
    /// Chooses it, or leaves it out again where any number can be. Returns whether that made a difference.
    pub fn pick(&mut self, option: &T) -> bool {
        match self {
            Self::One(value) if **value == *option => return false,
            Self::One(value) => **value = option.clone(),
            Self::Many(values) => {
                let before = values.len();
                values.retain(|value| value != option);
                if values.len() == before {
                    values.push(option.clone());
                }
            }
        }
        true
    }
}

/// Text on one line that starts here, with these parts marked.
pub(super) fn line(ui: &Ui, t: &Theme, text: String, parts: &[Range<usize>], color: Color32, left: Pos2, width: f32) {
    let galley = marked_line(ui, t, text, parts, color, width);
    let at = Align2::LEFT_CENTER.anchor_size(left, galley.size()).min;
    ui.painter().galley(at, galley, color);
}

/// Where the text of a row starts, after its tick if any number can be chosen.
pub(super) fn start(ui: &Ui, t: &Theme, row: Rect, chosen: bool, many: bool) -> f32 {
    if !many {
        return row.left() + t.scaled(PAD);
    }
    if chosen {
        ui.painter().add(tick(t, pos2(row.left() + t.scaled(TICK_AT), row.center().y), t.palette.accent));
    }
    row.left() + t.scaled(AFTER_TICK)
}

/// The text of an option in its row.
pub(super) fn label(ui: &Ui, t: &Theme, row: Rect, text: String, parts: &[Range<usize>], (chosen, many): (bool, bool)) {
    let left = start(ui, t, row, chosen, many);
    line(ui, t, text, parts, t.palette.text, pos2(left, row.center().y), row.right() - t.scaled(PAD) - left);
}

/// A list that opens under a field, which keeps the keyboard.
pub(super) struct Found<'a> {
    pub field: Id,
    /// What was typed, as [`lower`](super::search::lower) gives it.
    pub typed: &'a str,
    pub count: usize,
    /// The row that Enter would choose, and one to scroll to.
    pub at: Option<usize>,
    pub to: Option<usize>,
    /// The height of the list.
    pub high: f32,
    pub many: bool,
}

impl Found<'_> {
    /// Draws the list. `option` gives the text of the one at a place, and whether it is chosen. Returns the place of the one clicked.
    pub fn show(self, ui: &mut Ui, t: &Theme, option: impl Fn(usize) -> (String, bool)) -> Option<usize> {
        let Self { field, typed, count, at, to, high, many } = self;
        let mut picked = None;
        scroll(ui, ScrollArea::vertical().id_salt("found").auto_shrink(false).max_height(high), |ui| {
            let size = vec2(ui.available_width(), height(t, count).max(t.control_height()));
            let (rect, all) = ui.allocate_exact_size(size, Sense::hover());
            all.widget_info(|| WidgetInfo::new(Role::ListBox));
            if count == 0 {
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "–", t.text_font(), t.palette.muted);
            }
            rows(ui, t, (all.id, rect), count, to, |ui, i, row| {
                // It takes clicks but not the keyboard, which stays in the field.
                let r = ui.interact(row, all.id.with(i), Sense::CLICK);
                let (text, chosen) = option(i);
                r.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), chosen, &text));
                if at == Some(i) {
                    current(ui, field, r.id, i);
                }
                back(ui, t, row, chosen, r.hovered() || at == Some(i), false);
                let parts = places(&text, [typed]);
                label(ui, t, row, text, &parts, (chosen, many));
                if r.clicked() {
                    picked = Some(i);
                }
            });
        });
        picked
    }
}
