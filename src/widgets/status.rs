//! What a message is about.

use crate::theme::Theme;
use egui::Color32;

/// What a dialog or a notice is about. It sets the symbol and its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// Something to know, or a question.
    Info,
    /// Something that went well.
    Ok,
    /// Something to be careful about.
    Warn,
    /// Something that went wrong.
    Error,
}

impl Status {
    /// Its colour in this theme, for components of your own that show it: the accent for [`Info`](Self::Info).
    pub fn color(self, t: &Theme) -> Color32 {
        let p = &t.palette;
        match self {
            Self::Info => p.accent,
            Self::Ok => p.ok,
            Self::Warn => p.warn,
            Self::Error => p.error,
        }
    }
}
