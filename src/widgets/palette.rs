//! The list of all actions that opens in front of the window, to search by typing.

use super::{
    Action, Actions, TextInput,
    dialog::pressed,
    highlight::marked_line,
    list::{current, height, rows, walk},
    marks::tick,
    menu::{AFTER_TICK, BEFORE_KEYS, PAD, TICK_AT},
    one_line, scroll,
    search::{lower, places},
};
use crate::theme::{Body, Theme, carry, margin, theme};
use egui::{
    Align2, Area, Color32, Context, Frame, Id, Key, Modal, Rect, Role, ScrollArea, Sense, Shape, Stroke, Ui, UiKind, UiStackInfo, Vec2,
    WidgetInfo, pos2, vec2,
};

/// How far from the top it is, as a part of the height of the window.
const TOP: f32 = 0.12;
/// Space kept between the palette and the edges of the window.
const EDGE: f32 = 20.0;
/// The least width and height of the list, in a window with no room for it.
const LEAST: f32 = 40.0;
/// Space around the field and the list.
const MARGIN: f32 = 8.0;
/// The widest the groups get, as a part of the row.
const GROUPS: f32 = 0.35;
/// Space between a group and what follows it.
const AFTER_GROUP: f32 = 12.0;

/// What is remembered of the palette while it is open.
#[derive(Clone, Default)]
struct State {
    /// The frame in which it was last drawn or opened.
    seen: u64,
    /// Whether it was drawn before.
    drawn: bool,
    text: String,
    at: usize,
    /// What had the keyboard before.
    focus: Option<Id>,
}

/// Where the palette of this window is remembered.
fn id(ctx: &Context) -> Id {
    Id::unique(("viewr.palette", ctx.viewport_id()))
}

fn load(ctx: &Context) -> Option<State> {
    let (id, now) = (id(ctx), ctx.cumulative_frame_nr());
    // One that was not drawn in the last frame was left open by a part of the app that is gone.
    ctx.data(|d| d.get_temp::<State>(id)).filter(|state| state.seen + 1 >= now)
}

pub(super) fn is_open(ctx: &Context) -> bool {
    load(ctx).is_some()
}

pub(super) fn open(ctx: &Context) {
    if !is_open(ctx) {
        let state = State { seen: ctx.cumulative_frame_nr(), focus: ctx.memory(|m| m.focused()), ..State::default() };
        let id = id(ctx);
        ctx.data_mut(|d| d.insert_temp(id, state));
        ctx.request_repaint();
    }
}

/// Closes it, and has the keyboard given back to what had it.
pub(super) fn close(ctx: &Context) {
    let (id, focus) = (id(ctx), load(ctx).and_then(|state| state.focus));
    let back = focus.map(|focus| Back { focus, closed: ctx.cumulative_frame_nr() });
    ctx.data_mut(|d| {
        d.remove::<State>(id);
        back.map(|back| d.insert_temp(id, back));
    });
    ctx.memory_mut(|m| m.stop_text_input());
    ctx.request_repaint();
}

/// What gets the keyboard back after the palette was closed in this frame.
#[derive(Clone, Copy)]
struct Back {
    focus: Id,
    closed: u64,
}

/// Gives the keyboard back once egui lets what is behind the palette have it, which is two frames after it was last drawn.
fn give_back(ctx: &Context) {
    let id = id(ctx);
    let Some(back) = ctx.data(|d| d.get_temp::<Back>(id)) else { return };
    if ctx.cumulative_frame_nr() < back.closed + 2 {
        return ctx.request_repaint();
    }
    ctx.data_mut(|d| d.remove::<Back>(id));
    ctx.memory_mut(|m| {
        // The action may have opened a dialog, or chosen another field.
        if m.focused().is_none() && m.top_modal_layer().is_none() {
            m.request_focus(back.focus);
        }
    });
}

/// The first of those found that can be done, which Enter then does.
fn best<T>(all: &[Action<T>], found: &[usize]) -> usize {
    found.iter().position(|at| all[*at].enabled).unwrap_or(0)
}

