//! What a theme is. `scope` finds and sets it, `paint` draws with it.

mod fonts;
mod paint;
mod palette;
mod scope;
mod style;

pub use fonts::Fonts;
pub(crate) use paint::Body;
pub use palette::Palette;
#[cfg(test)]
pub(crate) use palette::contrast;
pub(crate) use palette::{mix, readable_on};
pub(crate) use scope::{Overrides, carry};
pub use scope::{install, theme, theme_scope};
pub use style::{Bar, Field, Fill, Rows, Style, TabBar};

use egui::{Color32, FontId, Vec2, vec2};

/// How much room components take, in any style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Density {
    /// The room the style gives them.
    #[default]
    Comfortable,
    /// Less, so that more fits on the screen.
    Compact,
}

/// A style, a palette, a density and fonts. Each can be replaced without touching the others.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Theme {
    /// How components are drawn, apart from colour.
    pub style: Style,
    /// The colours.
    pub palette: Palette,
    /// How much room components take.
    pub density: Density,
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
        Self { style, palette, density: Density::default(), fonts: Fonts::default(), text_size: 13.5 }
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
    /// Sets how much room components take.
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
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
    /// A length of the style, or this part of it when compact.
    fn room(&self, length: f32, part: f32) -> f32 {
        if self.density == Density::Compact { (length * part).round() } else { length }
    }
    /// The space between the edge of a control and its text.
    pub fn padding(&self) -> Vec2 {
        vec2(self.room(self.style.padding.x, 0.7), self.room(self.style.padding.y, 0.6))
    }
    /// The space between components.
    pub fn gap(&self) -> f32 {
        self.room(self.style.gap, 0.7)
    }
    /// The space between the edge of a card and its contents.
    pub fn card_padding(&self) -> f32 {
        self.room(self.style.card_padding, 0.75)
    }
    /// The height of a control, which is more than the style's when the text needs it.
    pub fn control_height(&self) -> f32 {
        self.room(self.style.height, 0.8).max(self.text_size * 1.3 + 2.0 * self.padding().y)
    }
}
