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
#[must_use = "nothing is drawn without `show`"]
pub struct Button {
    label: String,
    kind: ButtonKind,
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
/// How much more than under the pointer a button lights up while pressed.
const PRESSED: f32 = 1.6;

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
                let hover = t.lit(ui, r.id, r.hovered());
                let lit = if r.is_pointer_button_down_on() { PRESSED * t.style.hover } else { hover };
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