/// Draws the palette if it is open. Returns the place of the action that was chosen.
pub(super) fn show<T>(ui: &Ui, actions: &Actions<T>) -> Option<usize> {
    let ctx = ui.ctx();
    let Some(mut state) = load(ctx) else {
        give_back(ctx);
        return None;
    };
    state.seen = ctx.cumulative_frame_nr();
    let (t, id, first) = (theme(ui), id(ctx), !state.drawn);
    if first {
        state.drawn = true;
        state.at = best(&actions.all, &find(&actions.all, ""));
    }

    // Before the field sees them. The key that opened the palette must not choose in it as well.
    let (enter, escape) = (pressed(ctx, Key::Enter) && !first, pressed(ctx, Key::Escape) && !first);
    let window = ctx.content_rect();
    let area = Area::new(id)
        .kind(UiKind::Modal)
        .sense(Sense::hover())
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_TOP, vec2(0.0, window.height() * TOP))
        .info(carry(UiStackInfo::new(UiKind::Modal), &t))
        .accessible_name(actions.hint.clone());
    let modal = Modal::new(id).area(area).frame(Frame::NONE).backdrop_color(Color32::TRANSPARENT).show(ctx, |ui| {
        t.apply(ui.style_mut());
        let around = t.scaled(MARGIN);
        let width = actions.width.unwrap_or_else(|| t.size(|s| s.palette_width));
        let slot = ui.painter().add(Shape::Noop);
        let shown = Frame::NONE.inner_margin(margin(around, around)).show(ui, |ui| {
            ui.set_width((width.min(window.width() - 2.0 * EDGE) - 2.0 * around).max(LEAST));
            ui.set_max_height(window.height());
            contents(ui, &t, actions, &mut state, enter)
        });
        ui.painter().set(slot, t.card(shown.response.rect, Body::Dialog));
        shown.inner
    });

    let picked = modal.inner;
    ctx.data_mut(|d| d.insert_temp(id, state));
    if picked.is_some() || escape || (!first && modal.backdrop_response.clicked()) {
        close(ctx);
    }
    picked
}

fn contents<T>(ui: &mut Ui, t: &Theme, actions: &Actions<T>, state: &mut State, enter: bool) -> Option<usize> {
    let all = &actions.all;
    let mut found = find(all, &state.text);
    let window = ui.ctx().content_rect().height();
    let below = window * (1.0 - TOP) - EDGE - 2.0 * t.scaled(MARGIN) - t.control_height() - t.gap();
    let seen = t.size(|s| s.list_height).min(below).max(LEAST);
    state.at = state.at.min(found.len().saturating_sub(1));
    let page = (seen / t.control_height()) as usize;
    let mut to = ui.input_mut(|i| walk(i, Some(state.at), found.len(), page, false));
    state.at = to.unwrap_or(state.at);
    let usable = |at: &&usize| all[**at].enabled;
    let mut picked = if enter { found.get(state.at).filter(usable).copied() } else { None };

    let field = TextInput::new(&mut state.text).hint(&actions.hint).autofocus().show(ui);
    if field.changed() {
        found = find(all, &state.text);
        state.at = best(all, &found);
        to = Some(state.at);
    }
    let high = height(t, found.len()).max(t.control_height());
    let columns = Columns::new(ui, t, all);
    let typed = lower(&state.text);
    scroll(ui, ScrollArea::vertical().id_salt("found").auto_shrink([false, true]).max_height(seen), |ui| {
        let (rect, list) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::hover());
        list.widget_info(|| WidgetInfo::new(Role::ListBox));
        if found.is_empty() {
            let text = one_line(ui, actions.nothing.clone(), t.text_font(), t.palette.muted, rect.width());
            ui.painter().galley(Align2::CENTER_CENTER.anchor_size(rect.center(), text.size()).min, text, t.palette.muted);
        }
        rows(ui, t, (list.id, rect), found.len(), to, |ui, i, place| {
            let action = &all[found[i]];
            // It takes clicks but not the keyboard, which stays in the field.
            let sense = if action.enabled { Sense::CLICK } else { Sense::hover() };
            let r = ui.interact(place, list.id.with(("row", i)), sense);
            let name = format!("{} {}", action.group, action.label);
            r.widget_info(|| match action.checked {
                Some(on) => WidgetInfo::selected(Role::ListBoxOption, action.enabled, on, name.trim()),
                None => WidgetInfo::labeled(Role::ListBoxOption, action.enabled, name.trim()),
            });
            if state.at == i {
                current(ui, field.id, r.id, i);
            }
            columns.row(ui, t, action, &typed, place, state.at == i || (action.enabled && r.hovered()));
            if r.clicked() {
                picked = Some(found[i]);
            }
        });
    });
    picked
}

