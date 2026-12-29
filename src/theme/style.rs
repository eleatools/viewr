//! How components are drawn, apart from colour.

use egui::{Vec2, vec2};
use std::borrow::Cow;

/// How the body of a button is filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fill {
    /// A raised surface with a border.
    Solid,
    /// A wash of colour without a border.
    Tint,
    /// A border only, filled under the pointer. The main action is filled.
    Hollow,
    /// A border only, in the colour of what the button is for. Nothing is filled, the main action included.
    Outline,
    /// A key that stands above the page and goes down while pressed.
    Raised,
}

/// How a field for text or a choice is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Field {
    /// A box with a border.
    Boxed,
    /// A filled box, outlined while in use.
    Filled,
    /// A line under the text.
    Underlined,
    /// A box sunk into the page.
    Sunk,
}

/// How progress is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Bar {
    /// One continuous bar.
    Smooth,
    /// A row of blocks.
    Blocks,
    /// A bar inside an outline.
    Framed,
}

/// How tabs are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TabBar {
    /// Side by side in one bar, the chosen one raised.
    Pills,
    /// On a line, which is marked under the chosen one.
    Line,
    /// Separate boxes, the chosen one outlined in the accent.
    Boxes,
}

/// How the rows of a table are told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rows {
    /// By the space between them.
    Open,
    /// By a line under each.
    Lines,
    /// By a shade on every other one.
    Stripes,
}

/// How components are drawn, apart from colour. A style is data, so one of your own starts from another and changes what
/// differs:
///
/// ```
/// use viewr::{Field, Style};
/// let terminal = Style::TECHNICAL.named("Terminal").with(|s| {
///     s.cut = 0.0;
///     s.field = Field::Boxed;
/// });
/// ```
///
/// A number that is not one, or is below 0, counts as that of [`Style::SOFT`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Style {
    /// The name to show in a list of styles.
    pub name: Cow<'static, str>,
    /// Rounding of controls in points. Cards and lists are rounded half as much again.
    pub corner: f32,
    /// Size of the cut taken off two opposite corners, in place of rounding. 0 for none.
    pub cut: f32,
    /// Cards have the colour of the window, so that only their border shows.
    pub flat: bool,
    /// Width of borders. 0 for none.
    pub border: f32,
    /// How buttons are filled.
    pub fill: Fill,
    /// How fields are drawn.
    pub field: Field,
    /// How progress is drawn.
    pub bar: Bar,
    /// How tabs are drawn.
    pub tabs: TabBar,
    /// How the rows of a table are told apart.
    pub rows: Rows,
    /// Blur of the shadow under cards. 0 for none; lists that open always have a small one.
    pub shadow: u8,
    /// How dark shadows are, as a part of the usual. 1 leaves them as they are.
    pub shadow_strength: f32,
    /// How much of the accent lies behind a chosen row, from 0 to 1. Text on it is harder to read the higher this is.
    pub highlight: f32,
    /// How strongly components light up under the pointer, as a part of the usual. 0 for not at all.
    pub hover: f32,
    /// How strongly a [`Pattern`](crate::Pattern) behind a page shows, as a part of the usual. 0 for not at all.
    pub pattern_strength: f32,
    /// Width of the line around what has the keyboard.
    pub focus: f32,
    /// An accent tab on the top edge of cards and hatch marks on the bottom edge.
    pub ornaments: bool,
    /// Captions in monospace capitals.
    pub caps: bool,
    /// Space between the edge of a control and its text.
    pub padding: Vec2,
    /// Smallest height of a control. This and the lengths around it are what [`Density::Comfortable`](crate::Density) gives.
    pub height: f32,
    /// Space between components.
    pub gap: f32,
    /// Space between the edge of a card and its contents.
    pub card_padding: f32,
}

