//! What a theme is. `scope` finds and sets it, `paint` draws with it.

mod data;
mod fonts;
mod paint;
mod palette;
mod scope;
mod sizes;
mod style;

pub use data::DataColors;
#[cfg(test)]
pub(crate) use data::oklab;
pub use fonts::Fonts;
pub(crate) use paint::{Body, HAIRLINE, THICK, margin};
pub use palette::{Palette, contrast};
pub(crate) use palette::{mix, readable_on};
pub(crate) use scope::carry;
pub use scope::{Overrides, follow_system, install, theme, theme_scope};
pub use sizes::Sizes;
pub(crate) use sizes::usable;
pub use style::{Bar, Field, Fill, Rows, Style, TabBar};

use egui::{Color32, FontId, Vec2, vec2};

/// The size of ordinary text, which the sizes of everything else are made for, and the sizes it can have.
const TEXT_SIZE: f32 = 13.5;
const TEXT_SIZES: std::ops::RangeInclusive<f32> = 8.0..=40.0;
/// The size of small text, as a part of ordinary text.
const SMALL: f32 = 0.85;
/// Monospace capitals look larger than other text, so captions in them are smaller.
const CAPS: f32 = 0.89;
/// The height of a line for text of size 1.
pub(crate) const LINE: f32 = 1.3;
/// How much of the style's room is left when compact.
const COMPACT_PADDING: Vec2 = vec2(0.7, 0.6);
const COMPACT_GAP: f32 = 0.7;
const COMPACT_CARD: f32 = 0.75;
const COMPACT_HEIGHT: f32 = 0.8;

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

/// A style, a palette, a density, fonts and sizes. Each can be replaced without touching the others.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use = "a theme applies once it is given to `install` or returned in `theme_scope`"]
pub struct Theme {
    /// How components are drawn, apart from colour.
    pub style: Style,
    /// The colours.
    pub palette: Palette,
    /// How much room components take.
    pub density: Density,
    /// The typefaces.
    pub fonts: Fonts,
    /// The sizes of components that are given none of their own.
    pub sizes: Sizes,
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
        Self { style, palette, density: Density::default(), fonts: Fonts::default(), sizes: Sizes::DEFAULT, text_size: TEXT_SIZE }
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
    /// Changes some of the sizes that components have unless they are given their own.
    pub fn sizes(mut self, change: impl FnOnce(&mut Sizes)) -> Self {
        change(&mut self.sizes);
        self
    }
    /// Sets the size of ordinary text, from 8 to 40 points.
    pub fn text_size(mut self, points: f32) -> Self {
        self.text_size = if points.is_finite() { points.clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end()) } else { TEXT_SIZE };
        self
    }

    /// The theme without numbers that cannot be drawn with. Every theme goes through this before it applies, so that nothing after
    /// it has to look.
    pub(crate) fn sound(mut self) -> Self {
        let (style, usual) = (&mut self.style, &Style::SOFT);
        for (length, usual) in [
            (&mut style.corner, usual.corner),
            (&mut style.cut, usual.cut),
            (&mut style.border, usual.border),
            (&mut style.shadow_strength, usual.shadow_strength),
            (&mut style.pattern_strength, usual.pattern_strength),
            (&mut style.highlight, usual.highlight),
            (&mut style.hover, usual.hover),
            (&mut style.focus, usual.focus),
            (&mut style.padding.x, usual.padding.x),
            (&mut style.padding.y, usual.padding.y),
            (&mut style.height, usual.height),
            (&mut style.gap, usual.gap),
            (&mut style.card_padding, usual.card_padding),
        ] {
            *length = usable(*length).unwrap_or(usual);
        }
        style.highlight = style.highlight.min(1.0);
        self.sizes = self.sizes.sound();
        let size = self.text_size;
        self.text_size(size)
    }

    /// The font of ordinary text.
    pub fn text_font(&self) -> FontId {
        FontId::new(self.text_size, self.fonts.text.clone())
    }
    /// The font of small text, such as that of a [`Badge`](crate::Badge).
    pub fn small_font(&self) -> FontId {
        FontId::new(self.text_size * SMALL, self.fonts.text.clone())
    }
    /// The font of captions: the text of buttons and the titles of cards.
    pub fn caption_font(&self) -> FontId {
        if self.style.caps { FontId::new(self.text_size * CAPS, self.fonts.mono.clone()) } else { self.text_font() }
    }
    /// A caption as the style writes it.
    pub(crate) fn caption(&self, text: &str) -> String {
        if self.style.caps { text.to_uppercase() } else { text.to_owned() }
    }
    /// One of the sizes that hold for every component.
    pub(crate) fn size(&self, which: impl Fn(&Sizes) -> f32) -> f32 {
        self.scaled(which(&self.sizes)).round()
    }
    /// A length made for text of the usual size, 13.5 points, beside text of this size: what a component of your own draws with it grows
    /// with the text like the others.
    pub fn scaled(&self, length: f32) -> f32 {
        length * (self.text_size / TEXT_SIZE)
    }
    /// A length of the style, or this part of it when compact.
    fn room(&self, length: f32, part: f32) -> f32 {
        if self.density == Density::Compact { (length * part).round() } else { length }
    }
    /// The space between the edge of a control and its text.
    pub fn padding(&self) -> Vec2 {
        vec2(self.room(self.style.padding.x, COMPACT_PADDING.x), self.room(self.style.padding.y, COMPACT_PADDING.y))
    }
    /// The space between components.
    pub fn gap(&self) -> f32 {
        self.room(self.style.gap, COMPACT_GAP)
    }
    /// The space between the edge of a card and its contents.
    pub fn card_padding(&self) -> f32 {
        self.room(self.style.card_padding, COMPACT_CARD)
    }
    /// The height of a control, which is more than the style's when the text needs it.
    pub fn control_height(&self) -> f32 {
        self.room(self.style.height, COMPACT_HEIGHT).max(self.text_size * LINE + 2.0 * self.padding().y)
    }
}
