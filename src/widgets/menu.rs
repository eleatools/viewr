//! Lists of actions, and bars of them.

use super::{
    ButtonKind, button,
    marks::{ARROW_ROOM, arrow, tick},
    one_line,
    popup::{Opens, bare, list, list_body},
    window::{Side, docked, edge},
};
use crate::theme::{Overrides, Theme, carry, theme, usable};
use egui::{
    Color32, Id, Layout, Panel, Response, Role, Sense, Stroke, Ui, UiBuilder, UiStackInfo, Vec2, WidgetInfo,
    containers::menu::{MenuConfig, MenuState, SubMenu, is_in_menu},
    pos2, vec2,
};
use std::sync::Arc;

/// Space between a bar and its menus, beside them when the bar is docked, and between them.
const BAR_INSET: f32 = 3.0;
const BAR_PAD: f32 = 8.0;
const BAR_GAP: f32 = 2.0;
/// Space between the arrow of a button and its padding.
const ARROW_IN: f32 = 1.0;
/// Places in a row, from its nearest end: its contents, the middle of a tick and the text after one, and the middle of an arrow.
pub(super) const PAD: f32 = 8.0;
pub(super) const TICK_AT: f32 = 16.0;
pub(super) const AFTER_TICK: f32 = 30.0;
const ARROW_AT: f32 = 13.0;
/// Space between the text and what stands at the end of the row.
pub(super) const BEFORE_KEYS: f32 = 24.0;
const BEFORE_ARROW: f32 = 32.0;
/// Marks what is inside a menu bar, with the place where the bar keeps which of its menus is open.
const BAR: &str = "viewr.menu_bar";

/// A row of menus, such as File, Edit and View along the top of a window. Once one of them is open, moving the pointer to another
/// opens that one.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Menu, MenuBar, MenuItem};
/// MenuBar::new().show(ui, |ui| {
///     Menu::new("File").show(ui, |ui| {
///         MenuItem::new("New").show(ui);
///         // A menu inside a menu opens beside it.
///         Menu::new("Open recent").show(ui, |ui| MenuItem::new("notes.txt").show(ui));
///     });
///     Menu::new("Help").show(ui, |ui| MenuItem::new("About").show(ui));
/// });
/// # }
/// ```
#[derive(Debug, Clone, Default)]
#[must_use = "nothing is drawn without `show`"]
pub struct MenuBar {
    docked: bool,
    pub(super) over: Overrides,
}

component!(container [] MenuBar);

impl MenuBar {
    /// A menu bar.
    pub fn new() -> Self {
        Self::default()
    }
    /// Puts the bar along the top edge of the window, rather than among other components. Draw it before the rest.
    pub fn docked(mut self) -> Self {
        self.docked = true;
        self
    }

    /// Draws the bar across the width there is, and returns what `menus` returns. Other components can stand beside the menus.
    pub fn show<R>(self, ui: &mut Ui, menus: impl FnOnce(&mut Ui) -> R) -> R {
        if self.docked {
            let t = self.over.on(theme(ui));
            let inset = t.scaled(BAR_INSET);
            let panel = Panel::top("viewr.menu_bar").resizable(false).exact_size(t.control_height() + 2.0 * inset);
            let shown = edge(panel, ui, None, &t, Side::Bottom, |ui| {
                let rect = ui.max_rect();
                bar(ui, &t, rect.shrink2(vec2(t.scaled(BAR_PAD), inset)), menus)
            });
            let (out, rect) = shown.expect("a bar that cannot be closed");
            docked(ui.ctx(), Side::Top, rect);
            return out;
        }
        self.over.section(ui, |ui, t| {
            let inset = t.scaled(BAR_INSET);
            let size = vec2(ui.available_width(), t.control_height() + 2.0 * inset);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            ui.painter().add(t.surface(rect, t.style.corner, t.card_fill(), Stroke::new(t.style.border, t.palette.line)));
            bar(ui, t, rect.shrink(inset), menus)
        })
    }
}

