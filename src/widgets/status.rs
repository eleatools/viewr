//! What a message is about.

use super::marks::symbol;
use crate::theme::{Theme, usable};
use egui::{Color32, Pos2, Shape};

/// What a dialog or a notice is about. It sets the symbol and its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// Something to know, or a question.
    Info,
    /// Something that went well.
    Ok,
    /// Something to be careful about.
    Warn,
    /// Something that went wrong.
    Error,
}

impl Status {
    /// Its colour in this theme, for components of your own that show it: the accent for [`Info`](Self::Info).
    pub fn color(self, t: &Theme) -> Color32 {
        let p = &t.palette;
        match self {
            Self::Info => p.accent,
            Self::Ok => p.ok,
            Self::Warn => p.warn,
            Self::Error => p.error,
        }
    }

    /// Its symbol, as dialogs, banners and notices show it, `size` wide around this place. It is clear from about the size of text.
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui) {
    /// let (t, status) = (viewr::theme(ui), viewr::Status::Warn);
    /// let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(t.text_size), egui::Sense::hover());
    /// ui.painter().add(status.symbol(rect.center(), rect.width(), status.color(&t)));
    /// # }
    /// ```
    pub fn symbol(self, center: Pos2, size: f32, color: Color32) -> Shape {
        usable(size).map_or(Shape::Noop, |size| symbol(self, center, size, color))
    }
}
