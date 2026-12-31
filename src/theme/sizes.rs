//! Lengths that hold wherever a component has none of its own.

use egui::{Vec2, vec2};

/// The longest a length can be, so that a mistake in one does no harm.
const LONGEST: f32 = 10_000.0;

/// The sizes components have unless one of them is given its own, in points beside text of the usual size, 13.5. They grow and
/// shrink with the text. Change them for the whole app or for a section:
///
/// ```
/// use viewr::Theme;
/// let theme = Theme::default().sizes(|s| {
///     s.dialog_width = 520.0;
///     s.list_height = 500.0;
/// });
/// ```
///
/// A size that is not a number, or is below 0, counts as the default.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Sizes {
    /// The narrowest a [`Menu`](crate::Menu) gets.
    pub menu_width: f32,
    /// The tallest a list or a menu gets before it scrolls.
    pub list_height: f32,
    /// The widest a tooltip gets.
    pub tooltip_width: f32,
    /// The width of a [`Dialog`](crate::Dialog).
    pub dialog_width: f32,
    /// The width of the palette of [`Actions`](crate::Actions).
    pub palette_width: f32,
    /// The tallest the detail of a dialog gets before it scrolls.
    pub detail_height: f32,
    /// The width of a [`Sidebar`](crate::Sidebar) until the user drags its edge.
    pub sidebar_width: f32,
    /// The widest a notice gets.
    pub notice_width: f32,
    /// The narrowest a [`Column`](crate::Column) without a width gets.
    pub column_width: f32,
    /// The narrowest a cell of a [`Grid`](crate::Grid) gets.
    pub cell_width: f32,
    /// The size of a check box and of a radio button.
    pub mark: f32,
    /// The size of a switch.
    pub switch: Vec2,
    /// The size of the handle of a slider.
    pub handle: f32,
    /// The height of a progress bar.
    pub progress: f32,
    /// The size of a progress ring.
    pub ring: f32,
    /// The widest a [`popover`](crate::popover) gets.
    pub popover_width: f32,
    /// How far apart the lines or dots of a [`Pattern`](crate::Pattern) are.
    pub pattern: f32,
}

impl Sizes {
    /// The sizes of a new theme.
    pub const DEFAULT: Self = Self {
        menu_width: 180.0,
        list_height: 320.0,
        tooltip_width: 280.0,
        dialog_width: 420.0,
        palette_width: 520.0,
        detail_height: 140.0,
        sidebar_width: 220.0,
        notice_width: 340.0,
        column_width: 80.0,
        cell_width: 300.0,
        mark: 18.0,
        switch: vec2(36.0, 20.0),
        handle: 16.0,
        progress: 10.0,
        ring: 56.0,
        popover_width: 280.0,
        pattern: 24.0,
    };

    /// The sizes, with the default in place of those that are of no use.
    pub(super) fn sound(mut self) -> Self {
        let usual = Self::DEFAULT;
        for (size, usual) in [
            (&mut self.menu_width, usual.menu_width),
            (&mut self.list_height, usual.list_height),
            (&mut self.tooltip_width, usual.tooltip_width),
            (&mut self.dialog_width, usual.dialog_width),
            (&mut self.palette_width, usual.palette_width),
            (&mut self.detail_height, usual.detail_height),
            (&mut self.sidebar_width, usual.sidebar_width),
            (&mut self.notice_width, usual.notice_width),
            (&mut self.column_width, usual.column_width),
            (&mut self.cell_width, usual.cell_width),
            (&mut self.mark, usual.mark),
            (&mut self.switch.x, usual.switch.x),
            (&mut self.switch.y, usual.switch.y),
            (&mut self.handle, usual.handle),
            (&mut self.progress, usual.progress),
            (&mut self.ring, usual.ring),
            (&mut self.popover_width, usual.popover_width),
            (&mut self.pattern, usual.pattern),
        ] {
            *size = usable(*size).unwrap_or(usual);
        }
        self
    }
}

/// A length that can be drawn with.
pub(crate) fn usable(length: f32) -> Option<f32> {
    (length >= 0.0).then(|| length.min(LONGEST))
}

impl Default for Sizes {
    fn default() -> Self {
        Self::DEFAULT
    }
}
