//! The parts of a window: bars and sidebars along its edges, and the page between them.

use crate::theme::{HAIRLINE, LINE, Overrides, THICK, Theme, margin, mix, theme, theme_scope, usable};
use egui::{Align, Color32, Context, Frame, Id, Layout, Mesh, Panel, Rect, ScrollArea, Shape, Stroke, Ui, Vec2, pos2, vec2};
use std::sync::Arc;

/// Space around the contents of a status bar, and how much higher than a line of text it is inside.
const STATUS_MARGIN: Vec2 = vec2(12.0, 3.0);
const STATUS_ROOM: f32 = 2.0;
/// The narrowest a sidebar can be dragged, unless its own width is less.
const NARROWEST: f32 = 80.0;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
#[must_use = "nothing is drawn without `show`"]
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
            Frame::NONE.inner_margin(margin(t.scaled(STATUS_MARGIN.x), t.scaled(STATUS_MARGIN.y))).show(ui, |ui| {
                let line = (t.text_size * LINE).ceil() + t.scaled(STATUS_ROOM);
                // Words come before a button that is higher, so what makes them line up is the height from the frame before.
                let (id, now) = (ui.scope_id().with("height"), (t.text_size, t.control_height()));
                let known = ui.data(|d| d.get_temp::<((f32, f32), f32)>(id)).filter(|(then, _)| *then == now);
                let row = vec2(ui.available_width(), known.map_or(line, |(_, height)| height.max(line)));
                ui.spacing_mut().interact_size.y = line;
                // Words are quieter here than on the page.
                ui.visuals_mut().widgets.noninteractive.fg_stroke.color = t.palette.muted;
                let shown = ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), contents);
                let height = shown.response.rect.height();
                if height > row.y {
                    ui.data_mut(|d| d.insert_temp(id, (now, height)));
                    ui.ctx().request_repaint();
                }
                shown.inner
            })
        })
        .expect("a bar that cannot be closed");
        docked(ui.ctx(), Side::Bottom, rect);
        out.inner
    }
}

fn bar_id(ctx: &Context, side: Side) -> Id {
    Id::unique(("viewr.docked", side, ctx.viewport_id()))
}

/// Remembers where a bar along this side of the window ends. One inside a part of the window is not along its side.
pub(super) fn docked(ctx: &Context, side: Side, bar: Rect) {
    let free = free(ctx);
    let (beside, at) =
        if side == Side::Top { (bar.top() <= free.top() + 1.0, bar.bottom()) } else { (bar.bottom() >= free.bottom() - 1.0, bar.top()) };
    if !beside {
        return;
    }
    let (id, bar) = (bar_id(ctx, side), (ctx.cumulative_frame_nr(), at));
    ctx.data_mut(|d| d.insert_temp(id, bar));
}

/// The window without the bars along its top and bottom.
pub(super) fn free(ctx: &Context) -> Rect {
    let (mut free, now) = (ctx.content_rect(), ctx.cumulative_frame_nr());
    let bar = |side| {
        let id = bar_id(ctx, side);
        ctx.data(|d| d.get_temp::<(u64, f32)>(id)).filter(|(frame, _)| frame + 1 >= now).map(|(_, at)| at)
    };
    free.min.y = bar(Side::Top).map_or(free.min.y, |at| at.max(free.min.y));
    free.max.y = bar(Side::Bottom).map_or(free.max.y, |at| at.min(free.max.y));
    free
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
#[must_use = "nothing is drawn without `show`"]
pub struct Sidebar<'a> {
    id: Id,
    side: Side,
    width: Option<f32>,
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
        Self { id: Id::unique(("viewr.sidebar", id)), side, width: None, open: None, over: Overrides::default() }
    }
    /// The width in points, instead of the theme's, until the user drags its edge.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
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
        let width = width.unwrap_or_else(|| t.size(|s| s.sidebar_width));
        let (panel, line) = if side == Side::Left { (Panel::left(id), Side::Right) } else { (Panel::right(id), Side::Left) };
        let panel = panel.resizable(true).drag_to_open(false).default_size(width).min_size(NARROWEST.min(width));
        edge(panel, ui, open, &t, line, |ui| scrolled(ui, &t, id, contents)).map(|(out, _)| out)
    }
}

