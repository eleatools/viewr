//! Text to fill in.

use super::{
    form_field::{describe, wrong},
    marks::{cross, eye},
    one_line,
    popup::show_tooltip,
    suggestions::{Keys, Suggestions},
};
use crate::theme::{Overrides, Theme, margin, usable};
use egui::{Color32, Frame, Id, Margin, Pos2, Rect, Response, RichText, Role, ScrollArea, Sense, Shape, TextEdit, Ui, WidgetInfo, pos2};
use std::sync::Arc;

/// The width of a button at the end of a field, the widest its unit gets, and the space before the unit.
pub(super) const END: f32 = 24.0;
const UNIT: f32 = 80.0;
const BEFORE_UNIT: f32 = 6.0;
/// The most lines a field is high.
const LINES: usize = 1000;

/// A field for text.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, name: &mut String, notes: &mut String, find: &mut String, city: &mut String) {
/// use viewr::TextInput;
///
/// let problem = name.is_empty().then_some("A name is needed");
/// TextInput::new(name).hint("Name").error(problem).show(ui);
/// TextInput::new(notes).lines(4).show(ui);
/// TextInput::new(find).hint("Search").clear("Clear the search").show(ui);
/// TextInput::new(city).suggestions(&["Athens", "Berlin", "Lisbon"]).show(ui);
/// # }
/// ```
///
/// In a [`FormField`](crate::FormField) it has its name above it.
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct TextInput<'a> {
    value: &'a mut String,
    hint: String,
    error: Option<String>,
    password: bool,
    reveal: Option<String>,
    clear: Option<String>,
    unit: String,
    suggestions: Option<Suggestions<'a>>,
    lines: usize,
    autofocus: bool,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(['a] TextInput<'a>);

impl<'a> TextInput<'a> {
    /// A field that edits this text.
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            hint: String::new(),
            error: None,
            password: false,
            reveal: None,
            clear: None,
            unit: String::new(),
            suggestions: None,
            lines: 1,
            autofocus: false,
            width: None,
            over: Overrides::default(),
        }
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
    /// The same, with a button at the end that shows the text until it is pressed again. `label` says what the button does.
    pub fn reveal(mut self, label: impl Into<String>) -> Self {
        self.reveal = Some(label.into());
        self.password()
    }
    /// Adds a button at the end that empties the field, while there is something in it. `label` says what the button does.
    pub fn clear(mut self, label: impl Into<String>) -> Self {
        self.clear = Some(label.into());
        self
    }
    /// Shows a unit at the end, such as `"kg"`. It is not a part of the text.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }
    /// Opens a list under the field of those of these texts that have what was typed in them, to choose from with the up and down keys
    /// and Enter, or a click. Any other text can be typed too. A click or the down key in the field shows all of them.
    ///
    /// They can be others in each frame, such as what a server finds. A password, or a field of several lines, has none.
    pub fn suggestions(mut self, texts: &'a [impl AsRef<str>]) -> Self {
        self.suggestions = Some(Suggestions::new(texts));
        self
    }
    /// Takes text of several lines, in a field as high as this many. More are scrolled. Passwords stay on one line.
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.clamp(1, LINES);
        self
    }
    /// Gives the field the keyboard when it appears, such as in a dialog that opens.
    pub fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }
    /// The width in points. Without it, the field takes the width there is.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the field. The response is `changed` when the text was edited.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, hint, error, password, reveal, clear, unit, suggestions, lines, autofocus, width, over } = self;
        over.show(ui, |ui, t| {
            // The body is drawn behind the text once its size and whether it has the keyboard are known.
            let slot = ui.painter().add(Shape::Noop);
            let line = ui.fonts_mut(|f| f.row_height(&t.text_font()));
            let around = margin(t.padding().x, (t.control_height() - line) / 2.0);
            let buttons = usize::from(reveal.is_some()) + usize::from(clear.is_some());
            let unit = Unit::new(ui, t, unit);
            let end = unit.room(t) + buttons as f32 * t.scaled(END);
            let pad = Margin { right: margin(f32::from(around.right) + end, 0.0).right, ..around };
            let inner = width.map_or(f32::INFINITY, |w| w.max(pad.sum().x));
            let shown = ui.next_auto_id().with("viewr.reveal");
            // Only while the field stays: one that comes back, such as in a dialog, starts hidden.
            let frame = ui.ctx().cumulative_frame_nr();
            let open = reveal.is_some() && ui.data(|d| d.get_temp::<u64>(shown)).is_some_and(|last| last + 1 >= frame);
            let hidden = password && !open;

            let several = lines > 1 && !password;
            let suggestions = suggestions.filter(|_| !several && !password);
            let keys = suggestions.as_ref().map(|_| Keys::take(ui, t, ui.next_auto_id().with("viewr.suggestions")));
            let edit = if several { TextEdit::multiline(value).desired_rows(lines) } else { TextEdit::singleline(value) };
            let edit = edit.hint_text(hint).password(hidden).frame(Frame::NONE.inner_margin(pad)).desired_width(inner);
            let mut r = if several {
                let height = lines as f32 * line + around.sum().y;
                let area = ScrollArea::vertical().id_salt(ui.next_auto_id().with("viewr.lines")).max_height(height);
                let area = area.min_scrolled_height(height).show(ui, |ui| ui.add(edit));
                // What is seen of it.
                area.inner.with_new_rect(area.inner_rect)
            } else {
                ui.add(edit)
            };
            if autofocus && ui.is_visible() {
                let now = ui.ctx().cumulative_frame_nr();
                let before = ui.data_mut(|d| d.get_temp_mut_or_default::<Option<u64>>(r.id.with("seen")).replace(now));
                if before.is_none_or(|before| before + 1 < now) {
                    r.request_focus();
                }
            }

            let first = pos2(r.rect.right() - f32::from(around.right), r.rect.top() + t.control_height() / 2.0);
            let mut ends = Ends { rect: r.rect, at: first };
            if let Some(label) = reveal {
                let id = r.id.with("reveal");
                let button = ends.button(ui, t, id, Sense::click(), &label, |c, color| eye(t, c, hidden, color));
                button.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), !hidden, &label));
                let show = hidden == button.clicked();
                ui.data_mut(|d| {
                    if show {
                        d.insert_temp(shown, frame);
                    } else {
                        d.remove::<u64>(shown);
                    }
                });
            }
            if let Some(label) = clear.filter(|_| !value.is_empty()) {
                // Without the keyboard, where emptying the field takes no more than selecting its text.
                let button = ends.button(ui, t, r.id.with("clear"), Sense::CLICK, &label, |c, color| cross(t, c, color));
                button.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &label));
                if button.clicked() {
                    value.clear();
                    r.mark_changed();
                    r.request_focus();
                }
            }
            ends.unit(ui, t, unit);
            if let (Some(keys), Some(suggestions)) = (keys, suggestions) {
                keys.show(ui, t, &mut r, value, &suggestions);
            }

            let edge = if error.is_some() || wrong(ui) { Some(t.palette.error) } else { r.has_focus().then_some(t.palette.accent) };
            ui.painter().set(slot, t.field(r.rect, edge));
            if let Some(error) = error {
                describe(ui, r.id, &error, true);
                ui.label(RichText::new(error).small().color(t.palette.error));
            }
            r
        })
    }
}