/// The places of the actions that have every word of the text in their group or their own text. Those whose text starts with it
/// come first, then those with a word that does.
fn find<T>(all: &[Action<T>], text: &str) -> Vec<usize> {
    let text = lower(text.trim());
    let mut found: Vec<(u8, usize)> = vec![];
    for (at, action) in all.iter().enumerate() {
        let label = lower(&action.label);
        let whole = format!("{} {label}", lower(&action.group));
        if text.split_whitespace().all(|word| whole.contains(word)) {
            let rank = if label.starts_with(&text) {
                0
            } else if label.split_whitespace().any(|word| word.starts_with(&text)) {
                1
            } else {
                2
            };
            found.push((rank, at));
        }
    }
    found.sort_unstable();
    found.into_iter().map(|(_, at)| at).collect()
}

/// Where the parts of a row are, the same for all rows whatever was typed.
struct Columns {
    group: f32,
    /// Where the group ends and the tick, or the text, begins.
    after: f32,
    ticks: bool,
}

impl Columns {
    fn new<T>(ui: &Ui, t: &Theme, all: &[Action<T>]) -> Self {
        let wide = |group: &String| ui.painter().layout_no_wrap(group.clone(), t.text_font(), t.palette.muted).size().x;
        // Many share the same group.
        let mut groups: Vec<&String> = all.iter().map(|action| &action.group).filter(|group| !group.is_empty()).collect();
        groups.sort_unstable();
        groups.dedup();
        let group = groups.into_iter().map(wide).fold(0.0, f32::max).min(ui.available_width() * GROUPS);
        let after = if group > 0.0 { group + t.scaled(AFTER_GROUP) } else { 0.0 };
        Self { group, after, ticks: all.iter().any(|action| action.checked.is_some()) }
    }

    /// Draws an action, with the words that were typed marked.
    fn row<T>(&self, ui: &Ui, t: &Theme, action: &Action<T>, typed: &str, row: Rect, here: bool) {
        let p = &t.palette;
        let mut painter = ui.painter().clone();
        if here {
            let fill = if action.danger { t.faint(p.error) } else { t.highlight(p.accent) };
            painter.add(t.surface(row, t.style.corner, fill, Stroke::NONE));
        }
        if !action.enabled {
            painter.multiply_opacity(ui.visuals().disabled_alpha());
        }
        // Secondary text would be hard to read on the highlight.
        let (color, quiet) = (if action.danger { p.error } else { p.text }, if here { p.text } else { p.muted });
        let write = |text: String, color, left: f32, width: f32| {
            let parts = places(&text, typed.split_whitespace());
            let text = marked_line(ui, t, text, &parts, color, width);
            let size: Vec2 = text.size();
            painter.galley(pos2(left, row.center().y - size.y / 2.0), text, color);
        };
        let left = row.left() + t.scaled(PAD);
        write(action.group.clone(), quiet, left, self.group);
        let mut left = left + self.after;
        if self.ticks {
            if action.checked == Some(true) {
                painter.add(tick(t, pos2(left + t.scaled(TICK_AT - PAD), row.center().y), color));
            }
            left += t.scaled(AFTER_TICK - PAD);
        }
        let mut right = row.right() - t.scaled(PAD);
        let keys = action.shown_keys(ui.ctx());
        if !keys.is_empty() {
            let keys = painter.layout_no_wrap(keys, t.text_font(), quiet);
            right -= keys.size().x;
            painter.galley(pos2(right, row.center().y - keys.size().y / 2.0), keys, quiet);
            right -= t.scaled(BEFORE_KEYS);
        }
        write(action.label.clone(), color, left, right - left);
    }
}
