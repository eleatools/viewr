//! Moving one of several to another place, by dragging it or with the keys.

use egui::{Context, CursorIcon, Id, Key, Modifiers, Pos2, Response, Ui, Vec2};

/// Where the user moved something in a [`List`](crate::List) or in [`Tabs`](crate::Tabs). The order is your app's, so nothing has
/// moved until it does what this says:
///
/// ```
/// let mut names = vec!["One", "Two", "Three"];
/// viewr::Moved { from: 0, to: 2 }.apply(&mut names);
/// assert_eq!(names, ["Two", "Three", "One"]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    /// The place it had.
    pub from: usize,
    /// The place it has once it has moved.
    pub to: usize,
}

impl Moved {
    /// Moves it, and those between make room. Nothing happens when there are not as many as when it was moved.
    pub fn apply<T>(self, all: &mut [T]) {
        let Self { from, to } = self;
        if from.max(to) >= all.len() {
            return;
        }
        if from < to { all[from..=to].rotate_left(1) } else { all[to..=from].rotate_right(1) }
    }

    /// What is at this place after the move: the place it had.
    pub(crate) fn before(self, at: usize) -> usize {
        let Self { from, to } = self;
        match at {
            _ if at == to => from,
            _ if from <= at && at < to => at + 1,
            _ if to < at && at <= from => at - 1,
            _ => at,
        }
    }
}

/// What is being dragged.
#[derive(Clone)]
pub(super) struct Held {
    /// The frame in which it was last drawn.
    seen: u64,
    /// Where it was, and where it would go now.
    pub moved: Moved,
    /// The text of it, to notice when something else has come in its place.
    name: String,
    /// The pointer, and how far it is from the corner of what it holds.
    pointer: Pos2,
    grip: Vec2,
}

impl Held {
    /// What is held in this component, which has `count` to choose from. `name` gives the text of the one at a place.
    pub fn find(ui: &Ui, id: Id, count: usize, name: impl Fn(usize) -> String) -> Option<Self> {
        let ctx = ui.ctx();
        let mut held = ctx.data(|d| d.get_temp::<Self>(id))?;
        let here = held.seen + 1 >= ctx.cumulative_frame_nr() && ui.is_enabled();
        let same = held.moved.from < count && name(held.moved.from) == held.name;
        if !here || !same || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            ctx.data_mut(|d| d.remove::<Self>(id));
            return None;
        }
        held.moved.to = held.moved.to.min(count - 1);
        held.pointer = ctx.input(|i| i.pointer.latest_pos()).map_or(held.pointer, |at| local(ui, at));
        Some(held)
    }

    /// Starts to hold what is at this place when `r`, which is all of it, is dragged.
    pub fn start(ui: &Ui, id: Id, r: &Response, at: usize, name: &str) {
        if !r.drag_started_by(egui::PointerButton::Primary) {
            return;
        }
        // From where it was pressed, not from where it became clear that this is no click.
        let Some(pointer) = ui.input(|i| i.pointer.press_origin()).map(|at| local(ui, at)) else { return };
        let moved = Moved { from: at, to: at };
        let held = Self { seen: now(ui.ctx()), moved, name: name.into(), pointer, grip: pointer - r.rect.min };
        ui.data_mut(|d| d.insert_temp(id, held));
        ui.ctx().request_repaint();
    }

    /// Where the corner of it is now.
    pub fn corner(&self) -> Pos2 {
        self.pointer - self.grip
    }

    /// Keeps holding it over this place, or puts it there when it was let go. Returns the move once it is done.
    pub fn over(&mut self, ui: &Ui, id: Id, to: usize) -> Option<Moved> {
        if self.moved.to != to {
            ui.ctx().request_repaint();
        }
        (self.moved.to, self.seen) = (to, now(ui.ctx()));
        if ui.input(|i| i.pointer.primary_down()) {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            ui.data_mut(|d| d.insert_temp(id, self.clone()));
            return None;
        }
        ui.data_mut(|d| d.remove::<Self>(id));
        ui.ctx().request_repaint();
        (self.moved.from != to).then_some(self.moved)
    }
}

/// The move that the user asks for with Alt and one of two keys, for what is at this place among `count`.
pub(super) fn by_keys(ui: &Ui, (back, on): (Key, Key), from: usize, count: usize) -> Option<Moved> {
    let (back, on) = ui.input_mut(|i| (i.consume_key(Modifiers::ALT, back), i.consume_key(Modifiers::ALT, on)));
    let to = match (back, on) {
        (true, false) => from.checked_sub(1)?,
        (false, true) => from + 1,
        _ => return None,
    };
    (to < count).then_some(Moved { from, to })
}

fn now(ctx: &Context) -> u64 {
    ctx.cumulative_frame_nr()
}

/// A place in the window as this part of it has it, which may be drawn larger or smaller.
fn local(ui: &Ui, at: Pos2) -> Pos2 {
    ui.ctx().layer_transform_from_global(ui.layer_id()).map_or(at, |to| to * at)
}
