//! What a theme is. `scope` finds and sets it, `paint` draws with it.

mod fonts;
mod paint;
mod palette;
mod scope;
mod style;

pub use fonts::Fonts;
pub use palette::Palette;
#[cfg(test)]
pub(crate) use palette::contrast;
pub(crate) use palette::mix;
pub(crate) use scope::{Overrides, carry};
pub use scope::{install, theme, theme_scope};
pub use style::{Bar, Field, Fill, Style, TabBar};

use egui::{Color32, FontId};

/// A style, a palette and fonts. Each can be replaced without touching the others.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Theme {
    /// How components are drawn, apart from colour.
    pub style: Style,
    /// The colours.
    pub palette: Palette,
    /// The typefaces.
    pub fonts: Fonts,
    /// Size of ordinary text in points. Other sizes are set in proportion to it.
    pub text_size: f32,
}

impl Default for Theme {
    /// The soft style in neutral dark colours.
    fn default() -> Self {
        Self::new(Style::SOFT, Palette::MONO_DARK)
    }
}

impl Theme {
    /// A theme with the default fonts.
    pub fn new(style: Style, palette: Palette) -> Self {
        Self { style, palette, fonts: Fonts::default(), text_size: 13.5 }
    }
    /// Replaces the style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
    /// Replaces the palette.
    pub fn palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }
    /// Replaces the accent and the colours that go with it.
    pub fn accent(mut self, accent: Color32) -> Self {
        self.palette = self.palette.with_accent(accent);
        self
    }
    /// Replaces the fonts.
    pub fn fonts(mut self, fonts: Fonts) -> Self {
        self.fonts = fonts;
        self
    }
    /// Sets the size of ordinary text, from 8 to 40 points.
    pub fn text_size(mut self, points: f32) -> Self {
        self.text_size = if points.is_finite() { points.clamp(8.0, 40.0) } else { 13.5 };
        self
    }

    /// The font of ordinary text.
    pub fn text_font(&self) -> FontId {
        FontId::new(self.text_size, self.fonts.text.clone())
    }
    /// The font of captions: the text of buttons and the titles of cards.
    pub fn caption_font(&self) -> FontId {
        if self.style.caps { FontId::new(self.text_size * 0.89, self.fonts.mono.clone()) } else { self.text_font() }
    }
    /// A caption as the style writes it.
    pub(crate) fn caption(&self, text: &str) -> String {
        if self.style.caps { text.to_uppercase() } else { text.to_owned() }
    }
    /// The height of a control: the style's, or more when the text needs it.
    pub(crate) fn control_height(&self) -> f32 {
        self.style.height.max(self.text_size * 1.35 + 2.0 * self.style.padding.y)
    }
}