/// The inside of a menu bar.
pub(super) fn bar<R>(ui: &mut Ui, t: &Theme, rect: egui::Rect, menus: impl FnOnce(&mut Ui) -> R) -> R {
    let info = UiStackInfo::default().with_tag_value(BAR, ui.scope_id().with(BAR));
    let inside = UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(egui::Align::Center)).ui_stack_info(info);
    ui.scope_builder(inside, |ui| {
        ui.spacing_mut().item_spacing.x = t.scaled(BAR_GAP);
        menus(ui)
    })
    .inner
}

/// A button that opens a list of actions. The list closes once one is chosen. Inside another menu it is a row that opens its list
/// beside it.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Menu, MenuItem};
/// Menu::new("File").show(ui, |ui| {
///     if MenuItem::new("Open…").shortcut("Ctrl+O").show(ui).clicked() { /* … */ }
///     ui.separator();
///     if MenuItem::new("Delete").danger().show(ui).clicked() { /* … */ }
/// });
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Menu {
    label: String,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(container [] Menu);

impl Menu {
    /// A menu behind a button with this text.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), width: None, over: Overrides::default() }
    }
    /// The narrowest the menu gets, in points. It is as wide as its items need.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the button, and the menu while open. Returns what `items` returns in the frames in which the menu is open.
    pub fn show<R>(self, ui: &mut Ui, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let Self { label, width, over } = self;
        let inside = is_in_menu(ui);
        over.alone(ui, |ui, t| {
            let width = width.unwrap_or_else(|| t.size(|s| s.menu_width));
            if inside { beside(ui, t, &label, width, items) } else { under(ui, t, &label, width, items) }
        })
    }

    /// A menu that opens at the pointer when `on` is clicked with the secondary button. `on` must take clicks: give a label
    /// `Sense::click()`.
    pub fn context<R>(ui: &Ui, on: &Response, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let t = theme(ui);
        list(&t, on, Opens::AtPointer, t.size(|s| s.menu_width), items)
    }
}

/// A menu that opens under its button.
fn under<R>(ui: &mut Ui, t: &Arc<Theme>, label: &str, width: f32, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let bar = ui.stack().iter().find_map(|node| node.tags().get_downcast::<Id>(BAR).copied());
    let text = ui.painter().layout_no_wrap(t.caption(label), t.caption_font(), t.palette.text);
    let pad = t.padding().x;
    // In a bar it is plain that these are menus, so they need no arrow.
    let room = if bar.is_some() { 0.0 } else { t.scaled(ARROW_ROOM) };
    let (rect, r) = ui.allocate_exact_size(vec2(text.size().x + 2.0 * pad + room, t.control_height()), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));

    let id = egui::Popup::default_response_id(&r);
    let mut opens = Opens::Under;
    if let Some(bar) = bar
        && r.hovered()
        && !r.clicked()
        && let Some(other) = ui.data(|d| d.get_temp::<Id>(bar))
        && other != id
        && egui::Popup::is_id_open(ui.ctx(), other)
    {
        opens = Opens::Now;
    }
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let lit = if open { t.style.hover } else { t.lit(ui, r.id, r.hovered()) };
    let (fill, edge, _) = button::colors(t, ButtonKind::Quiet, lit);
    ui.painter().add(t.surface(rect, t.style.corner, fill, edge));
    ui.painter().galley(pos2(rect.left() + pad, rect.center().y - text.size().y / 2.0), text, t.palette.text);
    if bar.is_none() {
        ui.painter().add(arrow(t, pos2(rect.right() - pad - t.scaled(ARROW_IN), rect.center().y), Vec2::DOWN, t.palette.muted));
    }
    if r.has_focus() {
        t.focus_ring(ui.painter(), rect);
    }
    let shown = list(t, &r, opens, width, items);
    if let Some(bar) = bar
        && shown.is_some()
    {
        ui.data_mut(|d| d.insert_temp(bar, id));
    }
    shown
}

/// A menu that opens beside its row in another menu.
fn beside<R>(ui: &mut Ui, t: &Arc<Theme>, label: &str, width: f32, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let id = SubMenu::id_from_widget_id(ui.next_auto_id());
    let open = MenuState::from_ui(ui, |state, _| state.open_item == Some(id));
    let r = row(ui, t, Row { label, end: End::Arrow, open, role: Role::MenuItem, ..Row::default() });
    let style = t.clone();
    // egui draws the frame of a list that opens beside another, so it is made invisible and ours is drawn inside.
    let config = MenuConfig::new().style(move |s: &mut egui::Style| {
        style.apply(s);
        bare(s);
    });
    let shown = SubMenu::new().config(config).show(ui, &r, |ui| {
        let inside = UiBuilder::new().ui_stack_info(carry(UiStackInfo::default(), t));
        ui.scope_builder(inside, |ui| {
            t.apply(ui.style_mut());
            list_body(ui, t, width, items)
        })
        .inner
    });
    shown.map(|s| s.inner)
}

