//! A line of text.

use crate::theme::Overrides;
use egui::{Frame, Margin, Response, RichText, Shape, TextEdit, Ui};

/// A field for a line of text.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, name: &mut String) {
/// let problem = name.is_empty().then_some("A name is needed");
/// viewr::TextInput::new(name).hint("Name").error(problem).show(ui);
/// # }
/// ```
pub struct TextInput<'a> {
    value: &'a mut String,
    hint: String,
    error: Option<String>,
    password: bool,
    autofocus: bool,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(['a] TextInput<'a>);

impl<'a> TextInput<'a> {
    /// A field that edits this text.
    pub fn new(value: &'a mut String) -> Self {
        Self { value, hint: String::new(), error: None, password: false, autofocus: false, width: None, over: Overrides::default() }
    }
    /// The text shown while the field is empty.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
    /// What is wrong with the text, if anything. It is shown under the field.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }
    /// Shows dots in place of the text.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }
    /// Gives the field the keyboard when it appears, such as in a dialog that opens.
    pub fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }
    /// The width in points. Without it, the field takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Draws the field. The response is `changed` when the text was edited.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, hint, error, password, autofocus, width, over } = self;
        over.show(ui, |ui, t| {
            // The body is drawn behind the text once its size and whether it has the keyboard are known.
            let slot = ui.painter().add(Shape::Noop);
            let line = ui.fonts_mut(|f| f.row_height(&t.text_font()));
            let pad = vec2_margin(t.padding().x, (t.control_height() - line) / 2.0);
            let inner = width.map_or(f32::INFINITY, |w| (w - pad.sum().x).max(0.0));
            let edit =
                TextEdit::singleline(value).hint_text(hint).password(password).frame(Frame::NONE.inner_margin(pad)).desired_width(inner);
            let r = ui.add(edit);
            if autofocus && ui.is_visible() {
                let now = ui.ctx().cumulative_frame_nr();
                let before = ui.data_mut(|d| d.get_temp_mut_or_default::<Option<u64>>(r.id.with("seen")).replace(now));
                if before.is_none_or(|before| before + 1 < now) {
                    r.request_focus();
                }
            }
            let edge = if error.is_some() { Some(t.palette.error) } else { r.has_focus().then_some(t.palette.accent) };
            ui.painter().set(slot, t.field(r.rect, edge));
            if let Some(error) = error {
                ui.label(RichText::new(error).small().color(t.palette.error));
            }
            r
        })
    }
}

fn vec2_margin(x: f32, y: f32) -> Margin {
    Margin::symmetric(x.clamp(0.0, 127.0) as i8, y.clamp(0.0, 127.0) as i8)
}
