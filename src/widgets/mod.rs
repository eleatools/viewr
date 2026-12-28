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
        impl<$($generics)*> egui::Widget for $name $(<$($args),*>)? {
            fn ui(self, ui: &mut egui::Ui) -> egui::Response {
                self.show(ui)
            }
        }
    };
}

mod button;
mod card;
mod dropdown;
mod progress;
mod slider;
mod text_input;
mod toggle;

pub use button::{Button, ButtonKind};
pub use card::Card;
pub use dropdown::Dropdown;
pub use progress::Progress;
pub use slider::Slider;
pub use text_input::TextInput;
pub use toggle::{Checkbox, Switch};

#[cfg(test)]
pub(crate) use button::colors as button_colors;
