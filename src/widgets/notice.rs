//! Short messages in the corner of the window that go away by themselves.

use super::{
    marks::{cross, symbol},
    status::Status,
    window::free,
};
use crate::theme::{Overrides, Theme, theme};
use egui::{
    Align, Align2, Area, Context, CursorIcon, Id, LayerId, Order, Rect, Sense, Ui, Vec2, ViewportId, WidgetInfo, accesskit, pos2,
    text::LayoutJob, vec2,
};
use std::time::Duration;

/// The most shown at once, and the most kept in a window that does not show them.
const SHOWN: usize = 4;
const KEPT: usize = 100;
/// Space between a notice and the edges of the window.
const EDGE: f32 = 16.0;
/// Space between two notices.
const GAP: f32 = 8.0;
/// The seconds a notice stays after the pointer has left it.
const AFTER: f64 = 2.0;
/// The seconds a notice stays: for what is good to know, a warning and an error, and the time it takes to read a character.
const BRIEF: f64 = 4.0;
const LONGER: f64 = 7.0;
const LONGEST: f64 = 12.0;
const READING: f64 = 0.07;
/// Space around the contents, after the symbol and before the cross.
const PAD: Vec2 = vec2(12.0, 10.0);
const AFTER_SYMBOL: f32 = 8.0;
const BEFORE_CROSS: f32 = 6.0;
/// The size of the symbol, as a part of ordinary text, and the space for the cross.
const SYMBOL: f32 = 1.2;
const CROSS: f32 = 12.0;
/// The least width, in a window with no room for more, and the most lines of text.
const NARROWEST: f32 = 120.0;
const LINES: usize = 8;

#[derive(Clone)]
struct Notice {
    id: u64,
    status: Status,
    text: String,
    window: ViewportId,
    /// Set when it is first drawn: a program that sleeps between frames does not know the time when it is given.
    ends: Option<f64>,
}

/// The notices of every window.
#[derive(Clone, Default)]
struct Queue {
    list: Vec<Notice>,
    next: u64,
    /// The window in which the pointer is on them, where they wait.
    held: Option<ViewportId>,
}

impl Queue {
    fn change<R>(ctx: &Context, change: impl FnOnce(&mut Self) -> R) -> R {
        ctx.data_mut(|d| change(d.get_temp_mut_or_default::<Self>(Id::unique("viewr.notices"))))
    }
    /// Leaves the newest of a window.
    fn trim(&mut self, window: ViewportId, most: usize) {
        let mut over = self.list.iter().filter(|o| o.window == window).count().saturating_sub(most);
        self.list.retain(|o| {
            let drop = over > 0 && o.window == window;
            over -= usize::from(drop);
            !drop
        });
    }
}

/// Shows a message in the corner of the window for a few seconds: longer for a warning, an error or a long text, and for as
/// long as the pointer is on it. A click sends it away.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// if viewr::Button::new("Save").show(ui).clicked() {
///     viewr::notify(ui.ctx(), viewr::Status::Ok, "Saved");
/// }
///
/// // Once in every frame, for all of them:
/// viewr::show_notices(ui);
/// # }
/// ```
///
/// It can be called from anywhere, also from another thread with a clone of the context.
/// At most four are shown, and the oldest makes room; [`Notices`] can change this, how long they stay and where they are. Use a
/// [`Dialog`](crate::Dialog) for what must not be missed.
pub fn notify(ctx: &Context, status: Status, text: impl Into<String>) {
    let (text, window) = (text.into(), ctx.viewport_id());
    Queue::change(ctx, |n| {
        // The same message again takes the place of the first.
        n.list.retain(|o| o.window != window || o.status != status || o.text != text);
        n.next += 1;
        n.list.push(Notice { id: n.next, status, text, window, ends: None });
        n.trim(window, KEPT);
    });
    ctx.request_repaint();
}

fn seconds(status: Status, text: &str) -> f64 {
    let least = match status {
        Status::Info | Status::Ok => BRIEF,
        Status::Warn => LONGER,
        Status::Error => LONGEST,
    };
    // The time it takes to read.
    (text.chars().count() as f64 * READING).max(least)
}

/// Draws the messages given to [`notify`], in the theme that applies here. Call it once in every frame, in each window that is to
/// have them; where in the frame makes no difference.
pub fn show_notices(ui: &Ui) {
    Notices::new().show(ui);
}

/// How the messages given to [`notify`] are shown, where [`show_notices`] does not suit:
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Notices, Status};
///
/// // Once in every frame. Errors stay until they are clicked.
/// Notices::new().corner(egui::Align2::RIGHT_TOP).most(6).time(Status::Error, f64::INFINITY).show(ui);
/// # }
/// ```
///
/// Their width is in the [`Sizes`](crate::Sizes) of the theme.
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Notices {
    most: usize,
    corner: Align2,
    times: [Option<f64>; 4],
    over: Overrides,
}

component!(container [] Notices);

impl Default for Notices {
    fn default() -> Self {
        Self::new()
    }
}

