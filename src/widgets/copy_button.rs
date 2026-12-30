//! A button that copies.

use super::{Button, ButtonKind, Icon, marks};
use crate::theme::Overrides;
use egui::{Response, Ui};
use std::time::Duration;

/// The seconds for which it shows that it copied.
const SHOWN: f64 = 2.0;

/// A button that puts text on the clipboard, and shows a tick for a moment once it did.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, key: &str, report: &str) {
/// use viewr::CopyButton;
///
/// CopyButton::new(key).show(ui);
/// CopyButton::new(report).label("Copy the report").show(ui);
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct CopyButton {
    text: String,
    label: Option<String>,
    names: [String; 2],
    kind: ButtonKind,
    over: Overrides,
}

component!([] CopyButton);

impl CopyButton {
    /// A button with only an icon, which copies this text.
    pub fn new(text: impl Into<String>) -> Self {
        let names = ["Copy".into(), "Copied".into()];
        Self { text: text.into(), label: None, names, kind: ButtonKind::default(), over: Overrides::default() }
    }
    /// Puts text beside the icon.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// What the tooltip and a screen reader call a button without a label, before and after it copied, instead of "Copy" and "Copied".
    pub fn names(mut self, copy: impl Into<String>, copied: impl Into<String>) -> Self {
        self.names = [copy.into(), copied.into()];
        self
    }
    /// Sets how much it stands out.
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Draws the button. The response is `clicked` when the text was copied.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { text, label, names: [copy, copied], kind, over } = self;
        let id = ui.next_auto_id().with("viewr.copied");
        let now = ui.input(|i| i.time);
        let left = ui.data(|d| d.get_temp::<f64>(id)).map_or(0.0, |at| at + SHOWN - now);
        let done = left > 0.0;
        if done {
            ui.ctx().request_repaint_after(Duration::from_secs_f64(left));
        }
        let icon = Icon::paint(move |painter, rect, color| _ = painter.add(marks::copy(rect, done, color)));
        let bare = label.is_none();
        let mut button = Button::new(label.unwrap_or(if done { copied } else { copy })).kind(kind).icon(icon);
        if bare {
            button = button.only_icon();
        }
        button.over = over;
        let r = button.show(ui);
        if r.clicked() {
            ui.ctx().copy_text(text);
            ui.data_mut(|d| d.insert_temp(id, now));
            ui.ctx().request_repaint();
        }
        r
    }
}
