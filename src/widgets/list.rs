//! A list to pick one of.

use super::{
    Badge, Icon, Moved,
    dialog::pressed,
    options::{Chosen, PAD, line, start},
    reorder::{Held, by_keys},
};
use crate::theme::{Overrides, Theme, usable};
use egui::{
    Color32, EventFilter, Id, InputState, Key, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use std::ops::Range;

/// Space between two rows, and after the icon of one.
const BETWEEN: f32 = 2.0;
const AFTER_ICON: f32 = 8.0;

/// What a component asks for each of its options.
pub(super) type Of<'a, T, R> = Option<Box<dyn Fn(&T) -> R + 'a>>;

/// A list to pick one of, such as the pages of an app in a [`Sidebar`](crate::Sidebar). The arrow keys, Page Up, Page Down, Home
/// and End move the choice.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, folder: &mut String, folders: &[String], unread: impl Fn(&String) -> usize) {
/// use viewr::{Badge, List};
///
/// List::new(folder, folders, |f| f.clone())
///     .badge(|f| (unread(f) > 0).then(|| Badge::new(unread(f).to_string())))
///     .show(ui);
/// # }
/// ```
///
/// With [`many`](Self::many) any number can be picked. The list is as high as its options, so put a long one where it can scroll. Only
/// the rows that can be seen are drawn.
#[must_use = "nothing is drawn without `show`"]
pub struct List<'a, T> {
    value: Chosen<'a, T>,
    options: &'a [T],
    name: Box<dyn Fn(&T) -> String + 'a>,
    icon: Of<'a, T, Icon>,
    badge: Of<'a, T, Option<Badge>>,
    highlight: Of<'a, T, Vec<Range<usize>>>,
    width: Option<f32>,
    reorder: Option<&'a mut Option<Moved>>,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq + Clone] List<'a, T>);