impl Style {
    /// Rounded and filled, without borders, with room around everything.
    pub const SOFT: Self = Self {
        name: Cow::Borrowed("Soft"),
        corner: 9.0,
        cut: 0.0,
        flat: false,
        border: 0.0,
        fill: Fill::Tint,
        field: Field::Filled,
        bar: Bar::Smooth,
        tabs: TabBar::Pills,
        rows: Rows::Open,
        shadow: 18,
        shadow_strength: 1.0,
        highlight: 0.22,
        hover: 1.0,
        pattern_strength: 1.0,
        focus: 1.5,
        ornaments: false,
        caps: false,
        padding: vec2(14.0, 6.0),
        height: 32.0,
        gap: 10.0,
        card_padding: 18.0,
    };
    /// Near-square boxes with hairline borders.
    pub const PLAIN: Self = Self {
        name: Cow::Borrowed("Plain"),
        corner: 2.0,
        cut: 0.0,
        flat: false,
        border: 1.0,
        fill: Fill::Solid,
        field: Field::Boxed,
        bar: Bar::Smooth,
        tabs: TabBar::Line,
        rows: Rows::Lines,
        shadow: 0,
        shadow_strength: 1.0,
        highlight: 0.22,
        hover: 1.0,
        pattern_strength: 1.0,
        focus: 1.5,
        ornaments: false,
        caps: false,
        padding: vec2(12.0, 6.0),
        height: 32.0,
        gap: 10.0,
        card_padding: 18.0,
    };
    /// Cut corners, outlines, underlined fields, capitals and accent marks.
    pub const TECHNICAL: Self = Self {
        name: Cow::Borrowed("Technical"),
        corner: 0.0,
        cut: 7.0,
        flat: false,
        border: 1.0,
        fill: Fill::Hollow,
        field: Field::Underlined,
        bar: Bar::Blocks,
        tabs: TabBar::Boxes,
        rows: Rows::Stripes,
        shadow: 0,
        shadow_strength: 1.0,
        highlight: 0.22,
        hover: 1.0,
        pattern_strength: 1.0,
        focus: 1.5,
        ornaments: true,
        caps: true,
        padding: vec2(14.0, 6.0),
        height: 32.0,
        gap: 10.0,
        card_padding: 18.0,
    };
    /// Round lines and no fills, on the colour of the window.
    pub const OUTLINE: Self = Self {
        name: Cow::Borrowed("Outline"),
        corner: 14.0,
        cut: 0.0,
        flat: true,
        border: 1.5,
        fill: Fill::Outline,
        field: Field::Boxed,
        bar: Bar::Framed,
        tabs: TabBar::Boxes,
        rows: Rows::Lines,
        shadow: 0,
        shadow_strength: 1.0,
        highlight: 0.22,
        hover: 1.0,
        pattern_strength: 1.0,
        focus: 1.5,
        ornaments: false,
        caps: false,
        padding: vec2(16.0, 6.0),
        height: 32.0,
        gap: 10.0,
        card_padding: 20.0,
    };
    /// Buttons that stand up like keys, fields sunk into the page, and cards that float above it.
    pub const RAISED: Self = Self {
        name: Cow::Borrowed("Raised"),
        corner: 6.0,
        cut: 0.0,
        flat: false,
        border: 1.0,
        fill: Fill::Raised,
        field: Field::Sunk,
        bar: Bar::Smooth,
        tabs: TabBar::Pills,
        rows: Rows::Stripes,
        shadow: 24,
        shadow_strength: 1.0,
        highlight: 0.22,
        hover: 1.0,
        pattern_strength: 1.0,
        focus: 1.5,
        ornaments: false,
        caps: false,
        padding: vec2(14.0, 6.0),
        height: 34.0,
        gap: 10.0,
        card_padding: 18.0,
    };
    /// The built-in styles.
    pub const ALL: [Self; 5] = [Self::SOFT, Self::PLAIN, Self::TECHNICAL, Self::OUTLINE, Self::RAISED];

    /// The same style under another name.
    pub fn named(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.name = name.into();
        self
    }
    /// The style with some parts changed.
    pub fn with(mut self, change: impl FnOnce(&mut Self)) -> Self {
        change(&mut self);
        self
    }
}
