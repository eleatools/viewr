//! What there is to see where there is nothing yet.

use super::{Button, Icon};
use crate::theme::Overrides;
use egui::{Label, RichText, Sense, Ui, Vec2};

/// The size of the icon and the title, as a part of ordinary text, and the space above and below it all.
const ICON: f32 = 2.6;
const TITLE: f32 = 1.15;
const AROUND: f32 = 24.0;

/// Says that there is nothing yet and what to do about it, in the middle of the width there is.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::EmptyState;
/// if EmptyState::new("No projects yet").text("They appear here once you make one").action("New project").show(ui) { /* … */ }
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct EmptyState {
    title: String,
    text: String,
    icon: Option<Icon>,
    action: Option<String>,
    over: Overrides,
}

component!(container [] EmptyState);

impl EmptyState {
    /// Says what there is none of.
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), text: String::new(), icon: None, action: None, over: Overrides::default() }
    }
    /// Explains it in a quieter text below.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
    /// Shows an icon above.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    /// Adds a button for what to do about it.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }

    /// Draws it. Returns whether the button was pressed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let Self { title, text, icon, action, over } = self;
        over.section(ui, |ui, t| {
            ui.vertical_centered(|ui| {
                ui.add_space(t.scaled(AROUND));
                if let Some(icon) = icon {
                    let size = t.text_size * ICON;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                    icon.draw(ui, t, rect.center(), size, t.palette.muted);
                }
                ui.add(Label::new(RichText::new(title).size(t.text_size * TITLE).color(t.palette.text)).wrap());
                if !text.is_empty() {
                    ui.add(Label::new(RichText::new(text).color(t.palette.muted)).wrap());
                }
                let pressed = action.is_some_and(|label| Button::new(label).show(ui).clicked());
                ui.add_space(t.scaled(AROUND));
                pressed
            })
            .inner
        })
    }
}
