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
mod menu;
mod notice;
mod popup;
mod progress;
mod slider;
mod status;
mod table;
mod tabs;
mod text_input;
mod toggle;
mod window;

pub use button::{Button, ButtonKind};
pub use card::Card;
pub use dialog::{Answer, Dialog};
pub use dropdown::Dropdown;
pub use menu::{Menu, MenuBar, MenuItem};
pub use notice::{notify, show_notices};
pub use popup::tooltip;
pub use progress::Progress;
pub use slider::Slider;
pub use status::Status;
pub use table::{Column, Sort, Table, TableResponse, TableRow};
pub use tabs::Tabs;
pub use text_input::TextInput;
pub use toggle::{Checkbox, Radio, Switch};
pub use window::{Page, Sidebar, StatusBar};

#[cfg(test)]
pub(crate) use button::colors as button_colors;
#[cfg(test)]
pub(crate) use table::selected as selected_row;

use crate::theme::{Overrides, Theme};
use egui::{Color32, Pos2, Response, Shape, Stroke, Ui, vec2};
use std::sync::Arc;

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

/// The mark of something that opens a list.
fn arrow_down(c: Pos2, color: Color32) -> Shape {
    Shape::line(vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)], Stroke::new(1.5, color))
}
