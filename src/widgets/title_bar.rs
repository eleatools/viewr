//! A title bar drawn by the app, for a window that has none from the system.

use super::{
    marks::{WindowMark, window_mark},
    menu::bar,
    window::{Side, docked, edge},
};
use crate::theme::{HAIRLINE, Overrides, Theme, theme, usable};
use egui::{
    Align, Area, Color32, Context, CursorIcon, Id, LayerId, Order, Panel, PointerButton, Pos2, Rect, ResizeDirection, Role, Sense, Stroke,
    StrokeKind, Ui, ViewportCommand, WidgetInfo, pos2, text::LayoutJob, vec2,
};

/// Space above and below what is in the bar, beside it, and between the title and the rest.
const INSET: f32 = 3.0;
const PAD: f32 = 8.0;
const GAP: f32 = 12.0;
/// The width of a button.
const BUTTON: f32 = 38.0;
/// How strongly a button shows under the pointer.
const LIT: f32 = 0.12;
/// The least room a title is shown in.
const LEAST: f32 = 40.0;
/// How wide the edges are that resize the window, and how far along them the corners reach.
const GRIP: f32 = 4.0;
const CORNER: f32 = 14.0;

/// A button of a [`TitleBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WindowButton {
    /// Hides the window until it is chosen again.
    Minimize,
    /// Fills the screen with the window, or gives it back the size it had.
    Maximize,
    /// Asks the window to close, as the button of the system does.
    Close,
}

/// A title bar in the theme of the app, in place of the system's. It has the title, the buttons of the window and components of
/// your own, such as menus. Dragging it moves the window, a double click on it maximizes, and the edges of the window resize it.
///
/// Open the window without the system's bar, and draw this one before everything else:
///
/// ```no_run
/// # struct App;
/// # impl eframe::App for App {
/// fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
///     use viewr::{Menu, MenuItem, TitleBar};
///     TitleBar::new("My app").show(ui, |ui| {
///         Menu::new("File").show(ui, |ui| MenuItem::new("Open…").show(ui));
///     });
///     // Then the other bars, the sidebars and the page.
/// }
/// # }
///
/// let viewport = egui::ViewportBuilder::default().with_decorations(false);
/// let options = eframe::NativeOptions { viewport, ..Default::default() };
/// # let _ = options;
/// ```
///
/// To ask before closing, look for `ui.input(|i| i.viewport().close_requested())` and send `ViewportCommand::CancelClose`, as with
/// the system's bar.
#[derive(Debug, Clone)]
pub struct TitleBar {
    title: String,
    at: Align,
    buttons: Vec<WindowButton>,
    left: bool,
    height: Option<f32>,
    resizable: bool,
    over: Overrides,
}

component!(container [] TitleBar);

