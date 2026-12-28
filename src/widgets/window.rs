//! The parts of a window: bars and sidebars along its edges, and the page between them.

use crate::theme::{Overrides, Theme, theme, theme_scope};
use egui::{Align, Context, Frame, Id, Layout, Margin, Panel, Rect, ScrollArea, Stroke, Ui, vec2};
use std::sync::Arc;

/// Draws something along an edge of the window, `line` being where it meets the rest, with the theme `t` inside.
pub(super) fn edge<R>(
    panel: Panel,
    ui: &mut Ui,
    open: Option<&mut bool>,
    t: &Arc<Theme>,
    line: Side,
    contents: impl FnOnce(&mut Ui) -> R,
) -> Option<(R, Rect)> {
    let panel = panel.frame(Frame::NONE.fill(t.card_fill())).show_separator_line(false);
    let inside = |ui: &mut Ui| theme_scope(ui, |_| Theme::clone(t), contents);
    let out = match open {
        Some(open) => panel.show_collapsible(ui, open, inside)?,
        None => panel.show(ui, inside),
    };
    let rect = out.response.rect;
    // Without borders, the fill alone sets it apart.
    if t.style.border > 0.0 {
        let stroke = Stroke::new(t.style.border, t.palette.line);
        let half = t.style.border / 2.0;
        match line {
            Side::Left => ui.painter().vline(rect.left() + half, rect.y_range(), stroke),
            Side::Right => ui.painter().vline(rect.right() - half, rect.y_range(), stroke),
            Side::Top => ui.painter().hline(rect.x_range(), rect.top() + half, stroke),
            Side::Bottom => ui.painter().hline(rect.x_range(), rect.bottom() - half, stroke),
        };
    }
    Some((out.inner, rect))
}

/// A side of something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// A bar along the bottom of the window, for anything worth seeing at all times. Draw it before the [`Page`], which takes what is
/// left. Notices stay above it.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, progress: f32) {
/// use egui::{Align, Layout};
/// use viewr::{Progress, StatusBar};
///
/// StatusBar::new().show(ui, |ui| {
///     ui.label("Ready");
///     ui.separator();
///     ui.label("3 files");
///     // From the right:
///     ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
///         ui.label("UTF-8");
///         Progress::new(progress).width(120.0).show(ui);
///     });
/// });
/// # }
/// ```
#[derive(Debug, Clone, Default)]
pub struct StatusBar {
    over: Overrides,
}

component!(container [] StatusBar);

impl StatusBar {
    /// A status bar.
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws the bar, and returns what `contents` returns. Components in it stand side by side, and it grows with the tallest.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let t = self.over.on(theme(ui));
        let (out, rect) = edge(Panel::bottom("viewr.status_bar").resizable(false), ui, None, &t, Side::Top, |ui| {
            Frame::NONE.inner_margin(Margin::symmetric(12, 3)).show(ui, |ui| {
                let row = vec2(ui.available_width(), (t.text_size * 1.3).ceil() + 2.0);
                ui.spacing_mut().interact_size.y = row.y;
                // Words are quieter here than on the page.
                ui.visuals_mut().widgets.noninteractive.fg_stroke.color = t.palette.muted;
                ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), contents).inner
            })
        })
        .expect("a bar that cannot be closed");
        let (id, bar) = (bar_id(ui.ctx()), (ui.ctx().cumulative_frame_nr(), rect.top()));
        ui.data_mut(|d| d.insert_temp(id, bar));
        out.inner
    }
}

fn bar_id(ctx: &Context) -> Id {
    Id::unique(("viewr.status_bar", ctx.viewport_id()))
}

/// Where the free part of the window ends: at the status bar when there is one.
pub(super) fn bottom(ctx: &Context) -> f32 {
    let (window, id, now) = (ctx.content_rect().bottom(), bar_id(ctx), ctx.cumulative_frame_nr());
    let bar = ctx.data(|d| d.get_temp::<(u64, f32)>(id));
    bar.filter(|(frame, _)| frame + 1 >= now).map_or(window, |(_, top)| top.min(window))
}

