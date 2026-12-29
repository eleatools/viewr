//! Things that are on or off, and one of several.

use super::marks::{boxed_tick, half_tick};
use crate::theme::{HAIRLINE, Overrides, Theme, mix};
use egui::{Color32, Painter, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, accesskit, pos2, vec2};
use std::sync::Arc;

/// A box to tick, for a choice that takes effect with others, such as when a form is sent.
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Checkbox<'a> {
    on: &'a mut bool,
    half: bool,
    label: String,
    pub(super) over: Overrides,
}

/// A switch, for a setting that takes effect at once.
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Switch<'a> {
    on: &'a mut bool,
    label: String,
    pub(super) over: Overrides,
}

/// One of a few options that are all in sight. For more of them, use a [`Dropdown`](crate::Dropdown).
///
/// ```
/// # fn draw(ui: &mut egui::Ui, size: &mut u32) {
/// for option in [10, 20, 50] {
///     viewr::Radio::new(size, option, format!("{option} rows")).show(ui);
/// }
/// # }
/// ```
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Radio<'a, T> {
    value: &'a mut T,
    option: T,
    label: String,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq] Radio<'a, T>);
component!(['a] Checkbox<'a>);
component!(['a] Switch<'a>);

/// Space between a mark and its text, and after the text.
const GAP: f32 = 8.0;
/// How far the body of a mark that is off is from the panel's colour to that of text, and to the accent under the pointer.
const OFF: f32 = 0.12;
const LIT: f32 = 0.25;
/// How round a box is, as a part of the style's corner, and at most.
const BOX_CORNER: f32 = 0.6;
const BOX_ROUNDEST: f32 = 5.0;
/// How round a switch is, as a part of the style's corner, and the space between its edge and the knob.
const SWITCH_CORNER: f32 = 1.2;
const KNOB_IN: f32 = 4.0;
/// The size of the dot in a radio button, as a part of the button.
const DOT: f32 = 3.5 / 18.0;

/// Lays out a mark with its text, both of which can be clicked, and has `paint` draw the mark. Its last two arguments run from 0
/// to 1: how far it is on, and how far the pointer is over it.
fn toggle(
    ui: &mut Ui,
    t: &Arc<Theme>,
    role: Role,
    on: &mut bool,
    label: &str,
    size: Vec2,
    paint: impl FnOnce(&Painter, Rect, f32, f32),
) -> Response {
    // The space after the text keeps it with its own mark when several stand in a row.
    let gap = if label.is_empty() { 0.0 } else { t.scaled(GAP) };
    let room = (ui.available_width() - size.x - 2.0 * gap).max(0.0);
    let text = ui.painter().layout(label.to_owned(), t.text_font(), t.palette.text, room);
    let height = t.control_height().max(text.size().y);
    let (rect, mut r) = ui.allocate_exact_size(vec2(size.x + gap + text.size().x + gap, height), Sense::click());
    // Clicking an option that is chosen leaves it chosen.
    if r.clicked() && !(role == Role::RadioButton && *on) {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| WidgetInfo::selected(role, ui.is_enabled(), *on, label));
    if ui.is_rect_visible(rect) {
        let mark = Rect::from_min_size(pos2(rect.left(), rect.center().y - size.y / 2.0), size);
        let how_on = ui.ctx().animate_bool(r.id.with("on"), *on);
        let hover = t.lit(ui, r.id.with("hover"), r.hovered());
        paint(ui.painter(), mark, how_on, hover);
        ui.painter().galley(pos2(mark.right() + gap, rect.center().y - text.size().y / 2.0), text, t.palette.text);
        if r.has_focus() {
            t.focus_ring(ui.painter(), mark);
        }
    }
    r
}

/// The body of a mark that is off, moving to the accent as it goes on.
fn body(t: &Theme, on: f32, hover: f32) -> (Color32, Stroke) {
    let p = &t.palette;
    let off = mix(mix(p.panel, p.text, OFF), p.accent, LIT * hover);
    // An outline in every style: a mark that is off must be found by its edge.
    (mix(off, p.accent, on), Stroke::new(HAIRLINE, mix(mix(p.muted, p.accent, hover), p.accent, on)))
}

impl<'a> Checkbox<'a> {
    /// A box for this value, with text beside it.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self { on, half: false, label: label.into(), over: Overrides::default() }
    }
    /// Shows the box as half ticked, for one that stands for several of which some are on. A click then turns it on:
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, files: &mut [bool]) {
    /// let on = files.iter().filter(|on| **on).count();
    /// let (some, mut all) = (on > 0 && on < files.len(), on == files.len());
    /// if viewr::Checkbox::new(&mut all, "All files").half(some).show(ui).changed() {
    ///     files.fill(all);
    /// }
    /// # }
    /// ```
    pub fn half(mut self, half: bool) -> Self {
        self.half = half;
        self
    }
    /// Draws the box. The response is `changed` when it was clicked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { on: value, half, label, over } = self;
        over.show(ui, |ui, t| {
            let mut on = *value && !half;
            let r = toggle(ui, t, Role::CheckBox, &mut on, &label, Vec2::splat(t.size(|s| s.mark)), |painter, rect, on, hover| {
                let on = if half { 1.0 } else { on };
                let (fill, edge) = body(t, on, hover);
                // Never so round that it is taken for a radio button.
                painter.add(t.surface(rect, (t.style.corner * BOX_CORNER).min(BOX_ROUNDEST), fill, edge));
                if half {
                    painter.add(half_tick(t, rect, t.palette.on_accent));
                } else if on > 0.0 {
                    painter.add(boxed_tick(t, rect, t.palette.on_accent.gamma_multiply(on)));
                }
            });
            if r.changed() {
                *value = on;
            } else if half {
                ui.ctx().accesskit_node_builder(r.id, |node| node.set_toggled(accesskit::Toggled::Mixed));
            }
            r
        })
    }
}