impl<'a, T: PartialEq + Clone> List<'a, T> {
    /// A list of `options`. `name` gives the text of each.
    pub fn new(value: &'a mut T, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self::of(Chosen::One(value), options, name)
    }
    /// A list to pick any number of `options` from, each with a tick once it is. A click or Space picks a row, or leaves it out again,
    /// and the arrow keys only go to another. `chosen` has them in the order they were picked.
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, shown: &mut Vec<&'static str>) {
    /// viewr::List::many(shown, &["Name", "Size", "Changed"], |column| column.to_string()).show(ui);
    /// # }
    /// ```
    pub fn many(chosen: &'a mut Vec<T>, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self::of(Chosen::Many(chosen), options, name)
    }
    fn of(value: Chosen<'a, T>, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self {
            value,
            options,
            name: Box::new(name),
            icon: None,
            badge: None,
            highlight: None,
            width: None,
            reorder: None,
            over: Overrides::default(),
        }
    }
    /// Puts an icon before the text of each.
    pub fn icon<I: Into<Icon>>(mut self, icon: impl Fn(&T) -> I + 'a) -> Self {
        self.icon = Some(Box::new(move |option| icon(option).into()));
        self
    }
    /// Puts a badge at the end of those that have one.
    pub fn badge(mut self, badge: impl Fn(&T) -> Option<Badge> + 'a) -> Self {
        self.badge = Some(Box::new(badge));
        self
    }
    /// Marks parts of the text of each, such as what a search found, given as [`Highlight`](crate::Highlight) takes them.
    pub fn highlight(mut self, parts: impl Fn(&T) -> Vec<Range<usize>> + 'a) -> Self {
        self.highlight = Some(Box::new(parts));
        self
    }
    /// The width in points. Without it, the list takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Lets the user drag a row to another place, or move the chosen one with Alt and the up and down keys. `moved` is set in the
    /// frame in which a row is put down, for your app to change the order:
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, task: &mut String, tasks: &mut Vec<String>) {
    /// let mut moved = None;
    /// viewr::List::new(task, tasks, |t| t.clone()).reorder(&mut moved).show(ui);
    /// if let Some(moved) = moved {
    ///     moved.apply(tasks);
    /// }
    /// # }
    /// ```
    ///
    /// Escape puts a row back while it is dragged.
    pub fn reorder(mut self, moved: &'a mut Option<Moved>) -> Self {
        self.reorder = Some(moved);
        self
    }

    /// Draws the list. The response is `changed` when another option was picked, or one was left out.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { mut value, options, name, icon, badge, highlight, width, reorder, over } = self;
        over.show(ui, |ui, t| {
            let size = vec2(width.unwrap_or_else(|| ui.available_width()).max(1.0), height(t, options.len()));
            // One stop for Tab, however many rows there are.
            let (rect, mut r) = ui.allocate_exact_size(size, Sense::focusable_noninteractive());
            r.widget_info(|| WidgetInfo::new(Role::ListBox));
            let mut held = reorder.as_ref().and_then(|_| Held::find(ui, r.id, options.len(), |i| name(&options[i])));
            let (mut to, mut put, many) = (None, None, value.many());
            // The row the keyboard is on: the one that is chosen, or any where there can be more.
            let here = r.id.with("viewr.at");
            let mut at = if !r.has_focus() {
                None
            } else if many && let Some(at) = ui.data(|d| d.get_temp::<usize>(here)) {
                options.len().checked_sub(1).map(|last| at.min(last))
            } else {
                value.place(options)
            };
            let mut picked = None;
            if r.has_focus() && !options.is_empty() && held.is_none() {
                let page = (ui.clip_rect().height() / step(t)) as usize;
                keep_arrows(ui, r.id);
                if let Some(now) = at.filter(|_| reorder.is_some()) {
                    // Before the arrow keys alone, which are the same but for Alt.
                    put = by_keys(ui, (Key::ArrowUp, Key::ArrowDown), now, options.len());
                }
                to = ui.input_mut(|i| walk(i, at, options.len(), page, true));
                if many {
                    at = put.map(|put| put.to).or(to).or(at);
                    picked = at.filter(|_| pressed(ui.ctx(), Key::Space));
                } else {
                    picked = to;
                }
            }
            if many {
                ui.ctx().accesskit_node_builder(r.id, |node| node.set_multiselectable());
            }
            // Where the row that is dragged is drawn.
            let lifted = held.as_mut().map(|held| {
                let down = (held.corner().y - rect.top()).clamp(0.0, (rect.height() - t.control_height()).max(0.0));
                put = held.over(ui, r.id, ((down / step(t)).round() as usize).min(options.len() - 1));
                let row = Rect::from_min_size(pos2(rect.left(), rect.top() + down), vec2(rect.width(), t.control_height()));
                ui.scroll_to_rect(row, None);
                (held.moved, row)
            });
            let mut clicked = None;
            let mut draw = |ui: &mut Ui, i: usize, row: Rect| {
                let option = &options[i];
                let (label, chosen) = (name(option), value.has(option));
                let on = r.has_focus() && if many { at == Some(i) } else { chosen };
                // It takes clicks but not the keyboard.
                let sense = if reorder.is_some() { Sense::CLICK | Sense::DRAG } else { Sense::CLICK };
                let click = ui.interact(row, r.id.with(i), sense);
                click.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), chosen, &label));
                let fill = back(ui, t, row, chosen, click.hovered() || (many && on), on);
                let (mut left, mut right) = (start(ui, t, row, chosen, many), row.right() - t.scaled(PAD));
                if on {
                    current(ui, r.id, click.id, i);
                }
                if let Some(icon) = &icon {
                    let (size, color) = (Icon::size(t), if chosen { t.palette.accent } else { t.palette.muted });
                    icon(option).draw(ui, t, pos2(left + size / 2.0, row.center().y), size, color);
                    left += size + t.scaled(AFTER_ICON);
                }
                if let Some(badge) = badge.as_ref().and_then(|badge| badge(option)) {
                    right -= badge.place(ui, t, pos2(right, row.center().y), t.card_fill().blend(fill)) + t.scaled(PAD);
                }
                let parts = highlight.as_ref().map(|parts| parts(option)).unwrap_or_default();
                line(ui, t, label.clone(), &parts, t.palette.text, pos2(left, row.center().y), right - left);
                if reorder.is_some() {
                    Held::start(ui, r.id, &click, i, &label);
                }
                if click.clicked() {
                    clicked = Some(i);
                    r.request_focus();
                }
            };
            rows(ui, t, (r.id, rect), options.len(), put.map(|put| put.to).or(to), |ui, at, row| match lifted {
                Some((moved, _)) if at == moved.to => {}
                Some((moved, _)) => draw(ui, moved.before(at), row),
                None => draw(ui, at, row),
            });
            if let Some((moved, row)) = lifted {
                // In front of those that make room for it.
                ui.painter().add(t.floating(row));
                draw(ui, moved.from, row);
            }
            if let Some(moved) = reorder
                && put.is_some()
            {
                *moved = put;
            }
            if r.has_focus() && at.is_none() {
                // Without a row to show it on.
                ui.painter().add(t.surface(rect.intersect(ui.clip_rect()), t.style.corner, Color32::TRANSPARENT, t.ring()));
            }
            if many && let Some(at) = clicked.or(at) {
                ui.data_mut(|d| d.insert_temp(here, at));
            }
            if clicked.or(picked).is_some_and(|i| value.pick(&options[i])) {
                r.mark_changed();
            }
            r
        })
    }
}

