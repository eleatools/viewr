//! Text with parts of it marked.

use super::visible::{ELLIPSIS, end, moved, visible_text};
use crate::theme::{Overrides, THICK, Theme, theme};
use egui::{
    Color32, FontSelection, Galley, Label, Response, Role, Stroke, TextFormat, Ui, WidgetInfo, WidgetText,
    epaint::text::Row,
    text::{ByteIndex, LayoutJob, LayoutSection, TextWrapping},
};
use std::{borrow::Cow, ops::Range, sync::Arc};

/// Text with parts of it marked, such as what a search found.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, text: &str, find: &str) {
/// use viewr::Highlight;
///
/// let found = text.match_indices(find).map(|(at, part)| at..at + part.len());
/// Highlight::new(text, found).show(ui);
/// # }
/// ```
///
/// Your app does the searching. To ignore case, search in `text.to_ascii_lowercase()`, where everything keeps its place. In
/// `to_lowercase()` it may not.
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Highlight {
    text: WidgetText,
    parts: Vec<Range<usize>>,
    truncate: bool,
    pub(super) over: Overrides,
}

component!([] Highlight);

impl Highlight {
    /// Text with these parts marked, given as ranges of its bytes, in any order. A [`RichText`](egui::RichText) keeps its size, font
    /// and colour.
    pub fn new(text: impl Into<WidgetText>, parts: impl IntoIterator<Item = Range<usize>>) -> Self {
        Self { text: text.into(), parts: parts.into_iter().collect(), truncate: false, over: Overrides::default() }
    }
    /// Keeps it on one line, which ends in an ellipsis when it does not fit, such as in the cell of a table. The ellipsis is marked when
    /// it hides something that is, and characters that would not be seen show as [`visible_text`](crate::visible_text) has them.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    /// Draws the text.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { text, parts, truncate, over } = self;
        over.show(ui, |ui, t| {
            if !truncate {
                return ui.add(Label::new(job(ui, text, &parts, t)));
            }
            let whole = text.text().to_owned();
            let line = one_line(ui, text, &parts, t, ui.available_width(), None);
            let cut = line.text() != whole;
            let r = ui.add(Label::new(line).show_tooltip_when_elided(false));
            if cut {
                r.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), &whole));
            }
            r
        })
    }

    /// The text on one line of at most this width, as [`truncate`](Self::truncate) has it, for components of your own that place their
    /// text themselves:
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, row: egui::Rect) {
    /// let line = viewr::Highlight::new("Marked", [0..4]).layout(ui, row.width());
    /// ui.painter().galley(row.min, line, viewr::theme(ui).palette.text);
    /// # }
    /// ```
    pub fn layout(self, ui: &Ui, width: f32) -> Arc<Galley> {
        one_line(ui, self.text, &self.parts, &self.over.on(theme(ui)), width, None)
    }
}

/// Text of a component on one line, with these parts marked. They have the colour of text, as others would be hard to read on a mark.
pub(super) fn marked_line(ui: &Ui, t: &Theme, text: String, parts: &[Range<usize>], color: Color32, width: f32) -> Arc<Galley> {
    one_line(ui, LayoutJob::simple_singleline(text, t.text_font(), color).into(), parts, t, width, Some(t.palette.text))
}

/// The text with its parts marked.
fn job(ui: &Ui, text: WidgetText, parts: &[Range<usize>], t: &Theme) -> LayoutJob {
    let mut job = plain_job(ui, text);
    mark(&mut job, parts, t, None);
    job
}

fn plain_job(ui: &Ui, text: WidgetText) -> LayoutJob {
    Arc::unwrap_or_clone(text.into_layout_job(ui.style(), FontSelection::Default, ui.text_valign()))
}