/// A column along the left or right side of the window, such as for navigation or settings. Draw it before the [`Page`], which
/// takes what is left. What does not fit is scrolled.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, open: &mut bool) {
/// viewr::Sidebar::left("files").open(open).show(ui, |ui| ui.label("…"));
/// # }
/// ```
#[derive(Debug)]
pub struct Sidebar<'a> {
    id: Id,
    side: Side,
    width: f32,
    open: Option<&'a mut bool>,
    over: Overrides,
}

component!(container ['a] Sidebar<'a>);

impl<'a> Sidebar<'a> {
    /// A sidebar on the left. The id tells it from others and keeps its width.
    pub fn left(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self::on(Side::Left, id)
    }
    /// A sidebar on the right. The id tells it from others and keeps its width.
    pub fn right(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self::on(Side::Right, id)
    }
    fn on(side: Side, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::unique(("viewr.sidebar", id)), side, width: 220.0, open: None, over: Overrides::default() }
    }
    /// The width in points, until the user drags its edge.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// Whether it is open. It slides in and out when this changes, and the user can close it by dragging its edge.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Draws the sidebar. Returns what `contents` returns, unless it is closed.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let Self { id, side, width, open, over } = self;
        let t = over.on(theme(ui));
        let width = if width.is_finite() { width.max(80.0) } else { 220.0 };
        let (panel, line) = if side == Side::Left { (Panel::left(id), Side::Right) } else { (Panel::right(id), Side::Left) };
        let panel = panel.resizable(true).drag_to_open(false).default_size(width).min_size(80.0);
        edge(panel, ui, open, &t, line, |ui| scrolled(ui, &t, id, contents)).map(|(out, _)| out)
    }
}

/// Contents that scroll, with the bar at the edge rather than beside them.
fn scrolled<R>(ui: &mut Ui, t: &Theme, id: Id, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let area = ScrollArea::vertical().id_salt(id).auto_shrink(false);
    area.show(ui, |ui| margin(ui, t, contents)).inner
}

fn margin<R>(ui: &mut Ui, t: &Theme, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let margin = Margin::same(t.card_padding().clamp(0.0, 127.0) as i8);
    let page = |ui: &mut Ui| {
        ui.set_width(ui.available_width());
        contents(ui)
    };
    Frame::NONE.inner_margin(margin).show(ui, page).inner
}

/// What is left of the window between the bars and sidebars, in the colour of the theme and with space around its contents.
///
/// ```
/// # struct App { sidebar: bool }
/// # impl App {
/// # fn menus(&mut self, ui: &mut egui::Ui) {}
/// # fn files(&mut self, ui: &mut egui::Ui) {}
/// # fn contents(&mut self, ui: &mut egui::Ui) {}
/// // A whole window. The bars and sidebars come first, from the outside in.
/// fn ui(&mut self, ui: &mut egui::Ui) {
///     use viewr::{MenuBar, Page, Sidebar, StatusBar, show_notices};
///
///     MenuBar::new().docked().show(ui, |ui| self.menus(ui));
///     StatusBar::new().show(ui, |ui| ui.label("Ready"));
///     Sidebar::left("files").show(ui, |ui| self.files(ui));
///     Page::new().show(ui, |ui| self.contents(ui));
///     show_notices(ui);
/// }
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Page {
    scrolls: bool,
    over: Overrides,
}

component!(container [] Page);

impl Default for Page {
    fn default() -> Self {
        Self::new()
    }
}

impl Page {
    /// A page that scrolls when its contents do not fit.
    pub fn new() -> Self {
        Self { scrolls: true, over: Overrides::default() }
    }
    /// Keeps the page in place, for contents that fill it and scroll by themselves, such as one long table.
    pub fn fixed(mut self) -> Self {
        self.scrolls = false;
        self
    }

    /// Draws the page, and returns what `contents` returns.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let Self { scrolls, over } = self;
        let t = over.on(theme(ui));
        let page = egui::CentralPanel::no_frame().frame(Frame::NONE.fill(t.palette.bg));
        let inside = |ui: &mut Ui| {
            if scrolls { scrolled(ui, &t, Id::unique("viewr.page"), contents) } else { margin(ui, &t, contents) }
        };
        page.show(ui, |ui| theme_scope(ui, |_| Theme::clone(&t), inside)).inner
    }
}