fn step(t: &Theme) -> f32 {
    t.control_height() + t.scaled(BETWEEN)
}

/// How high this many rows are.
pub(super) fn height(t: &Theme, count: usize) -> f32 {
    (count as f32 * step(t) - t.scaled(BETWEEN)).max(0.0)
}

/// Draws the rows of a list, which has this id and place, that can be seen, and scrolls to one of them.
pub(super) fn rows(
    ui: &mut Ui,
    t: &Theme,
    (id, rect): (Id, Rect),
    count: usize,
    to: Option<usize>,
    mut draw: impl FnMut(&mut Ui, usize, Rect),
) {
    let (step, seen) = (step(t), ui.clip_rect());
    let place = |i: usize| Rect::from_min_size(pos2(rect.left(), rect.top() + i as f32 * step), vec2(rect.width(), t.control_height()));
    if let Some(to) = to {
        ui.scroll_to_rect(place(to), None);
    }
    if !ui.is_rect_visible(rect) {
        return;
    }
    let ui = &mut inside(ui, id, count);
    let at = |y: f32| ((y - rect.top()) / step).max(0.0) as usize;
    for i in at(seen.top())..at(seen.bottom()).saturating_add(1).min(count) {
        draw(ui, i, place(i));
    }
}

/// What is behind the text of a row. Returns its colour.
pub(super) fn back(ui: &Ui, t: &Theme, row: Rect, chosen: bool, here: bool, focus: bool) -> Color32 {
    let fill = match (here, chosen) {
        (true, _) => t.highlight(t.palette.accent),
        (false, true) => t.faint(t.palette.accent),
        _ => return Color32::TRANSPARENT,
    };
    ui.painter().add(t.surface(row, t.style.corner, fill, if focus { t.ring() } else { Stroke::NONE }));
    fill
}

/// Tells a screen reader that the keyboard, which `list` has, is on this row, and which one it is.
pub(super) fn current(ui: &Ui, list: Id, row: Id, index: usize) {
    ui.ctx().accesskit_node_builder(list, |node| node.set_active_descendant(row.accesskit_id()));
    ui.ctx().accesskit_node_builder(row, |node| node.set_position_in_set(index));
}

/// Where to draw the rows of a list, so that a screen reader finds them in it and knows how many there are.
pub(super) fn inside(ui: &mut Ui, list: Id, count: usize) -> Ui {
    ui.ctx().accesskit_node_builder(list, |node| node.set_size_of_set(count));
    let whole = ui.max_rect();
    ui.new_child(UiBuilder::new().scope_id(list.with("rows")).max_rect(whole).accessibility_parent(list))
}

/// Has the up and down keys go to what has the keyboard, rather than to the next component.
pub(super) fn keep_arrows(ui: &Ui, id: Id) {
    ui.memory_mut(|m| m.set_focus_lock_filter(id, EventFilter { vertical_arrows: true, ..Default::default() }));
}

/// The row to go to from `now` by the keys pressed, among `count` of which a `page` can be seen. `ends` is for Home and End.
pub(super) fn walk(i: &mut InputState, now: Option<usize>, count: usize, page: usize, ends: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let (mut to, page) = (None, page.max(1));
    let mut on = |key, place: usize| {
        if i.consume_key(Modifiers::NONE, key) {
            to = Some(place.min(last));
        }
    };
    on(Key::ArrowDown, now.map_or(0, |n| n + 1));
    on(Key::ArrowUp, now.map_or(last, |n| n.saturating_sub(1)));
    on(Key::PageDown, now.map_or(0, |n| n + page));
    on(Key::PageUp, now.map_or(last, |n| n.saturating_sub(page)));
    if ends {
        on(Key::Home, 0);
        on(Key::End, last);
    }
    to
}
