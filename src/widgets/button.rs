//! Buttons.

use crate::theme::{Fill, Overrides, Theme, mix, readable_on};
use egui::{Color32, Response, Role, Sense, Stroke, Ui, WidgetInfo, vec2};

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
#[derive(Debug, Clone)]
pub struct Button {
    label: String,
    kind: ButtonKind,
    pub(super) over: Overrides,
}

component!([] Button);

/// Fill, border and text. `lit` is 0 at rest, 1 under the pointer and more while pressed.
pub(crate) fn colors(t: &Theme, kind: ButtonKind, lit: f32) -> (Color32, Stroke, Color32) {
    let (p, border) = (&t.palette, t.style.border);
    let wash = |c: Color32, a: f32| c.gamma_multiply(a);
    match (kind, t.style.fill) {
        (ButtonKind::Primary, Fill::Outline) => {
            // The text moves away from the wash, to stay readable on it.
            (wash(p.accent, 0.10 * lit), Stroke::new(border.max(1.0), p.accent), mix(p.accent, p.text, 0.3 * lit))
        }
        (ButtonKind::Danger, Fill::Raised) => {
            let (text, away) = away(p.error);
            (mix(p.error, away, 0.14 * lit), Stroke::NONE, text)
        }
        (ButtonKind::Secondary, Fill::Raised) => (mix(p.raised, p.text, 0.08 + 0.06 * lit), Stroke::NONE, p.text),
        // Away from the text's colour, so that hovering only makes it easier to read.
        (ButtonKind::Primary, _) => {
            let away = if p.on_accent.r() > 127 { Color32::BLACK } else { Color32::WHITE };
            (mix(p.accent, away, 0.14 * lit), Stroke::NONE, p.on_accent)
        }
        (ButtonKind::Quiet, _) => (wash(p.text, 0.08 * lit), Stroke::NONE, p.text),
        (ButtonKind::Danger, Fill::Tint) => (wash(p.error, 0.12 + 0.05 * lit), Stroke::NONE, p.error),
        (ButtonKind::Danger, _) => (wash(p.error, 0.10 * lit), Stroke::new(border.max(1.0), p.error), p.error),
        (ButtonKind::Secondary, Fill::Tint) => (wash(p.text, 0.09 + 0.06 * lit), Stroke::NONE, p.text),
        (ButtonKind::Secondary, Fill::Solid) => {
            (mix(p.raised, p.accent, 0.15 * lit), Stroke::new(border, mix(p.line, p.accent, lit)), p.text)
        }
        (ButtonKind::Secondary, Fill::Hollow | Fill::Outline) => {
            (wash(p.accent, 0.14 * lit), Stroke::new(border.max(1.0), mix(p.line, p.accent, 0.4 + 0.6 * lit)), p.text)
        }
    }
}

/// The text that is readable on a colour, and the direction in which the colour can change without making it less so.
fn away(c: Color32) -> (Color32, Color32) {
    let text = readable_on(c);
    (text, if text == Color32::WHITE { Color32::BLACK } else { Color32::WHITE })
}

impl Button {
    /// A button with this text.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), kind: ButtonKind::default(), over: Overrides::default() }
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

    /// Draws the button.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { label, kind, over } = self;
        over.show(ui, |ui, t| {
            let text = ui.painter().layout_no_wrap(t.caption(&label), t.caption_font(), Color32::PLACEHOLDER);
            let size = vec2(text.size().x + 2.0 * t.padding().x, t.control_height());
            let (rect, r) = ui.allocate_exact_size(size, Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &label));
            if ui.is_rect_visible(rect) {
                let hover = ui.ctx().animate_bool(r.id, r.hovered());
                let lit = if r.is_pointer_button_down_on() { 1.6 } else { hover };
                let (fill, edge, color) = colors(t, kind, lit);
                let face = if t.style.fill == Fill::Raised && kind != ButtonKind::Quiet {
                    t.key(ui.painter(), rect, fill, r.is_pointer_button_down_on())
                } else {
                    ui.painter().add(t.surface(rect, t.style.corner, fill, edge));
                    rect
                };
                ui.painter().galley(face.center() - text.size() / 2.0, text, color);
                if r.has_focus() {
                    t.focus_ring(ui.painter(), rect);
                }
            }
            r
        })
    }
}
