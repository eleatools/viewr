//! Things that are on or off, and one of several.

use crate::theme::{Overrides, Theme, mix};
use egui::{Color32, Painter, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::sync::Arc;

/// A box to tick, for a choice that takes effect with others, such as when a form is sent.
pub struct Checkbox<'a> {
    on: &'a mut bool,
    label: String,
    pub(super) over: Overrides,
}

/// A switch, for a setting that takes effect at once.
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
pub struct Radio<'a, T> {
    value: &'a mut T,
    option: T,
    label: String,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq] Radio<'a, T>);
component!(['a] Checkbox<'a>);
component!(['a] Switch<'a>);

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
    let (gap, after) = if label.is_empty() { (0.0, 0.0) } else { (8.0, 8.0) };
    let room = (ui.available_width() - size.x - gap - after).max(0.0);
    let text = ui.painter().layout(label.to_owned(), t.text_font(), t.palette.text, room);
    let height = t.control_height().max(text.size().y);
    let (rect, mut r) = ui.allocate_exact_size(vec2(size.x + gap + text.size().x + after, height), Sense::click());
    // Clicking an option that is chosen leaves it chosen.
    if r.clicked() && !(role == Role::RadioButton && *on) {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| WidgetInfo::selected(role, ui.is_enabled(), *on, label));
    if ui.is_rect_visible(rect) {
        let mark = Rect::from_min_size(pos2(rect.left(), rect.center().y - size.y / 2.0), size);
        let how_on = ui.ctx().animate_bool(r.id.with("on"), *on);
        let hover = ui.ctx().animate_bool(r.id.with("hover"), r.hovered());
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
    let off = mix(mix(p.panel, p.text, 0.12), p.accent, 0.25 * hover);
    // An outline in every style: a mark that is off must be found by its edge.
    (mix(off, p.accent, on), Stroke::new(1.0, mix(mix(p.muted, p.accent, hover), p.accent, on)))
}

impl<'a> Checkbox<'a> {
    /// A box for this value, with text beside it.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self { on, label: label.into(), over: Overrides::default() }
    }
    /// Draws the box. The response is `changed` when it was clicked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { on, label, over } = self;
        over.show(ui, |ui, t| {
            toggle(ui, t, Role::CheckBox, on, &label, Vec2::splat(18.0), |painter, rect, on, hover| {
                let (fill, edge) = body(t, on, hover);
                // Never so round that it is taken for a radio button.
                painter.add(t.surface(rect, (t.style.corner * 0.6).min(5.0), fill, edge));
                if on > 0.0 {
                    let at = |x: f32, y: f32| rect.min + vec2(x, y) * rect.size();
                    let tick = vec![at(0.25, 0.52), at(0.43, 0.70), at(0.76, 0.32)];
                    painter.add(Shape::line(tick, Stroke::new(2.0, t.palette.on_accent.gamma_multiply(on))));
                }
            })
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
            toggle(ui, t, Role::Switch, on, &label, vec2(36.0, 20.0), |painter, rect, on, hover| {
                let (fill, edge) = body(t, on, hover);
                painter.add(t.surface(rect, t.style.corner * 1.2, fill, edge));
                let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, on);
                let knob = Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(12.0));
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
            toggle(ui, t, Role::RadioButton, &mut on, &label, Vec2::splat(18.0), |painter, rect, on, hover| {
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
                painter.add(mark(8.5, fill, edge));
                if on > 0.0 {
                    painter.add(mark(3.5 * on, t.palette.on_accent, Stroke::NONE));
                }
            })
        });
        if r.changed() {
            *value = option;
        }
        r
    }
}
