//! A word or a number that stands out.

use super::Status;
use crate::theme::{Overrides, Theme, contrast, mix};
use egui::{Color32, FontId, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, vec2};

/// The size of the text, as a part of ordinary text, and the space around it.
const SMALL: f32 = 0.85;
const PAD: Vec2 = vec2(7.0, 2.0);
/// How strongly the body shows.
const FILL: f32 = 0.14;
/// The least contrast between the two, and in how many steps it is looked for.
const READABLE: f32 = 4.6;
const STEPS: usize = 12;

/// A word or a number that stands out, such as how many messages are new or the state something is in.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Badge, Status};
/// Badge::new("12").show(ui);
/// Badge::new("Paid").status(Status::Ok).show(ui);
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Badge {
    text: String,
    status: Option<Status>,
    pub(super) over: Overrides,
}

component!([] Badge);

impl Badge {
    /// A badge with this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), status: None, over: Overrides::default() }
    }
    /// Gives it the colour of a status.
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Draws the badge.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { text, status, over } = self;
        over.show(ui, |ui, t| {
            let shown = layout(ui, t, &text);
            let (rect, r) = ui.allocate_exact_size(size(t, &shown), Sense::hover());
            r.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), &text));
            if ui.is_rect_visible(rect) {
                paint(ui, t, rect, shown, colors(t, status, t.card_fill()));
            }
            r
        })
    }
}

impl Badge {
    /// Draws it so that it ends here, inside another component that has this colour there. Returns its width.
    pub(super) fn place(self, ui: &Ui, t: &std::sync::Arc<Theme>, end: egui::Pos2, ground: Color32) -> f32 {
        let t = self.over.on(t.clone());
        let text = layout(ui, &t, &self.text);
        let rect = egui::Align2::RIGHT_CENTER.anchor_size(end, size(&t, &text));
        paint(ui, &t, rect, text, colors(&t, self.status, ground));
        rect.width()
    }
}

type Text = std::sync::Arc<egui::Galley>;

fn layout(ui: &Ui, t: &Theme, text: &str) -> Text {
    ui.painter().layout_no_wrap(text.to_owned(), FontId::new(t.text_size * SMALL, t.fonts.text.clone()), Color32::PLACEHOLDER)
}

fn size(t: &Theme, text: &Text) -> Vec2 {
    let size = (text.size() + 2.0 * PAD * t.scaled(1.0)).ceil();
    // Never higher than wide, so that a single digit is not squeezed.
    vec2(size.x.max(size.y), size.y)
}

fn paint(ui: &Ui, t: &Theme, rect: egui::Rect, text: Text, (fill, color): (Color32, Color32)) {
    ui.painter().add(t.surface(rect, t.style.corner, fill, Stroke::NONE));
    ui.painter().galley(rect.center() - text.size() / 2.0, text, color);
}

/// The body and the text on this ground.
pub(crate) fn colors(t: &Theme, status: Option<Status>, ground: Color32) -> (Color32, Color32) {
    let color = status.map_or(t.palette.text, |s| s.color(t));
    let fill = mix(ground, color, FILL);
    // Towards the colour of ordinary text, as far as it takes to read it.
    let readable = (0..STEPS).map(|i| mix(color, t.palette.text, i as f32 / STEPS as f32)).find(|c| contrast(*c, fill) >= READABLE);
    (fill, readable.unwrap_or(t.palette.text))
}
