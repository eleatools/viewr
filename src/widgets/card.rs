//! A box around other components.

use crate::theme::{Body, Overrides};
use egui::{Frame, Margin, RichText, Shape, Ui};

/// A box with an optional title. A theme set on the card also applies to what is inside.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// viewr::Card::new("Account").show(ui, |ui| ui.label("…"));
/// # }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Card {
    title: String,
    pub(super) over: Overrides,
}

component!(container [] Card);

impl Card {
    /// A card with a title. An empty one is left out.
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), over: Overrides::default() }
    }

    /// Draws the card across the width there is, and returns what `contents` returns.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let Self { title, over } = self;
        over.section(ui, |ui, t| {
            // The body is drawn behind the contents once their size is known.
            let slot = ui.painter().add(Shape::Noop);
            let margin = Margin::same(t.card_padding().clamp(0.0, 127.0) as i8);
            let out = Frame::NONE.inner_margin(margin).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if !title.is_empty() {
                    let color = if t.style.caps { t.palette.accent } else { t.palette.text };
                    ui.label(RichText::new(t.caption(&title)).font(t.caption_font()).color(color));
                }
                contents(ui)
            });
            ui.painter().set(slot, t.card(out.response.rect, Body::Card));
            out.inner
        })
    }
}
