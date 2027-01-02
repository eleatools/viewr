//! Ready-made components for [egui], in several styles that can be mixed in one app.
//!
//! ```no_run
//! use viewr::{Button, Card, Palette, Style, TextInput, Theme};
//!
//! # fn app(ctx: &egui::Context, ui: &mut egui::Ui, name: &mut String) {
//! // Once, at start: the theme of the whole app.
//! viewr::install(ctx, Theme::new(Style::SOFT, Palette::TEAL_DARK));
//!
//! // In every frame: components find the theme by themselves.
//! Card::new("Project").show(ui, |ui| {
//!     TextInput::new(name).hint("Name").show(ui);
//!     if Button::new("Save").primary().show(ui).clicked() { /* … */ }
//! });
//! # }
//! ```
//!
//! Each can be tried [in a browser](https://eleatools.github.io/viewr/), with its options and the code to copy.
//!
//! # Themes
//!
//! A [`Theme`] is a [`Style`] (shapes, spacing, how each component is drawn), a [`Palette`] (colours), a [`Density`]
//! (how much room things take), [`Fonts`] and [`Sizes`] (how wide or high components are unless told). Each can be replaced
//! without touching the others, so every style works with every palette.
//!
//! A component uses the nearest theme:
//!
//! 1. its own: `Button::new("Publish").accent(green)`; every component has `style`, `palette` and `accent`;
//! 2. that of the section it is in, made with [`theme_scope`];
//! 3. that of the app, set with [`install`], or with [`follow_system`] for a light and a dark one.
//!
//! A section or a component changes only what it names. One that sets an accent still follows the app's style, also when the
//! user changes it in your settings.
//!
//! egui's own widgets follow the theme's colours, corners, spacing and fonts, inside sections too.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod theme;
mod widgets;

pub use egui;
pub use theme::{
    Bar, DataColors, Density, Field, Fill, Fonts, Overrides, Palette, Rows, Sizes, Style, TabBar, Theme, contrast, follow_system, install,
    theme, theme_scope,
};
pub use widgets::{
    Action, Actions, Answer, Badge, Banner, Button, ButtonKind, Card, Checkbox, Collapsible, Column, CopyButton, Dialog, Dropdown,
    EmptyState, FormField, Grid, GridCells, Highlight, Icon, List, Menu, MenuBar, MenuItem, Moved, Notice, Notices, NumberInput, Page,
    Pattern, Progress, Radio, RangeSlider, Sidebar, Slider, Sort, Spinner, Split, SplitPanes, Status, StatusBar, StatusDot, Switch, Table,
    TableResponse, TableRow, Tabs, TextInput, TitleBar, WindowButton, notify, popover, show_notices, tooltip, visible_text,
};
#[cfg(feature = "file-picker")]
pub use widgets::{FilePicker, Picked, PickerWords};

#[cfg(test)]
mod tests;