impl TitleBar {
    /// A bar with this title in the middle, and the buttons to minimize, maximize and close on the right.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            at: Align::Center,
            buttons: vec![WindowButton::Minimize, WindowButton::Maximize, WindowButton::Close],
            left: false,
            height: None,
            resizable: true,
            over: Overrides::default(),
        }
    }
    /// Where the title is: before the components in the bar, in the middle of the window, or at the end of the bar.
    pub fn title_at(mut self, at: Align) -> Self {
        self.at = at;
        self
    }
    /// The buttons there are, from the left. Without [`Maximize`](WindowButton::Maximize), a double click does nothing either.
    pub fn buttons(mut self, buttons: &[WindowButton]) -> Self {
        self.buttons = buttons.to_vec();
        self
    }
    /// Puts the buttons on the left, as is usual on macOS.
    pub fn buttons_left(mut self) -> Self {
        self.left = true;
        self
    }
    /// The height in points. Without it, there is room for the controls of the theme.
    pub fn height(mut self, height: f32) -> Self {
        self.height = usable(height);
        self
    }
    /// Whether the edges of the window resize it. Switch this off for a window that has a fixed size.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Draws the bar along the top of the window, and returns what `contents` returns. Components in it stand side by side, and
    /// menus work as in a [`MenuBar`](crate::MenuBar).
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let t = self.over.clone().on(theme(ui));
        let ctx = ui.ctx().clone();
        let id = Id::unique(("viewr.title_bar", ctx.viewport_id()));
        let height = self.height.unwrap_or_else(|| t.control_height() + 2.0 * t.scaled(INSET));
        // Behind a dialog the window can still be moved and closed, so that part of the bar goes in front.
        let behind = !ctx.memory(|m| m.allows_interaction(ui.layer_id()));

        let panel = Panel::top("viewr.title_bar").resizable(false).exact_size(height);
        let (out, rect) = edge(panel, ui, None, &t, Side::Bottom, |ui| {
            let rect = ui.max_rect();
            if !behind {
                self.drag(ui, id, rect);
            }
            let buttons = self.buttons_rect(&t, rect);
            if !behind {
                self.controls(ui, &t, id, buttons);
            }
            self.inside(ui, &t, rect, buttons, contents)
        })
        .expect("a bar that cannot be closed");
        if behind {
            let area = Area::new(id.with("front")).order(Order::Debug).fixed_pos(rect.min).constrain(false);
            area.show(&ctx, |ui| {
                ui.expand_to_include_rect(rect);
                self.drag(ui, id, rect);
                self.controls(ui, &t, id, self.buttons_rect(&t, rect));
            });
        }
        docked(&ctx, Side::Top, rect.bottom());

        let filled = ctx.input(|i| i.viewport().maximized == Some(true) || i.viewport().fullscreen == Some(true));
        if !filled {
            let window = ctx.content_rect();
            // Without a frame of the system, nothing else sets the window apart from one behind it.
            let front = ctx.layer_painter(LayerId::new(Order::Foreground, id.with("frame")));
            front.rect_stroke(window, 0.0, Stroke::new(HAIRLINE, t.palette.line), StrokeKind::Inside);
            if self.resizable {
                edges(&ctx, id, window);
            }
        }
        out
    }

    /// Moves the window. Whatever is drawn on it after this takes the pointer first.
    fn drag(&self, ui: &Ui, id: Id, rect: Rect) {
        // It takes the pointer but not the keyboard, as the system's bar.
        let r = ui.interact(rect, id.with("drag"), Sense::CLICK | Sense::DRAG);
        if r.double_clicked_by(PointerButton::Primary) && self.buttons.contains(&WindowButton::Maximize) {
            maximize(ui.ctx());
        } else if r.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            // From here on the system has the pointer, and may never tell that the button was released.
            ui.ctx().stop_dragging();
        }
    }

    fn buttons_rect(&self, t: &Theme, bar: Rect) -> Rect {
        let width = (self.buttons.len() as f32 * t.scaled(BUTTON).round()).min(bar.width());
        if self.left { bar.with_max_x(bar.left() + width) } else { bar.with_min_x(bar.right() - width) }
    }

    fn controls(&self, ui: &Ui, t: &Theme, id: Id, rect: Rect) {
        let (ctx, p) = (ui.ctx(), &t.palette);
        let width = rect.width() / self.buttons.len().max(1) as f32;
        for (i, button) in self.buttons.iter().enumerate() {
            let left = rect.left() + i as f32 * width;
            // Up to the edge of the window, so that it is found without looking.
            let place = Rect::from_x_y_ranges(left..=left + width, rect.y_range());
            let r = ui.interact(place, id.with(("button", i)), Sense::CLICK);
            let maximized = ctx.input(|i| i.viewport().maximized == Some(true));
            let (name, mark) = match button {
                WindowButton::Minimize => ("Minimize", WindowMark::Minimize),
                WindowButton::Maximize if maximized => ("Restore", WindowMark::Restore),
                WindowButton::Maximize => ("Maximize", WindowMark::Maximize),
                WindowButton::Close => ("Close", WindowMark::Close),
            };
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
            let lit = t.lit(ui, r.id, r.hovered()).min(1.0);
            let (fill, color) = if *button == WindowButton::Close {
                (p.error.gamma_multiply(lit), if lit > 0.5 { crate::theme::readable_on(p.error) } else { p.text })
            } else {
                (p.text.gamma_multiply(LIT * lit), p.text)
            };
            let face = place.shrink(t.scaled(INSET).min(width / 2.0).min(place.height() / 2.0));
            ui.painter().add(t.surface(face, t.style.corner, fill, Stroke::NONE));
            ui.painter().add(window_mark(t, face.center(), mark, color));
            if r.clicked() {
                match button {
                    WindowButton::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                    WindowButton::Maximize => maximize(ctx),
                    WindowButton::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                }
            }
        }
    }

    /// The title and the components in the bar.
    fn inside<R>(&self, ui: &mut Ui, t: &Theme, rect: Rect, buttons: Rect, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let (pad, gap) = (t.scaled(PAD), t.scaled(GAP));
        let free = if self.left { rect.with_min_x(buttons.right()) } else { rect.with_max_x(buttons.left()) };
        let (mut left, mut right) = (free.left() + pad, (free.right() - pad).max(free.left() + pad));
        let title = |ui: &Ui, from: f32, to: f32| {
            let room = to - from;
            if self.title.is_empty() || room < t.scaled(LEAST) {
                return 0.0;
            }
            let active = ui.input(|i| i.viewport().focused != Some(false));
            let color = if active { t.palette.text } else { t.palette.muted };
            let mut job = LayoutJob::simple_singleline(t.caption(&self.title), t.caption_font(), color);
            (job.wrap.max_width, job.wrap.max_rows, job.wrap.break_anywhere) = (room, 1, true);
            let text = ui.painter().layout_job(job);
            let size = text.size();
            let x = match self.at {
                Align::Min => from,
                Align::Center => (rect.center().x - size.x / 2.0).clamp(from, (to - size.x).max(from)),
                Align::Max => to - size.x,
            };
            ui.painter().galley(pos2(x.round(), rect.center().y - size.y / 2.0), text, Color32::PLACEHOLDER);
            size.x + gap
        };
        match self.at {
            Align::Min => left += title(ui, left, right),
            Align::Max => right -= title(ui, left, right),
            Align::Center => {}
        }
        let place = Rect::from_x_y_ranges(left.min(right)..=right, rect.y_range());
        let mut used = left;
        let out = bar(ui, t, place, |ui| {
            // Text in the bar moves the window and is not selected.
            ui.style_mut().interaction.selectable_labels = false;
            let out = contents(ui);
            used = ui.min_rect().right();
            out
        });
        if self.at == Align::Center {
            // In the middle of the window, or beside the components when they reach that far.
            title(ui, if used > left { used + gap } else { left }, right);
        }
        out
    }
}

