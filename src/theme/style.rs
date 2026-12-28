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
    /// A border only, filled under the pointer.
    Hollow,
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
}

/// How progress is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Bar {
    /// One continuous bar.
    Smooth,
    /// A row of blocks.
    Blocks,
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
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Style {
    /// The name to show in a list of styles.
    pub name: Cow<'static, str>,
    /// Rounding of controls in points. Cards and lists are rounded half as much again.
    pub corner: f32,
    /// Size of the cut taken off two opposite corners, in place of rounding. 0 for none.
    pub cut: f32,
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
    /// Blur of the shadow under cards. 0 for none; lists that open always have a small one.
    pub shadow: u8,
    /// An accent tab on the top edge of cards and hatch marks on the bottom edge.
    pub ornaments: bool,
    /// Captions in monospace capitals.
    pub caps: bool,
    /// Space between the edge of a control and its text.
    pub padding: Vec2,
    /// Smallest height of a control.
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
        border: 0.0,
        fill: Fill::Tint,
        field: Field::Filled,
        bar: Bar::Smooth,
        tabs: TabBar::Pills,
        shadow: 18,
        ornaments: false,
        caps: false,
        padding: vec2(14.0, 6.0),
        height: 32.0,
        gap: 10.0,
        card_padding: 18.0,
    };
    /// Near-square boxes with hairline borders, set close together.
    pub const PLAIN: Self = Self {
        name: Cow::Borrowed("Plain"),
        corner: 2.0,
        cut: 0.0,
        border: 1.0,
        fill: Fill::Solid,
        field: Field::Boxed,
        bar: Bar::Smooth,
        tabs: TabBar::Line,
        shadow: 0,
        ornaments: false,
        caps: false,
        padding: vec2(10.0, 4.0),
        height: 26.0,
        gap: 8.0,
        card_padding: 14.0,
    };
    /// Cut corners, outlines, underlined fields, capitals and accent marks.
    pub const TECHNICAL: Self = Self {
        name: Cow::Borrowed("Technical"),
        corner: 0.0,
        cut: 7.0,
        border: 1.0,
        fill: Fill::Hollow,
        field: Field::Underlined,
        bar: Bar::Blocks,
        tabs: TabBar::Boxes,
        shadow: 0,
        ornaments: true,
        caps: true,
        padding: vec2(12.0, 4.0),
        height: 26.0,
        gap: 8.0,
        card_padding: 14.0,
    };
    /// The built-in styles.
    pub const ALL: [Self; 3] = [Self::SOFT, Self::PLAIN, Self::TECHNICAL];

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
