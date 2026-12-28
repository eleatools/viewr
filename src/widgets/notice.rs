//! Short messages in the corner of the window that go away by themselves.

use super::{
    status::{Status, cross},
    window::bottom,
};
use crate::theme::theme;
use egui::{
    Area, Context, CursorIcon, Id, LayerId, Order, Rect, Sense, Ui, ViewportId, WidgetInfo, accesskit, pos2, text::LayoutJob, vec2,
};
use std::time::Duration;

/// The most shown at once.
const SHOWN: usize = 4;
/// Space between a notice and the edges of the window.
const EDGE: f32 = 16.0;
/// Space between two notices.
const GAP: f32 = 8.0;
/// The seconds a notice stays after the pointer has left it.
const AFTER: f64 = 2.0;

#[derive(Clone)]
struct Notice {
    id: u64,
    status: Status,
    text: String,
    window: ViewportId,
    /// Set when it is first drawn: a program that sleeps between frames does not know the time when it is given.
    ends: Option<f64>,
}

#[derive(Clone, Default)]
struct Notices {
    list: Vec<Notice>,
    next: u64,
    /// The window in which the pointer is on them, where they wait.
    held: Option<ViewportId>,
}

impl Notices {
    fn change<R>(ctx: &Context, change: impl FnOnce(&mut Self) -> R) -> R {
        ctx.data_mut(|d| change(d.get_temp_mut_or_default::<Self>(Id::unique("viewr.notices"))))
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
/// At most four are shown, and the oldest makes room. Use a [`Dialog`](crate::Dialog) for what must not be missed.
pub fn notify(ctx: &Context, status: Status, text: impl Into<String>) {
    let (text, window) = (text.into(), ctx.viewport_id());
    Notices::change(ctx, |n| {
        // The same message again takes the place of the first.
        n.list.retain(|o| o.window != window || o.status != status || o.text != text);
        n.next += 1;
        n.list.push(Notice { id: n.next, status, text, window, ends: None });
        if n.list.iter().filter(|o| o.window == window).count() > SHOWN
            && let Some(oldest) = n.list.iter().position(|o| o.window == window)
        {
            n.list.remove(oldest);
        }
    });
    ctx.request_repaint();
}

fn seconds(status: Status, text: &str) -> f64 {
    let least = match status {
        Status::Info | Status::Ok => 4.0,
        Status::Warn => 7.0,
        Status::Error => 12.0,
    };
    // The time it takes to read.
    (text.chars().count() as f64 * 0.07).max(least)
}

/// Draws the messages given to [`notify`], in the theme that applies here. Call it once in every frame, in each window that is to
/// have them; where in the frame makes no difference.
pub fn show_notices(ui: &Ui) {
    let (ctx, window) = (ui.ctx(), ui.ctx().viewport_id());
    let now = ctx.input(|i| i.time);
    let (list, new) = Notices::change(ctx, |n| {
        let (held, mut new) = (n.held == Some(window), false);
        n.list.retain(|o| o.window != window || held || o.ends.is_none_or(|ends| ends > now));
        for o in n.list.iter_mut().filter(|o| o.window == window && o.ends.is_none()) {
            o.ends = Some(now + seconds(o.status, &o.text));
            new = true;
        }
        (n.list.iter().filter(|o| o.window == window).cloned().collect::<Vec<_>>(), new)
    });
    if list.is_empty() {
        return;
    }

    let (t, corner) = (theme(ui), (pos2(ctx.content_rect().right(), bottom(ctx)) - vec2(EDGE, EDGE)).floor());
    let (pad, symbol, close) = (vec2(12.0, 10.0), t.text_size * 1.2, 12.0);
    let width = (ctx.content_rect().width() - 2.0 * EDGE).clamp(120.0, 340.0).floor();
    let left = pad.x + symbol + 8.0;
    // Placed from the bottom up, by sizes known beforehand, so that they never jump.
    let mut bottom = corner.y;
    let mut placed = Vec::new();
    for notice in list.iter().rev() {
        let mut job = LayoutJob::simple(notice.text.clone(), t.text_font(), t.palette.text, width - left - pad.x - close - 6.0);
        job.wrap.max_rows = 8;
        let text = ui.painter().layout_job(job);
        let height = (text.size().y.max(symbol) + 2.0 * pad.y).ceil();
        placed.push((notice, text, Rect::from_min_max(pos2(corner.x - width, bottom - height), pos2(corner.x, bottom))));
        bottom -= height + GAP;
    }

    // Under the dialogs, so that a notice never covers their buttons.
    let id = Id::unique("viewr.notices");
    let area = Area::new(id).order(Order::Middle).fixed_pos(pos2(corner.x - width, bottom + GAP)).constrain(false);
    let (mut sent, mut held) = (None, false);
    area.show(ctx, |ui| {
        for (notice, text, rect) in placed.into_iter().rev() {
            let r = ui.interact(rect, id.with(notice.id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            ui.expand_to_include_rect(rect);
            let urgent = matches!(notice.status, Status::Warn | Status::Error);
            r.widget_info(|| WidgetInfo::labeled(if urgent { egui::Role::Alert } else { egui::Role::Status }, true, &notice.text));
            let live = if urgent { accesskit::Live::Assertive } else { accesskit::Live::Polite };
            ctx.accesskit_node_builder(r.id, |node| node.set_live(live));
            let color = notice.status.color(&t);
            let first = rect.top() + pad.y + symbol / 2.0;
            let painter = ui.painter();
            painter.add(t.floating(rect));
            painter.add(notice.status.symbol(pos2(rect.left() + pad.x + symbol / 2.0, first), symbol, color));
            painter.galley(rect.min + vec2(left, pad.y), text, t.palette.text);
            let mark = if r.hovered() { t.palette.text } else { t.palette.muted };
            painter.add(cross(pos2(rect.right() - pad.x - close / 2.0, first), mark));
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

    let next = Notices::change(ctx, |n| {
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
    {
        ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.0)));
    }
}