impl<'a> Switch<'a> {
    /// A switch for this value, with text beside it.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self { on, label: label.into(), over: Overrides::default() }
    }
    /// Draws the switch. The response is `changed` when it was clicked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { on, label, over } = self;
        over.show(ui, |ui, t| {
            let size = vec2(t.size(|s| s.switch.x), t.size(|s| s.switch.y));
            toggle(ui, t, Role::Switch, on, &label, size, |painter, rect, on, hover| {
                let (fill, edge) = body(t, on, hover);
                painter.add(t.surface(rect, t.style.corner * SWITCH_CORNER, fill, edge));
                let x = egui::lerp(rect.left() + rect.height() / 2.0..=rect.right() - rect.height() / 2.0, on);
                let knob =
                    Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat((rect.height() - 2.0 * t.scaled(KNOB_IN)).max(0.0)));
                painter.add(t.surface(knob, t.style.corner, mix(t.palette.muted, t.palette.on_accent, on), Stroke::NONE));
            })
        })
    }
}

impl<'a, T: PartialEq> Radio<'a, T> {
    /// The choice of `option` for this value, with text beside it.
    pub fn new(value: &'a mut T, option: T, label: impl Into<String>) -> Self {
        Self { value, option, label: label.into(), over: Overrides::default() }
    }
    /// Draws the option. The response is `changed` when it was chosen and was not before.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, option, label, over } = self;
        let mut on = *value == option;
        let r = over.show(ui, |ui, t| {
            toggle(ui, t, Role::RadioButton, &mut on, &label, Vec2::splat(t.size(|s| s.mark)), |painter, rect, on, hover| {
                let (fill, edge) = body(t, on, hover);
                // Cut corners make a diamond, so that it is not taken for a check box.
                let mark = |radius: f32, fill, edge| {
                    let c = rect.center();
                    if t.style.cut > 0.0 {
                        let points = vec![c - vec2(0.0, radius), c + vec2(radius, 0.0), c + vec2(0.0, radius), c - vec2(radius, 0.0)];
                        Shape::convex_polygon(points, fill, edge)
                    } else {
                        egui::epaint::CircleShape { center: c, radius, fill, stroke: edge }.into()
                    }
                };
                painter.add(mark((rect.width() - HAIRLINE) / 2.0, fill, edge));
                if on > 0.0 {
                    painter.add(mark(rect.width() * DOT * on, t.palette.on_accent, Stroke::NONE));
                }
            })
        });
        if r.changed() {
            *value = option;
        }
        r
    }
}