/// The unit of a field.
pub(super) struct Unit(Option<Arc<egui::Galley>>);

impl Unit {
    pub fn new(ui: &Ui, t: &Theme, unit: String) -> Self {
        Self((!unit.is_empty()).then(|| one_line(ui, unit, t.text_font(), t.palette.muted, t.scaled(UNIT))))
    }
    pub fn room(&self, t: &Theme) -> f32 {
        self.0.as_ref().map_or(0.0, |text| text.size().x + t.scaled(BEFORE_UNIT))
    }
}

/// What stands at the end of a field, filled from the right.
pub(super) struct Ends {
    pub rect: Rect,
    /// Where the next one ends, in the middle of the first line.
    pub at: Pos2,
}

impl Ends {
    /// A button that shows a mark.
    pub fn button(
        &mut self,
        ui: &Ui,
        t: &Arc<Theme>,
        id: Id,
        sense: Sense,
        label: &str,
        mark: impl FnOnce(Pos2, Color32) -> Shape,
    ) -> Response {
        let (width, height) = (t.scaled(END), t.control_height());
        let place = Rect::from_min_max(self.at - egui::vec2(width, height / 2.0), self.at + egui::vec2(0.0, height / 2.0));
        self.at.x -= width;
        let r = ui.interact(place.intersect(self.rect), id, sense).on_hover_cursor(egui::CursorIcon::Default);
        let color = if r.hovered() { t.palette.text } else { t.palette.muted };
        ui.painter().with_clip_rect(self.rect.intersect(ui.clip_rect())).add(mark(place.center(), color));
        if r.has_focus() {
            ui.painter().add(t.surface(place.shrink(2.0), t.style.corner, Color32::TRANSPARENT, t.ring()));
        }
        if !label.is_empty() {
            show_tooltip(t, &r, label);
        }
        r
    }
    pub fn unit(&mut self, ui: &Ui, t: &Theme, unit: Unit) {
        let Some(text) = unit.0 else { return };
        let at = pos2(self.at.x - text.size().x, self.at.y - text.size().y / 2.0);
        ui.painter().with_clip_rect(self.rect.intersect(ui.clip_rect())).galley(at, text, t.palette.muted);
    }
}
