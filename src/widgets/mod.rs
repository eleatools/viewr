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

mod button;
mod card;
mod dialog;
mod dropdown;
#[cfg(feature = "file-picker")]
mod file_picker;
mod grid;
mod marks;
mod menu;
mod notice;
mod popup;
mod progress;
mod slider;
mod status;
mod table;
mod tabs;
mod text_input;
mod title_bar;
mod toggle;
mod window;

pub use button::{Button, ButtonKind};
pub use card::Card;
pub use dialog::{Answer, Dialog};
pub use dropdown::Dropdown;
#[cfg(feature = "file-picker")]
pub use file_picker::{FilePicker, Picked, PickerWords};
pub use grid::{Grid, GridCells};
pub use menu::{Menu, MenuBar, MenuItem};
pub use notice::{Notices, notify, show_notices};
pub use popup::tooltip;
pub use progress::Progress;
pub use slider::Slider;
pub use status::Status;
pub use table::{Column, Sort, Table, TableResponse, TableRow};
pub use tabs::Tabs;
pub use text_input::TextInput;
pub use title_bar::{TitleBar, WindowButton};
pub use toggle::{Checkbox, Radio, Switch};
pub use window::{Page, Sidebar, StatusBar};

#[cfg(test)]
pub(crate) use button::colors as button_colors;

use crate::theme::{Overrides, Theme};
use egui::{Color32, FontId, Galley, Response, Ui, text::LayoutJob, text::TextWrapping};
use std::sync::Arc;

/// Text on one line, with an ellipsis when it is wider than this.
fn one_line(ui: &Ui, text: String, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text, font, color);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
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