impl Notices {
    /// The messages at the bottom right, at most four at once.
    pub fn new() -> Self {
        Self { most: SHOWN, corner: Align2::RIGHT_BOTTOM, times: [None; 4], over: Overrides::default() }
    }
    /// The most shown at once. When there are more, the oldest makes room.
    pub fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }
    /// Where they are: at the top or the bottom, on the left, in the middle or on the right. The newest is nearest to the edge.
    pub fn corner(mut self, corner: Align2) -> Self {
        self.corner = corner;
        self
    }
    /// How many seconds a message with this status stays, however long its text is. `f64::INFINITY` keeps it until it is clicked.
    pub fn time(mut self, status: Status, seconds: f64) -> Self {
        self.times[status as usize] = (seconds >= 0.0).then_some(seconds);
        self
    }

    /// Draws them. Call it once in every frame, in each window that is to have them.
    pub fn show(self, ui: &Ui) {
        let t = self.over.clone().on(theme(ui));
        self.draw(ui, &t);
    }

    fn draw(&self, ui: &Ui, t: &Theme) {
        let (ctx, window) = (ui.ctx(), ui.ctx().viewport_id());
        let now = ctx.input(|i| i.time);
        let (list, new) = Queue::change(ctx, |n| {
            let (held, mut new) = (n.held == Some(window), false);
            n.list.retain(|o| o.window != window || held || o.ends.is_none_or(|ends| ends > now));
            n.trim(window, self.most);
            for o in n.list.iter_mut().filter(|o| o.window == window && o.ends.is_none()) {
                o.ends = Some(now + self.times[o.status as usize].unwrap_or_else(|| seconds(o.status, &o.text)));
                new = true;
            }
            (n.list.iter().filter(|o| o.window == window).cloned().collect::<Vec<_>>(), new)
        });
        if list.is_empty() {
            return;
        }

        let room = free(ctx).shrink(EDGE);
        let (pad, sign, close) = (PAD * t.scaled(1.0), t.text_size * SYMBOL, t.scaled(CROSS));
        let width = room.width().min(t.size(|s| s.notice_width)).max(NARROWEST).floor();
        let x = match self.corner.x() {
            Align::Min => room.left(),
            Align::Center => room.center().x - width / 2.0,
            Align::Max => room.right().floor() - width,
        };
        let left = pad.x + sign + t.scaled(AFTER_SYMBOL);
        // Placed from the edge on, by sizes known beforehand, so that they never jump.
        let (x, down) = (x.floor(), self.corner.y() == Align::Min);
        let mut y = if down { room.top().ceil() } else { room.bottom().floor() };
        let mut placed = Vec::new();
        for notice in list.iter().rev() {
            let mut job = LayoutJob::simple(
                notice.text.clone(),
                t.text_font(),
                t.palette.text,
                width - left - pad.x - close - t.scaled(BEFORE_CROSS),
            );
            job.wrap.max_rows = LINES;
            let text = ui.painter().layout_job(job);
            let height = (text.size().y.max(sign) + 2.0 * pad.y).ceil();
            let top = if down { y } else { y - height };
            placed.push((notice, text, Rect::from_min_size(pos2(x, top), vec2(width, height))));
            y = if down { top + height + GAP } else { top - GAP };
        }

        // Under the dialogs, so that a notice never covers their buttons.
        let id = Id::unique("viewr.notices");
        let area = Area::new(id)
            .order(Order::Middle)
            .fixed_pos(placed.iter().fold(pos2(x, f32::INFINITY), |at, (_, _, rect)| at.min(rect.min)))
            .constrain(false);
        let (mut sent, mut held) = (None, false);
        area.show(ctx, |ui| {
            for (notice, text, rect) in placed.into_iter().rev() {
                let r = ui.interact(rect, id.with(notice.id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                ui.expand_to_include_rect(rect);
                let urgent = matches!(notice.status, Status::Warn | Status::Error);
                r.widget_info(|| WidgetInfo::labeled(if urgent { egui::Role::Alert } else { egui::Role::Status }, true, &notice.text));
                let live = if urgent { accesskit::Live::Assertive } else { accesskit::Live::Polite };
                ctx.accesskit_node_builder(r.id, |node| node.set_live(live));
                let color = notice.status.color(t);
                let first = rect.top() + pad.y + sign / 2.0;
                let painter = ui.painter();
                painter.add(t.floating(rect));
                painter.add(symbol(notice.status, pos2(rect.left() + pad.x + sign / 2.0, first), sign, color));
                painter.galley(rect.min + vec2(left, pad.y), text, t.palette.text);
                let mark = if r.hovered() { t.palette.text } else { t.palette.muted };
                painter.add(cross(t, pos2(rect.right() - pad.x - close / 2.0, first), mark));
                held |= r.hovered();
                if r.clicked() {
                    sent = Some(notice.id);
                }
            }
        });
        if new {
            // Above egui's windows, which are on the same level.
            ctx.move_to_top(LayerId::new(Order::Middle, id));
        }

        let next = Queue::change(ctx, |n| {
            n.list.retain(|o| Some(o.id) != sent);
            if held {
                n.held = Some(window);
            } else if n.held == Some(window) {
                n.held = None;
            }
            let own = n.list.iter_mut().filter(|o| o.window == window).filter_map(|o| o.ends.as_mut());
            own.map(|ends| {
                if held {
                    *ends = ends.max(now + AFTER);
                }
                *ends - now
            })
            .reduce(f64::min)
        });
        if sent.is_some() {
            ctx.request_repaint();
        } else if let Some(next) = next
        && !held
        // Not for one that stays until it is clicked.
        && let Ok(next) = Duration::try_from_secs_f64(next.max(0.0))
        {
            ctx.request_repaint_after(next);
        }
    }
}
