//! Small pictures that an app brings along.

use crate::theme::Theme;
use egui::{Color32, FontFamily, FontId, Image, Painter, Pos2, Rect, Ui, Vec2};
use std::{fmt, sync::Arc};

/// The size of an icon beside text, as a part of it.
const SIZE: f32 = 1.2;

type Paint = Arc<dyn Fn(&Painter, Rect, Color32) + Send + Sync>;

#[derive(Clone)]
enum Kind {
    Text(String, Option<FontFamily>),
    Image(Box<Image<'static>>),
    Paint(Paint),
}

/// A small picture beside text, such as in a [`Button`](crate::Button). viewr has none of its own, so it is one of yours: a character,
/// an image, or something you draw.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Button, Icon};
///
/// Button::new("Favourite").icon("★").show(ui);
/// // Drawn in the colour of the text beside it.
/// let dot = Icon::paint(|painter, rect, color| _ = painter.circle_filled(rect.center(), rect.width() / 4.0, color));
/// Button::new("Record").icon(dot).show(ui);
/// # }
/// ```
///
/// An image comes from egui, with `egui::Image` or `egui::include_image!`, and keeps its own colours.
#[derive(Clone)]
pub struct Icon(Kind);

impl Icon {
    /// A character of a font of icons that egui was given under this family.
    pub fn font(character: impl Into<String>, family: FontFamily) -> Self {
        Self(Kind::Text(character.into(), Some(family)))
    }
    /// An icon that is drawn. The function is given the square to draw in and the colour of the text beside it.
    pub fn paint(paint: impl Fn(&Painter, Rect, Color32) + Send + Sync + 'static) -> Self {
        Self(Kind::Paint(Arc::new(paint)))
    }

    /// The size beside ordinary text.
    pub(super) fn size(t: &Theme) -> f32 {
        t.text_size * SIZE
    }
    pub(super) fn draw(&self, ui: &Ui, t: &Theme, c: Pos2, size: f32, color: Color32) {
        let rect = Rect::from_center_size(c, Vec2::splat(size));
        match &self.0 {
            Kind::Text(text, family) => {
                let font = FontId::new(size, family.clone().unwrap_or_else(|| t.fonts.text.clone()));
                ui.painter().text(c, egui::Align2::CENTER_CENTER, text, font, color);
            }
            Kind::Image(image) => image.paint_at(ui, rect),
            Kind::Paint(paint) => paint(ui.painter(), rect, color),
        }
    }
}

impl fmt::Debug for Icon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Kind::Text(text, _) => write!(f, "Icon({text:?})"),
            Kind::Image(_) => f.write_str("Icon(image)"),
            Kind::Paint(_) => f.write_str("Icon(drawn)"),
        }
    }
}

impl From<&str> for Icon {
    fn from(text: &str) -> Self {
        Self(Kind::Text(text.to_owned(), None))
    }
}
impl From<String> for Icon {
    fn from(text: String) -> Self {
        Self(Kind::Text(text, None))
    }
}
impl From<char> for Icon {
    fn from(character: char) -> Self {
        Self(Kind::Text(character.into(), None))
    }
}
impl From<Image<'static>> for Icon {
    fn from(image: Image<'static>) -> Self {
        Self(Kind::Image(Box::new(image)))
    }
}
impl From<egui::ImageSource<'static>> for Icon {
    fn from(source: egui::ImageSource<'static>) -> Self {
        Image::new(source).into()
    }
}
