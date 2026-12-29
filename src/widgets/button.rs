//! Buttons.

use super::{
    Icon,
    progress::{Spinner, ring},
};
use crate::theme::{Fill, Overrides, Theme, mix, readable_on};
use egui::{Color32, Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2};

/// What a button is for. The style decides how each kind looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ButtonKind {
    /// The main action, filled with the accent. Best used once in a place.
    Primary,
    /// An ordinary action.
    #[default]
    Secondary,
    /// A minor action: text only, until the pointer is over it.
    Quiet,
    /// An action that destroys something.
    Danger,
}

/// A button. Draw it with `ui.add_enabled` to switch it off.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// if viewr::Button::new("Save").primary().show(ui).clicked() { /* … */ }
/// # }
/// ```
///
/// Buttons with an [`icon`](Self::icon) only, some of which stay [`pressed`](Self::pressed), make a toolbar:
///
/// ```
/// # fn draw(ui: &mut egui::Ui, bold: &mut bool) {
/// use viewr::Button;
/// ui.horizontal(|ui| {
///     Button::new("Undo").icon("↺").only_icon().quiet().show(ui);
///     if Button::new("Bold").icon("B").only_icon().quiet().pressed(*bold).show(ui).clicked() {
///         *bold = !*bold;
///     }
/// });
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Button {
    label: String,
    kind: ButtonKind,
    icon: Option<Icon>,
    only_icon: bool,
    pressed: Option<bool>,
    busy: bool,
    pub(super) over: Overrides,
}

component!([] Button);

/// How strongly a colour shows at rest, and how much more under the pointer.
struct Wash(f32, f32);

impl Wash {
    fn at(&self, lit: f32) -> f32 {
        self.0 + self.1 * lit
    }
}

const PRIMARY_FILL: Wash = Wash(0.0, 0.14);
const PRIMARY_OUTLINE: Wash = Wash(0.0, 0.10);
const PRIMARY_OUTLINE_TEXT: Wash = Wash(0.0, 0.3);
const SECONDARY_RAISED: Wash = Wash(0.08, 0.06);
const SECONDARY_TINT: Wash = Wash(0.09, 0.06);
const SECONDARY_SOLID: Wash = Wash(0.0, 0.15);
const SECONDARY_HOLLOW: Wash = Wash(0.0, 0.14);
const SECONDARY_HOLLOW_EDGE: Wash = Wash(0.4, 0.6);
const QUIET: Wash = Wash(0.0, 0.08);
const DANGER_RAISED: Wash = Wash(0.0, 0.14);
const DANGER_TINT: Wash = Wash(0.12, 0.05);
const DANGER_OUTLINE: Wash = Wash(0.0, 0.10);
/// How much more a button that stays pressed lights up under the pointer.
const HELD_LIT: f32 = 0.15;
/// How much more than under the pointer a button lights up while pressed.
const PRESSED: f32 = 1.6;
/// Space between an icon and the text.
const AFTER_ICON: f32 = 7.0;

/// Fill, border and text. `lit` is 0 at rest, 1 under the pointer and more while pressed.
pub(crate) fn colors(t: &Theme, kind: ButtonKind, lit: f32) -> (Color32, Stroke, Color32) {
    let (p, border) = (&t.palette, t.style.border);
    let wash = |c: Color32, a: Wash| c.gamma_multiply(a.at(lit));
    let line = |c: Color32| Stroke::new(t.border(), c);
    match (kind, t.style.fill) {
        (ButtonKind::Primary, Fill::Outline) => {
            // The text moves away from the wash, to stay readable on it.
            (wash(p.accent, PRIMARY_OUTLINE), line(p.accent), mix(p.accent, p.text, PRIMARY_OUTLINE_TEXT.at(lit)))
        }
        (ButtonKind::Danger, Fill::Raised) => {
            let (text, away) = away(p.error);
            (mix(p.error, away, DANGER_RAISED.at(lit)), Stroke::NONE, text)
        }
        (ButtonKind::Secondary, Fill::Raised) => (mix(p.raised, p.text, SECONDARY_RAISED.at(lit)), Stroke::NONE, p.text),
        // Away from the text's colour, so that hovering only makes it easier to read.
        (ButtonKind::Primary, _) => {
            let away = if p.on_accent.r() > u8::MAX / 2 { Color32::BLACK } else { Color32::WHITE };
            (mix(p.accent, away, PRIMARY_FILL.at(lit)), Stroke::NONE, p.on_accent)
        }
        (ButtonKind::Quiet, _) => (wash(p.text, QUIET), Stroke::NONE, p.text),
        (ButtonKind::Danger, Fill::Tint) => (wash(p.error, DANGER_TINT), Stroke::NONE, p.error),
        (ButtonKind::Danger, _) => (wash(p.error, DANGER_OUTLINE), line(p.error), p.error),
        (ButtonKind::Secondary, Fill::Tint) => (wash(p.text, SECONDARY_TINT), Stroke::NONE, p.text),
        (ButtonKind::Secondary, Fill::Solid) => {
            (mix(p.raised, p.accent, SECONDARY_SOLID.at(lit)), Stroke::new(border, mix(p.line, p.accent, lit)), p.text)
        }
        (ButtonKind::Secondary, Fill::Hollow | Fill::Outline) => {
            (wash(p.accent, SECONDARY_HOLLOW), line(mix(p.line, p.accent, SECONDARY_HOLLOW_EDGE.at(lit))), p.text)
        }
    }
}