/// The same on one line that is no wider than this, with a mark for what would not be seen. `ink` is the colour of the marked text,
/// which keeps its own without it.
fn one_line(ui: &Ui, text: WidgetText, parts: &[Range<usize>], t: &Theme, width: f32, ink: Option<Color32>) -> Arc<Galley> {
    let (mut plain, width) = (plain_job(ui, text), width.max(0.0));
    let mut parts = joined(&plain.text, parts);
    let smallest = plain.sections.iter().map(|section| section.format.font_id.size).reduce(f32::min);
    if let Some(at) = end(&plain.text, smallest.unwrap_or(t.text_size), width) {
        cut(&mut plain, &mut parts, at);
    }
    if let Cow::Owned(text) = visible_text(&plain.text) {
        let to = moved(&plain.text);
        parts.iter_mut().for_each(|part| *part = to(part.start)..to(part.end));
        for section in &mut plain.sections {
            section.byte_range = ByteIndex(to(section.byte_range.start.0))..ByteIndex(to(section.byte_range.end.0));
        }
        drop(to);
        plain.text = text;
    }
    let mut whole = plain.clone();
    whole.wrap = TextWrapping::truncate_at_width(width);
    mark(&mut whole, &parts, t, ink);
    let line = ui.painter().layout_job(whole);
    let Some(row) = line.rows.first().filter(|row| line.elided && from_the_start(row, &plain.text)) else { return line };
    // egui gives the ellipsis the look of what is before it. It is to have that of what it hides.
    let seen = row.char_count_excluding_newline().0.saturating_sub(1);
    let at = plain.text.char_indices().nth(seen).map_or(plain.text.len(), |(at, _)| at);
    let hides = parts.last().is_some_and(|part| part.end > at);
    if hides == parts.iter().any(|part| part.start < at && part.end >= at) {
        return line;
    }
    cut(&mut plain, &mut parts, at);
    plain.wrap = TextWrapping::no_max_width();
    mark(&mut plain, &parts, t, ink);
    let mut line = Arc::unwrap_or_clone(ui.painter().layout_job(plain));
    line.elided = true;
    Arc::new(line)
}

/// Whether a line that was cut off shows the start of its text. Of text that is written from right to left, egui shows another part.
fn from_the_start(row: &Row, text: &str) -> bool {
    let seen = &row.glyphs[..row.glyphs.len().saturating_sub(1)];
    // A character that joins the one before it, such as an accent, is drawn as a part of that one.
    let mut before = None;
    seen.iter().zip(text.chars()).all(|(glyph, c)| {
        let joins = before.replace(glyph.chr) == Some(glyph.chr);
        glyph.chr == c || joins
    })
}

/// Puts an ellipsis in place of the text from here on, which is marked when a part of that was. The parts are in their order.
fn cut(job: &mut LayoutJob, parts: &mut Vec<Range<usize>>, at: usize) {
    let hides = parts.last().is_some_and(|part| part.end > at);
    parts.retain(|part| part.start < at);
    if let Some(last) = parts.last_mut() {
        last.end = last.end.min(at);
    }
    job.text.truncate(at);
    job.text.push(ELLIPSIS);
    if hides {
        parts.push(at..job.text.len());
    }
    // The first stays, also when nothing of the text does.
    job.sections.retain(|section| section.byte_range.start.0 < at.max(1));
    if let Some(last) = job.sections.last_mut() {
        last.byte_range.end = ByteIndex(job.text.len());
    }
}

/// Marks these parts of the text, whatever else they look like, and gives them this colour if there is one.
fn mark(job: &mut LayoutJob, parts: &[Range<usize>], t: &Theme, ink: Option<Color32>) {
    let parts = joined(&job.text, parts);
    for section in std::mem::take(&mut job.sections) {
        let (from, end) = (section.byte_range.start.0, section.byte_range.end.0);
        let mut add = |range: Range<usize>, marked: bool| {
            let mut format = section.format.clone();
            if marked {
                let color = t.palette.accent;
                format = TextFormat { background: t.highlight(color), underline: Stroke::new(THICK, color), ..format };
                format.color = ink.unwrap_or(format.color);
            }
            let leading_space = if range.start == from { section.leading_space } else { 0.0 };
            let byte_range = ByteIndex(range.start)..ByteIndex(range.end);
            job.sections.push(LayoutSection { leading_space, byte_range, format, ..section });
        };
        let mut at = from;
        let first = parts.partition_point(|part| part.end <= from);
        for part in parts[first..].iter().take_while(|part| part.start < end) {
            if part.start > at {
                add(at..part.start, false);
            }
            at = part.end.min(end);
            add(part.start.max(from)..at, true);
        }
        // Empty text keeps its section, which gives it its height.
        if at < end || from == end {
            add(at..end, false);
        }
    }
}

/// The parts in their order, of whole characters that are there. Those that touch are one.
fn joined(text: &str, parts: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut parts: Vec<_> = parts.iter().filter(|part| part.start < part.end.min(text.len())).cloned().collect();
    parts.sort_unstable_by_key(|part| part.start);
    let mut out: Vec<Range<usize>> = Vec::with_capacity(parts.len());
    for part in parts {
        let part = text.floor_char_boundary(part.start)..text.ceil_char_boundary(part.end);
        match out.last_mut() {
            Some(before) if part.start <= before.end => before.end = before.end.max(part.end),
            _ => out.push(part),
        }
    }
    out
}
