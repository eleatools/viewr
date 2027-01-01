//! The components. Each finds its theme by itself and is drawn with `show`, or with egui's `ui.add`.

/// Gives a component the methods that change its theme, and makes it an egui widget. The first form is for a component that is
/// not a widget because it holds others.
macro_rules! component {
    (container [$($generics:tt)*] $name:ident $(<$($args:tt),*>)?) => {
        impl<$($generics)*> $name $(<$($args),*>)? {
            /// Draws this one in another style.
            pub fn style(mut self, style: crate::Style) -> Self {
                self.over.style = Some(style);
                self
            }
            /// Draws this one with another palette.
            pub fn palette(mut self, palette: crate::Palette) -> Self {
                self.over.palette = Some(palette);
                self
            }
            /// Draws this one with another accent.
            pub fn accent(mut self, accent: egui::Color32) -> Self {
                self.over.accent = Some(accent);
                self
            }
        }
    };
    ([$($generics:tt)*] $name:ident $(<$($args:tt),*>)?) => {
        component!(container [$($generics)*] $name $(<$($args),*>)?);
        impl<$($generics)*> $name $(<$($args),*>)? {
            /// Explains this one while the pointer rests on it, also when it is switched off.
            pub fn tooltip(mut self, text: impl Into<String>) -> Self {
                self.over.tooltip = Some(text.into());
                self
            }
        }
        impl<$($generics)*> egui::Widget for $name $(<$($args),*>)? {
            fn ui(self, ui: &mut egui::Ui) -> egui::Response {
                self.show(ui)
            }
        }
    };
}

mod actions;
mod badge;
mod banner;
mod button;
mod card;
mod collapsible;
mod copy_button;
mod dialog;
mod dropdown;
mod empty_state;
#[cfg(feature = "file-picker")]
mod file_picker;
mod form_field;
mod grid;
mod highlight;
mod icon;
mod list;
mod marks;
mod menu;
mod notice;
mod number_input;
mod options;
mod palette;
mod popup;
mod progress;
mod reorder;
mod search;
mod slider;
mod split;
mod status;
mod status_dot;
mod suggestions;
mod table;
mod tabs;
mod text_input;
mod title_bar;
mod toggle;
mod visible;
mod window;

pub use actions::{Action, Actions};
pub use badge::Badge;
pub use banner::Banner;
pub use button::{Button, ButtonKind};
pub use card::Card;
pub use collapsible::Collapsible;
pub use copy_button::CopyButton;
pub use dialog::{Answer, Dialog};
pub use dropdown::Dropdown;
pub use empty_state::EmptyState;
#[cfg(feature = "file-picker")]
pub use file_picker::{FilePicker, Picked, PickerWords};
pub use form_field::FormField;
pub use grid::{Grid, GridCells};
pub use highlight::Highlight;
pub use icon::Icon;
pub use list::List;
pub use menu::{Menu, MenuBar, MenuItem};
pub use notice::{Notice, Notices, notify, show_notices};
pub use number_input::NumberInput;
pub use popup::{popover, tooltip};
pub use progress::{Progress, Spinner};
pub use reorder::Moved;
pub use slider::{RangeSlider, Slider};
pub use split::{Split, SplitPanes};
pub use status::Status;
pub use status_dot::StatusDot;
pub use table::{Column, Sort, Table, TableResponse, TableRow};
pub use tabs::Tabs;
pub use text_input::TextInput;
pub use title_bar::{TitleBar, WindowButton};
pub use toggle::{Checkbox, Radio, Switch};
pub use visible::visible_text;
pub use window::{Page, Pattern, Sidebar, StatusBar};

#[cfg(test)]
pub(crate) use {
    badge::colors as badge_colors,
    button::{colors as button_colors, held as held_colors},
};

use crate::theme::{Overrides, Theme};
use egui::{Color32, FontId, Galley, Response, ScrollArea, Ui, text::LayoutJob, text::TextWrapping};
use std::sync::Arc;

/// Shows contents that are scrolled when they are higher than the area. They get at least the height of the handle of a scroll bar:
/// egui panics when a shorter bar is pressed, and a bar can still be pressed while it fades out after the contents have gone.
fn scroll<R>(ui: &mut Ui, area: ScrollArea, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let contents = |ui: &mut Ui| {
        ui.set_min_height(ui.spacing().scroll.handle_min_length);
        contents(ui)
    };
    area.show(ui, contents).inner
}

/// Text on one line, with an ellipsis when it is wider than this, and a mark for what would not be seen.
fn one_line(ui: &Ui, text: String, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let width = width.max(0.0);
    let mut job = LayoutJob::simple_singleline(visible::on_line(&text, font.size, width).into_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

impl Overrides {
    /// Draws a component with its theme and its tooltip.
    fn show(mut self, ui: &mut Ui, draw: impl FnOnce(&mut Ui, &Arc<Theme>) -> Response) -> Response {
        let tooltip = self.tooltip.take();
        self.alone(ui, |ui, t| {
            let r = draw(ui, t);
            if let Some(text) = tooltip {
                popup::show_tooltip(t, &r, &text);
            }
            r
        })
    }
}