/// Fill, border and text of one that stays pressed.
pub(crate) fn held(t: &Theme, lit: f32) -> (Color32, Stroke, Color32) {
    let p = &t.palette;
    let fill = mix(t.card_fill(), p.accent, t.style.highlight * (1.0 + HELD_LIT * lit));
    (fill, Stroke::new(t.style.border, p.accent), p.text)
}

/// The text that is readable on a colour, and the direction in which the colour can change without making it less so.
fn away(c: Color32) -> (Color32, Color32) {
    let text = readable_on(c);
    (text, if text == Color32::WHITE { Color32::BLACK } else { Color32::WHITE })
}

impl Button {
    /// A button with this text.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            kind: ButtonKind::default(),
            icon: None,
            only_icon: false,
            pressed: None,
            busy: false,
            over: Overrides::default(),
        }
    }
    /// Sets what the button is for.
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    /// The main action.
    pub fn primary(self) -> Self {
        self.kind(ButtonKind::Primary)
    }
    /// A minor action.
    pub fn quiet(self) -> Self {
        self.kind(ButtonKind::Quiet)
    }
    /// An action that destroys something.
    pub fn danger(self) -> Self {
        self.kind(ButtonKind::Danger)
    }

    /// Puts an icon before the text.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    /// Leaves the text out beside an [`icon`](Self::icon). It becomes the tooltip, and is what a screen reader says.
    pub fn only_icon(mut self) -> Self {
        self.only_icon = true;
        self
    }
    /// Makes it a button that stays pressed while something is on. Change that when it is clicked.
    pub fn pressed(mut self, on: bool) -> Self {
        self.pressed = Some(on);
        self
    }
    /// Shows that what it started is still being done, while this is true. It keeps its size, and cannot be clicked.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// The text that is shown, how much room the icon takes before it, and the width of the whole.
    fn measure(&self, ui: &Ui, t: &Theme) -> (std::sync::Arc<egui::Galley>, f32, f32) {
        let bare = self.only_icon && self.icon.is_some();
        let caption = if bare { String::new() } else { t.caption(&self.label) };
        let text = ui.painter().layout_no_wrap(caption, t.caption_font(), Color32::PLACEHOLDER);
        if bare {
            return (text, Icon::size(t), t.control_height());
        }
        let icon = if self.icon.is_some() { Icon::size(t) + t.scaled(AFTER_ICON) } else { 0.0 };
        let width = text.size().x + icon + 2.0 * t.padding().x;
        (text, icon, width)
    }
    pub(super) fn width(&self, ui: &Ui, t: &Theme) -> f32 {
        self.measure(ui, t).2
    }

    /// Draws the button.
    pub fn show(mut self, ui: &mut Ui) -> Response {
        let mut over = std::mem::take(&mut self.over);
        if self.only_icon && self.icon.is_some() {
            over.tooltip.get_or_insert_with(|| self.label.clone());
        }
        over.show(ui, |ui, t| {
            let (text, before, width) = self.measure(ui, t);
            let Self { label, kind, icon, pressed, busy, .. } = self;
            // It keeps the keyboard while it is busy.
            let sense = if busy { Sense::focusable_noninteractive() } else { Sense::click() };
            let (rect, r) = ui.allocate_exact_size(vec2(width, t.control_height()), sense);
            let enabled = ui.is_enabled() && !busy;
            r.widget_info(|| match pressed {
                Some(on) => WidgetInfo::selected(Role::Button, enabled, on, &label),
                None => WidgetInfo::labeled(Role::Button, enabled, &label),
            });
            if ui.is_rect_visible(rect) {
                let hover = t.lit(ui, r.id, r.hovered());
                let lit = if r.is_pointer_button_down_on() { PRESSED * t.style.hover } else { hover };
                let (mut fill, mut edge, mut color) = colors(t, kind, lit);
                let on = pressed == Some(true);
                if on {
                    (fill, edge, color) = held(t, lit);
                }
                let face = if t.style.fill == Fill::Raised && kind != ButtonKind::Quiet {
                    t.key(ui.painter(), rect, fill, on || r.is_pointer_button_down_on())
                } else {
                    ui.painter().add(t.surface(rect, t.style.corner, fill, edge));
                    rect
                };
                let c = face.center();
                if busy {
                    // In place of the text.
                    ring(ui, t, Rect::from_center_size(c, Vec2::splat(Spinner::beside_text(t))), None, color);
                } else {
                    let left = c.x - (before + text.size().x) / 2.0;
                    if let Some(icon) = icon {
                        icon.draw(ui, t, pos2(left + Icon::size(t) / 2.0, c.y), Icon::size(t), color);
                    }
                    ui.painter().galley(pos2(left + before, c.y - text.size().y / 2.0), text, color);
                }
                if r.has_focus() {
                    t.focus_ring(ui.painter(), rect);
                }
            }
            r
        })
    }
}
