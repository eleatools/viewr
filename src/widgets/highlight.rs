//! Text with parts of it marked.

use crate::theme::{Overrides, THICK, Theme, theme};
use egui::{
    FontSelection, Galley, Label, Response, Role, Stroke, TextFormat, Ui, WidgetInfo, WidgetText,
    text::{ByteIndex, LayoutJob, LayoutSection, TextWrapping},
};
use std::{ops::Range, sync::Arc};

/// What stands for the rest of a text that does not fit.
const ELLIPSIS: char = '…';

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
    /// it hides something that is.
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
            let line = one_line(ui, text, &parts, t, ui.available_width());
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
        one_line(ui, self.text, &self.parts, &self.over.on(theme(ui)), width)
    }
}

/// The text with its parts marked.
fn job(ui: &Ui, text: WidgetText, parts: &[Range<usize>], t: &Theme) -> LayoutJob {
    let mut job = plain_job(ui, text);
    mark(&mut job, parts, t);
    job
}

fn plain_job(ui: &Ui, text: WidgetText) -> LayoutJob {
    Arc::unwrap_or_clone(text.into_layout_job(ui.style(), FontSelection::Default, ui.text_valign()))
}

/// The same on one line that is no wider than this.
fn one_line(ui: &Ui, text: WidgetText, parts: &[Range<usize>], t: &Theme, width: f32) -> Arc<Galley> {
    let mut plain = plain_job(ui, text);
    plain.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    let mut whole = plain.clone();
    mark(&mut whole, parts, t);
    let line = ui.painter().layout_job(whole);
    let Some(row) = line.rows.first().filter(|_| line.elided) else { return line };
    // egui gives the ellipsis the look of what is before it. It is to have that of what it hides.
    let seen = row.char_count_excluding_newline().0.saturating_sub(1);
    let end = plain.text.char_indices().nth(seen).map_or(plain.text.len(), |(at, _)| at);
    let parts = joined(&plain.text, parts);
    let hides = parts.last().is_some_and(|part| part.end > end);
    if hides == parts.iter().any(|part| part.start < end && part.end >= end) {
        return line;
    }
    let mut parts: Vec<_> = parts.into_iter().filter(|part| part.start < end).collect();
    plain.text.truncate(end);
    plain.text.push(ELLIPSIS);
    if hides {
        parts.push(end..plain.text.len());
    }
    plain.sections.retain(|section| section.byte_range.start.0 < end.max(1));
    if let Some(last) = plain.sections.last_mut() {
        last.byte_range.end = ByteIndex(plain.text.len());
    }
    plain.wrap = TextWrapping::no_max_width();
    mark(&mut plain, &parts, t);
    let mut line = Arc::unwrap_or_clone(ui.painter().layout_job(plain));
    line.elided = true;
    Arc::new(line)
}

/// Marks these parts of the text, whatever else they look like.
fn mark(job: &mut LayoutJob, parts: &[Range<usize>], t: &Theme) {
    let parts = joined(&job.text, parts);
    for section in std::mem::take(&mut job.sections) {
        let (from, end) = (section.byte_range.start.0, section.byte_range.end.0);
        let mut add = |range: Range<usize>, marked: bool| {
            let mut format = section.format.clone();
            if marked {
                let color = t.palette.accent;
                format = TextFormat { background: t.highlight(color), underline: Stroke::new(THICK, color), ..format };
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