fn maximize(ctx: &Context) {
    let maximized = ctx.input(|i| i.viewport().maximized == Some(true));
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
}

/// Lets the edges and corners of the window resize it, also in front of everything else.
fn edges(ctx: &Context, id: Id, window: Rect) {
    let sides = [
        window.with_max_y(window.top() + GRIP),
        window.with_min_y(window.bottom() - GRIP),
        window.with_max_x(window.left() + GRIP),
        window.with_min_x(window.right() - GRIP),
    ];
    for (i, rect) in sides.into_iter().enumerate() {
        let area = Area::new(id.with(("edge", i))).order(Order::Debug).fixed_pos(rect.min).constrain(false);
        // Above the bar that goes in front of a dialog too.
        ctx.move_to_top(area.layer());
        area.show(ctx, |ui| {
            let r = ui.allocate_exact_size(vec2(rect.width(), rect.height()), Sense::DRAG).1;
            let Some((direction, cursor)) = ctx.pointer_latest_pos().and_then(|at| toward(window, at)) else { return };
            let r = r.on_hover_and_drag_cursor(cursor);
            if r.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
                ctx.stop_dragging();
            }
        });
    }
}

/// The way the window grows when it is dragged at this place on its edge.
fn toward(window: Rect, at: Pos2) -> Option<(ResizeDirection, CursorIcon)> {
    let (left, right) = (at.x - window.left(), window.right() - at.x);
    let (top, bottom) = (at.y - window.top(), window.bottom() - at.y);
    if left.min(right).min(top).min(bottom) > GRIP {
        return None;
    }
    // Near a corner the edges on both sides of it count.
    let near = |distance: f32, across: f32| distance <= GRIP || (distance <= CORNER && across <= GRIP);
    let (up_down, sideways) = (top.min(bottom), left.min(right));
    let (north, south) = (top <= bottom && near(top, sideways), bottom < top && near(bottom, sideways));
    let (west, east) = (left <= right && near(left, up_down), right < left && near(right, up_down));
    Some(match (north, south, west, east) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        (true, _, _, true) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        (_, true, true, _) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (ResizeDirection::North, CursorIcon::ResizeNorth),
        (_, true, ..) => (ResizeDirection::South, CursorIcon::ResizeSouth),
        (_, _, true, _) => (ResizeDirection::West, CursorIcon::ResizeWest),
        _ => (ResizeDirection::East, CursorIcon::ResizeEast),
    })
}