/// What stands at the end of a row.
#[derive(Default)]
pub(super) enum End<'a> {
    #[default]
    Nothing,
    Keys(&'a str),
    Arrow,
}

#[derive(Default)]
pub(super) struct Row<'a> {
    pub label: &'a str,
    pub end: End<'a>,
    pub checked: Option<bool>,
    pub danger: bool,
    pub open: bool,
    /// Whether the text is shortened to the width there is, rather than the row made as wide as its text.
    pub fits: bool,
    pub role: Role,
}

pub(super) fn row(ui: &mut Ui, t: &Theme, row: Row<'_>) -> Response {
    let Row { label, end, checked, danger, open, fits, role } = row;
    let p = &t.palette;
    let color = if danger { p.error } else { p.text };
    let keys = if let End::Keys(keys) = end { keys } else { "" };
    let keys = ui.painter().layout_no_wrap(keys.to_owned(), t.text_font(), Color32::PLACEHOLDER);
    let pad = t.scaled(PAD);
    let start = if checked.is_some() { t.scaled(AFTER_TICK) } else { pad };
    let after = match end {
        End::Nothing => pad,
        End::Keys(_) => t.scaled(BEFORE_KEYS) + keys.size().x + pad,
        End::Arrow => t.scaled(BEFORE_ARROW),
    };
    let room = if fits { ui.available_width() - start - after } else { f32::INFINITY };
    let text = one_line(ui, label.to_owned(), t.text_font(), color, room);
    let needed = start + text.size().x + after;
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width().max(needed), t.control_height()), Sense::click());
    r.widget_info(|| match checked {
        Some(on) => WidgetInfo::selected(role, ui.is_enabled(), on, label),
        None => WidgetInfo::labeled(role, ui.is_enabled(), label),
    });
    let here = r.hovered() || r.has_focus() || open;
    if here {
        let fill = if danger { t.faint(p.error) } else { t.highlight(p.accent) };
        ui.painter().add(t.surface(rect, t.style.corner, fill, Stroke::NONE));
    }
    // Secondary text would be hard to read on the highlight.
    let quiet = if here { p.text } else { p.muted };
    let y = |height: f32| rect.center().y - height / 2.0;
    if checked == Some(true) {
        ui.painter().add(tick(t, pos2(rect.left() + t.scaled(TICK_AT), rect.center().y), color));
    }
    ui.painter().galley(pos2(rect.left() + start, y(text.size().y)), text, color);
    if matches!(end, End::Arrow) {
        ui.painter().add(arrow(t, pos2(rect.right() - t.scaled(ARROW_AT), rect.center().y), Vec2::RIGHT, quiet));
    }
    ui.painter().galley(pos2(rect.right() - pad - keys.size().x, y(keys.size().y)), keys, quiet);
    r
}

/// An action in a [`Menu`].
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct MenuItem {
    label: String,
    shortcut: String,
    checked: Option<bool>,
    danger: bool,
    pub(super) over: Overrides,
}

component!([] MenuItem);

impl MenuItem {
    /// An action with this text.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), shortcut: String::new(), checked: None, danger: false, over: Overrides::default() }
    }
    /// Names the keys that do the same. This only shows them: your program handles the keys.
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = keys.into();
        self
    }
    /// Makes it something that is on or off, with a tick while on. Give it to every item of a group, so that their texts line up.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }
    /// Marks an action that destroys something.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Draws the action.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { label, shortcut, checked, danger, over } = self;
        over.show(ui, |ui, t| {
            let role = if checked.is_some() { Role::MenuItemCheckBox } else { Role::MenuItem };
            let end = if shortcut.is_empty() { End::Nothing } else { End::Keys(&shortcut) };
            row(ui, t, Row { label: &label, end, checked, danger, role, ..Row::default() })
        })
    }
}
