//! Two parts with an edge between them that can be dragged.

use crate::theme::{HAIRLINE, Overrides, THICK, Theme, usable};
use egui::{CursorIcon, EventFilter, Id, Key, Modifiers, Rect, Role, ScrollArea, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use std::sync::Arc;

/// The room of the edge, which is also how wide it is for the pointer.
const EDGE: f32 = 13.0;
/// The least a part gets, unless there is no room for two of them.
const LEAST: f32 = 60.0;
/// How far a press of an arrow key moves the edge.
const PRESS: f32 = 16.0;

/// Two parts side by side or one above the other, with an edge between them that can be dragged, or moved with the arrow keys. A
/// double-click puts it back.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, files: &str, contents: &str) {
/// use viewr::Split;
/// Split::columns("files").share(0.3).height(240.0).show(ui, |split| {
///     split.pane(|ui| ui.label(files));
///     split.pane(|ui| ui.label(contents));
/// });
/// # }
/// ```
///
/// What does not fit in a part is scrolled. For more than two, put a split in a part of another.
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Split {
    id: Id,
    beside: bool,
    share: f32,
    height: Option<f32>,
    scrolls: bool,
    over: Overrides,
}

component!(container [] Split);

impl Split {
    /// Two parts side by side. The id tells it from others and keeps the place of its edge.
    pub fn columns(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self::new(true, id)
    }
    /// Two parts one above the other. The id tells it from others and keeps the place of its edge.
    pub fn rows(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self::new(false, id)
    }
    fn new(beside: bool, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::unique(("viewr.split", id)), beside, share: 0.5, height: None, scrolls: true, over: Overrides::default() }
    }
    /// How much of the room the first part has, from 0 to 1, until the user drags the edge. Without it, half.
    pub fn share(mut self, share: f32) -> Self {
        self.share = if share.is_nan() { 0.5 } else { share.clamp(0.0, 1.0) };
        self
    }
    /// The height in points. Without it, the split takes the height there is, or that of an open list of the theme inside something
    /// that scrolls.
    pub fn height(mut self, height: f32) -> Self {
        self.height = usable(height);
        self
    }
    /// Keeps the parts in place, for contents that fill them and scroll by themselves, such as a table.
    pub fn fixed(mut self) -> Self {
        self.scrolls = false;
        self
    }

    /// Draws the split, and returns what `panes` returns. It fills the two parts in turn.
    pub fn show<R>(self, ui: &mut Ui, panes: impl FnOnce(&mut SplitPanes<'_>) -> R) -> R {
        let Self { id, beside, share, height, scrolls, over } = self;
        over.section(ui, |ui, t| {
            let room = ui.available_size();
            let height = height.or_else(|| usable(room.y)).unwrap_or_else(|| t.size(|s| s.list_height));
            let size = vec2(usable(room.x).unwrap_or(0.0).max(1.0), height.max(1.0));
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let (first, edge, second) = parts(ui, t, id, rect, beside, share);
            divide(ui, t, edge, beside, id);
            panes(&mut SplitPanes { ui, t, id, scrolls, rects: [first, second], next: 0 })
        })
    }
}

fn edge_id(id: Id) -> Id {
    id.with("edge")
}

/// Where the first part, the edge and the second part are, after what the user did to the edge.
fn parts(ui: &mut Ui, t: &Theme, id: Id, rect: Rect, beside: bool, share: f32) -> (Rect, Rect, Rect) {
    let axis = usize::from(!beside);
    let edge = t.scaled(EDGE).min(rect.size()[axis]);
    let (start, room) = (rect.min[axis], (rect.size()[axis] - edge).max(0.0));
    let least = t.scaled(LEAST).min(room / 2.0);
    let held = |at: f32| at.clamp(least, room - least);
    let mut at = held(ui.data(|d| d.get_temp(id)).unwrap_or(share) * room);
    // What was done to the edge since the last frame, so that it does not lag behind the pointer.
    if let Some(r) = ui.ctx().read_response(edge_id(id)) {
        let before = at;
        if r.dragged()
            && let Some(to) = r.interact_pointer_pos()
        {
            at = held(to[axis] - start - edge / 2.0);
        }
        if r.has_focus() {
            let keep = EventFilter { horizontal_arrows: beside, vertical_arrows: !beside, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keep));
            let (less, more) = if beside { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowUp, Key::ArrowDown) };
            let count = |key| ui.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key)) as f32;
            at = held(at + (count(more) - count(less)) * t.scaled(PRESS));
        }
        if r.double_clicked() {
            ui.data_mut(|d| d.remove::<f32>(id));
            at = held(share * room);
        } else if at != before && room > 0.0 {
            ui.data_mut(|d| d.insert_temp(id, at / room));
        }
    }
    let at = (start + at).round();
    if beside {
        let cut = |from: f32, to: f32| Rect::from_min_max(pos2(from, rect.top()), pos2(to.max(from), rect.bottom()));
        (cut(rect.left(), at), cut(at, at + edge), cut(at + edge, rect.right()))
    } else {
        let cut = |from: f32, to: f32| Rect::from_min_max(pos2(rect.left(), from), pos2(rect.right(), to.max(from)));
        (cut(rect.top(), at), cut(at, at + edge), cut(at + edge, rect.bottom()))
    }
}

/// Draws the edge.
fn divide(ui: &Ui, t: &Theme, edge: Rect, beside: bool, id: Id) {
    let cursor = if beside { CursorIcon::ResizeHorizontal } else { CursorIcon::ResizeVertical };
    let r = ui.interact(edge, edge_id(id), Sense::click_and_drag()).on_hover_cursor(cursor);
    r.widget_info(|| WidgetInfo::new(Role::Splitter));
    let used = r.hovered() || r.dragged() || r.has_focus();
    let line = if used { Stroke::new(THICK, t.palette.accent) } else { Stroke::new(HAIRLINE, t.palette.line) };
    if beside {
        ui.painter().vline(edge.center().x, edge.y_range(), line);
    } else {
        ui.painter().hline(edge.x_range(), edge.center().y, line);
    }
}

/// The parts of a [`Split`] that is being drawn. The first call to [`pane`](Self::pane) fills the first, and the next the second.
pub struct SplitPanes<'a> {
    ui: &'a mut Ui,
    t: &'a Arc<Theme>,
    id: Id,
    scrolls: bool,
    rects: [Rect; 2],
    next: usize,
}

impl SplitPanes<'_> {
    /// Fills a part, and returns what `contents` returns. There is no room for a third.
    pub fn pane<R>(&mut self, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let rect = self.rects.get(self.next).copied().unwrap_or(Rect::from_min_size(self.rects[1].max, egui::Vec2::ZERO));
        let layout = egui::Layout::top_down(egui::Align::Min);
        let inside = UiBuilder::new().scope_id(self.id.with(self.next)).max_rect(rect).layout(layout);
        self.next += 1;
        let mut ui = self.ui.new_child(inside);
        // Room for the line around what has the keyboard, but not beyond the split itself.
        ui.shrink_clip_rect(rect.expand(self.t.scaled(EDGE) / 3.0));
        if !self.scrolls {
            return contents(&mut ui);
        }
        ScrollArea::vertical().auto_shrink(false).show(&mut ui, contents).inner
    }
}