/// Contents that scroll, with the bar at the edge rather than beside them.
fn scrolled<R>(ui: &mut Ui, t: &Theme, id: Id, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let area = ScrollArea::vertical().id_salt(id).auto_shrink(false);
    area.show(ui, |ui| padded(ui, t, contents)).inner
}

fn padded<R>(ui: &mut Ui, t: &Theme, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let margin = margin(t.card_padding(), t.card_padding());
    let page = |ui: &mut Ui| {
        ui.set_width(ui.available_width());
        contents(ui)
    };
    Frame::NONE.inner_margin(margin).show(ui, page).inner
}

/// The least space between the lines or dots of a pattern, and how many dots there are at most.
const CLOSEST: f32 = 8.0;
const DOTS: f32 = 20_000.0;
/// How far lines and dots are from the background to the text.
const GRID: f32 = 0.05;
const DOT: f32 = 0.16;

/// What a [`Page`] can have behind its contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Pattern {
    /// Thin lines across and down.
    Grid,
    /// Small dots.
    Dots,
}

impl Pattern {
    fn paint(self, ui: &Ui, t: &Theme) {
        let rect = ui.max_rect().intersect(ui.clip_rect());
        if !rect.is_positive() || !rect.is_finite() {
            return;
        }
        let far = (rect.area() / DOTS).sqrt();
        let step = t.size(|s| s.pattern).max(CLOSEST).max(far);
        let (pixels, mut mesh) = (ui.pixels_per_point(), Mesh::default());
        // On whole pixels, or some would look thicker than others.
        let sharp = |v: f32| (v * pixels).round() / pixels;
        let places = |from: f32, to: f32| (1..).map(move |i| from + i as f32 * step).take_while(move |at| *at < to).map(sharp);
        let color = |strength: f32| -> Color32 { mix(t.palette.bg, t.palette.text, strength * t.style.pattern_strength) };
        match self {
            Self::Grid => {
                let line = sharp(HAIRLINE).max(1.0 / pixels);
                for x in places(rect.left(), rect.right()) {
                    mesh.add_colored_rect(Rect::from_min_max(pos2(x, rect.top()), pos2(x + line, rect.bottom())), color(GRID));
                }
                for y in places(rect.top(), rect.bottom()) {
                    mesh.add_colored_rect(Rect::from_min_max(pos2(rect.left(), y), pos2(rect.right(), y + line)), color(GRID));
                }
            }
            Self::Dots => {
                let dot = Vec2::splat(sharp(THICK * 0.75).max(1.0 / pixels));
                for y in places(rect.top(), rect.bottom()) {
                    for x in places(rect.left(), rect.right()) {
                        mesh.add_colored_rect(Rect::from_min_size(pos2(x, y), dot), color(DOT));
                    }
                }
            }
        }
        ui.painter().add(Shape::mesh(mesh));
    }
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
#[must_use = "nothing is drawn without `show`"]
pub struct Page {
    scrolls: bool,
    pattern: Option<Pattern>,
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
        Self { scrolls: true, pattern: None, over: Overrides::default() }
    }
    /// Keeps the page in place, for contents that fill it and scroll by themselves, such as one long table.
    pub fn fixed(mut self) -> Self {
        self.scrolls = false;
        self
    }

    /// Draws a faint pattern behind the contents, which stays in place when they scroll. How far apart its lines or dots are is a
    /// [size](crate::Sizes::pattern) of the theme, never below 8 points, and how strongly they show a part of its
    /// [style](crate::Style::pattern_strength).
    pub fn pattern(mut self, pattern: impl Into<Option<Pattern>>) -> Self {
        self.pattern = pattern.into();
        self
    }

    /// Draws the page, and returns what `contents` returns.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let Self { scrolls, pattern, over } = self;
        let t = over.on(theme(ui));
        let page = egui::CentralPanel::no_frame().frame(Frame::NONE.fill(t.palette.bg));
        let inside = |ui: &mut Ui| {
            if let Some(pattern) = pattern {
                pattern.paint(ui, &t);
            }
            if scrolls { scrolled(ui, &t, Id::unique("viewr.page"), contents) } else { padded(ui, &t, contents) }
        };
        page.show(ui, |ui| theme_scope(ui, |_| Theme::clone(&t), inside)).inner
    }
}
