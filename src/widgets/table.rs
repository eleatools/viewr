//! Rows and columns.

use super::{
    Menu,
    highlight::marked_line,
    list::{current, inside, keep_arrows, walk},
    marks::{ARROW_ROOM, arrow},
    one_line,
};
use crate::theme::{HAIRLINE, Overrides, THICK, Theme, usable};
use egui::{
    Align, Color32, CursorIcon, Id, IdSalt, Key, Layout, Modifiers, Rect, Response, Role, ScrollArea, Sense, Stroke, Ui, UiBuilder, UiKind,
    Vec2, WidgetInfo, pos2, vec2,
};
use std::{cmp::Ordering, collections::BTreeSet};

/// The narrowest a column can be dragged, unless its own width is less.
const NARROWEST: f32 = 40.0;
/// How wide the edge between two headings is for the pointer, and the space above and below the line that shows it.
const EDGE: f32 = 8.0;
const EDGE_IN: f32 = 5.0;
/// How much higher than a control a row is.
const ROW: f32 = 4.0;
/// The most space between the edge of a cell and its contents.
const PAD: f32 = 12.0;
/// The space between a heading and the middle of its arrow.
const ARROW_AT: f32 = 9.0;
/// Room around a cell for the line that shows that something in it has the keyboard.
const FOCUS_ROOM: Vec2 = vec2(4.0, 2.0);

/// A column of a [`Table`].
#[derive(Debug, Clone)]
pub struct Column {
    title: String,
    width: Option<f32>,
    right: bool,
    sorts: bool,
}

impl Column {
    /// A column with this heading. It shares the width that is left with the others that have none of their own.
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), width: None, right: false, sorts: true }
    }
    /// The width in points, until the user drags the edge of the heading.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }
    /// Puts the heading and the cells on the right, as suits numbers.
    pub fn right(mut self) -> Self {
        self.right = true;
        self
    }
    /// Leaves this column out of those that a click on the heading sorts by.
    pub fn unsorted(mut self) -> Self {
        self.sorts = false;
        self
    }
}

/// The column that a [`Table`] is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    /// The place of the column, from 0.
    pub column: usize,
    /// From the last to the first.
    pub descending: bool,
}

impl Sort {
    /// Turns a comparison around when the order is descending, for use in `sort_by`.
    pub fn order(self, ascending: Ordering) -> Ordering {
        if self.descending { ascending.reverse() } else { ascending }
    }
}

/// What the user did in a [`Table`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct TableResponse {
    /// Another order was chosen: sort the rows.
    pub sorted: bool,
    /// Another row was selected, or others were.
    pub selected: bool,
    /// The row that was double-clicked, or the one the keyboard was on when Enter was pressed.
    pub opened: Option<usize>,
    /// What has the keyboard while the user is among the rows, when they can be selected. With it your program can put the keyboard
    /// there, or add keys of its own.
    pub id: Option<Id>,
}

/// Rows and columns, under headings that stay in place. The rows stay in your program, which draws the ones that can be seen, so
/// there can be any number of them.
///
/// ```
/// # struct File { name: String, size: u64, shared: bool }
/// # fn draw(ui: &mut egui::Ui, files: &mut Vec<File>, sort: &mut Option<viewr::Sort>, selected: &mut Option<usize>) {
/// use viewr::{Column, Switch, Table};
///
/// let columns = [Column::new("Name"), Column::new("Size").width(90.0).right(), Column::new("Shared").width(80.0).unsorted()];
/// let table = Table::new(&columns).sort(sort).select(selected).show(ui, files.len(), |row| {
///     let file = &mut files[row.index()];
///     row.text(&file.name);
///     row.text(file.size.to_string());
///     row.cell(|ui| Switch::new(&mut file.shared, "").show(ui));
/// });
/// if table.sorted && let Some(sort) = *sort {
///     files.sort_by(|a, b| {
///         sort.order(match sort.column {
///             0 => a.name.cmp(&b.name),
///             _ => a.size.cmp(&b.size),
///         })
///     });
/// }
/// # }
/// ```
///
/// The edge of a heading can be dragged to make its column wider, and double-clicked to undo that. When rows can be selected, the
/// arrow keys, Page Up, Page Down, Home and End move the selection. When [several](Table::select_many) can be, Shift extends it, Ctrl
/// adds or takes away a row that is clicked, and Ctrl+A selects them all.
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Table<'a> {
    columns: &'a [Column],
    id: Option<Id>,
    key: Keys<'a>,
    sort: Option<&'a mut Option<Sort>>,
    select: Select<'a>,
    height: Option<f32>,
    reveal: Option<usize>,
    empty: String,
    over: Overrides,
}

component!(container ['a] Table<'a>);

impl<'a> Table<'a> {
    /// A table with these columns.
    pub fn new(columns: &'a [Column]) -> Self {
        Self {
            columns,
            id: None,
            key: Keys(None),
            sort: None,
            select: Select::None,
            height: None,
            reveal: None,
            empty: String::new(),
            over: Overrides::default(),
        }
    }
    /// Keeps the widths of the columns and how far it is scrolled under this name, wherever the table is drawn. Without it they go by
    /// its place among the other components, and start afresh when something before it comes or goes.
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::unique(("viewr.table.id", id)));
        self
    }
    /// Knows each row by a key of its item, such as its number in a database, rather than by its place. An open menu and a field in a
    /// cell then stay with their item when rows come, go or are sorted. No two rows may have the same key.
    ///
    /// ```
    /// # struct Job { id: u64, name: String }
    /// # fn draw(ui: &mut egui::Ui, columns: &[viewr::Column], jobs: &[Job]) {
    /// viewr::Table::new(columns).key(|row| jobs[row].id).show(ui, jobs.len(), |row| {
    ///     row.text(&jobs[row.index()].name);
    ///     row.menu(|ui| _ = viewr::MenuItem::new("Stop").show(ui));
    /// });
    /// # }
    /// ```
    pub fn key<K: std::hash::Hash + std::fmt::Debug>(mut self, key: impl Fn(usize) -> K + 'a) -> Self {
        self.key = Keys(Some(Box::new(move |row| IdSalt::new(key(row)))));
        self
    }
    /// Lets the user choose an order by clicking a heading. The table only shows it: sort the rows when the response says
    /// [`sorted`](TableResponse::sorted).
    pub fn sort(mut self, sort: &'a mut Option<Sort>) -> Self {
        self.sort = Some(sort);
        self
    }
    /// Lets the user select a row. It is kept by its place, so move it along when you sort or remove rows.
    pub fn select(mut self, selected: &'a mut Option<usize>) -> Self {
        self.select = Select::One(selected);
        self
    }
    /// The same for any number of rows.
    pub fn select_many(mut self, selected: &'a mut BTreeSet<usize>) -> Self {
        self.select = Select::Many(selected);
        self
    }
    /// The most height it takes, headings included. More rows than fit are scrolled. Without it, that is the height there
    /// is, or that of all its rows inside something that scrolls already.
    pub fn height(mut self, height: f32) -> Self {
        self.height = usable(height);
        self
    }
    /// Scrolls to this row, only as far as it takes to see all of it. Ask for it once, such as when something was found, as the user
    /// cannot scroll away while it is asked for:
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, columns: &[viewr::Column], names: &[String], found: &mut Option<usize>) {
    /// viewr::Table::new(columns).reveal(found.take()).show(ui, names.len(), |row| row.text(&names[row.index()]));
    /// # }
    /// ```
    pub fn reveal(mut self, row: impl Into<Option<usize>>) -> Self {
        self.reveal = row.into();
        self
    }
    /// What to say when there are no rows.
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = text.into();
        self
    }

    /// Draws the table with this many rows. `row` is called for each that can be seen, to fill its cells from the left.
    pub fn show(mut self, ui: &mut Ui, count: usize, row: impl FnMut(&mut TableRow<'_>)) -> TableResponse {
        std::mem::take(&mut self.over).section(ui, |ui, t| {
            let between = ui.spacing().item_spacing;
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                self.draw(ui, t, between, count, row)
            })
            .inner
        })
    }

    fn draw(mut self, ui: &mut Ui, t: &Theme, between: Vec2, count: usize, mut row: impl FnMut(&mut TableRow<'_>)) -> TableResponse {
        let mut out = TableResponse::default();
        let id = self.id.unwrap_or_else(|| ui.next_auto_id().with("viewr.table"));
        let step = (t.control_height() + t.scaled(ROW)).ceil();
        let mut area = ScrollArea::both().id_salt(id).auto_shrink([false, true]).min_scrolled_height(step);
        let scrolls = || ui.stack().iter().any(|s| s.kind() == Some(UiKind::ScrollArea));
        let height = self.height.map(|h| (h - step).max(step)).or_else(|| scrolls().then_some(f32::INFINITY));
        if let Some(height) = height {
            // As much as it needs, even when what is around it scrolls and has less left on the screen.
            let height = height.min(count as f32 * step + ui.spacing().scroll.allocated_width());
            ui.set_max_height(step + height);
            area = area.max_height(height);
        }
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), step), Sense::hover());
        if count == 0 && !self.empty.is_empty() {
            let (rect, _) = ui.allocate_exact_size(vec2(head.width(), 2.0 * step), Sense::hover());
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, &self.empty, t.text_font(), t.palette.muted);
        }

        let dragged = ui.data(|d| d.get_temp::<Vec<Option<f32>>>(id)).filter(|w| w.len() == self.columns.len());
        let mut dragged = dragged.unwrap_or_else(|| vec![None; self.columns.len()]);
        // egui panics when a bar shorter than its handle is pressed, and it can still be while it fades out after the rows have gone.
        let handle = &mut ui.spacing_mut().scroll.handle_min_length;
        *handle = handle.min(count as f32 * step);
        let top = ui.cursor().top();
        let body = area.show_viewport(ui, |ui, view| {
            let lanes = self.lanes(t, &dragged, ui.max_rect().left(), view.width());
            let width = lanes.last().map_or(0.0, |l| l.1 - ui.max_rect().left()).max(view.width());
            ui.set_min_size(vec2(width, count as f32 * step));
            if count == 0 {
                return lanes;
            }
            // Far down a long table, places are too large for whole points, so rows are placed from what is seen.
            let above = f64::from(view.top());
            let y = |i: usize| (f64::from(top) + (i as f64 * f64::from(step) - above)).round() as f32;
            let seen = ui.clip_rect();
            let at = |y: f32| ((f64::from(y - top) + above) / f64::from(step)).max(0.0) as usize;
            // Only up or down: what is seen from left to right stays.
            let reveal = |ui: &Ui, i: usize| {
                ui.scroll_to_rect(Rect::from_x_y_ranges(seen.left()..=seen.left(), y(i)..=y(i) + step), None);
            };
            if let Some(row) = self.reveal.filter(|row| *row < count) {
                reveal(ui, row);
            }

            let mut focus = None;
            // The keyboard is on this row, and a selection of several goes from the other to it.
            let place = id.with("place");
            let mut range = self.select.range(ui.data(|d| d.get_temp(place)), count);
            if !matches!(self.select, Select::None) {
                let keys = ui.interact(seen, id.with("keys"), Sense::focusable_noninteractive());
                keys.widget_info(|| WidgetInfo::new(Role::Table));
                out.id = Some(keys.id);
                if keys.has_focus() {
                    keep_arrows(ui, keys.id);
                    let (page, now) = ((seen.height() / step) as usize, range.map(|r| r.at));
                    let many = matches!(self.select, Select::Many(_));
                    let (to, open, all, extends) = ui.input_mut(|i| {
                        let extends = i.modifiers.shift;
                        let to = walk(i, now, count, page, true);
                        (to, i.consume_key(Modifiers::NONE, Key::Enter), many && i.consume_key(Modifiers::COMMAND, Key::A), extends)
                    });
                    out.opened = now.filter(|now| open && self.select.has(*now));
                    if all {
                        out.selected |= self.select.all(count);
                    }
                    if let Some(to) = to {
                        out.selected |= self.select.pick(to, &mut range, extends, false);
                        reveal(ui, to);
                    }
                }
                focus = Some(keys);
            }

            let mut within = focus.as_ref().map(|keys| inside(ui, keys.id, count));
            let ui = within.as_mut().unwrap_or(ui);
            for i in at(seen.top())..=at(seen.bottom()).min(count - 1) {
                let rect = Rect::from_min_size(pos2(ui.max_rect().left(), y(i)), vec2(width, step));
                // It takes clicks but not the keyboard, or Tab would stop at every row.
                let own = self.key.of(id, i);
                let r = ui.interact(rect, own, Sense::CLICK);
                let chosen = self.select.has(i);
                let lit = focus.is_some() && ui.rect_contains_pointer(rect);
                let edge = range.is_some_and(|r| r.at == i) && focus.as_ref().is_some_and(Response::has_focus);
                ui.painter().add(t.row(rect, i, chosen, lit));
                if edge {
                    ui.painter().add(t.row_ring(rect));
                }
                let mut cells = TableRow {
                    ui: &mut *ui,
                    t,
                    id: own,
                    index: i,
                    rect,
                    lanes: &lanes,
                    columns: self.columns,
                    next: 0,
                    name: None,
                    texts: None,
                    aloud: edge,
                    response: r,
                    between,
                    indent: 0.0,
                };
                row(&mut cells);
                let TableRow { name, texts, response: r, .. } = cells;
                let name = match (name, texts) {
                    (Some(name), Some(texts)) if edge => Some(format!("{name}, {texts}")),
                    (name, texts) => name.or(texts),
                };
                r.widget_info(|| WidgetInfo::selected(Role::Row, ui.is_enabled(), chosen, name.as_deref().unwrap_or_default()));
                if edge && let Some(keys) = &focus {
                    current(ui, keys.id, r.id, i);
                }
                if let Some(keys) = &focus
                    && (r.clicked() || r.secondary_clicked())
                {
                    // A menu is for all that are selected, when it opens on one of them.
                    if r.clicked() || !chosen {
                        let held = if r.clicked() { ui.input(|i| i.modifiers) } else { Modifiers::NONE };
                        out.selected |= self.select.pick(i, &mut range, held.shift, held.command);
                    }
                    keys.request_focus();
                }
                if r.double_clicked() {
                    out.opened = Some(i);
                }
            }
            if let Some(keys) = &focus
                && keys.has_focus()
                && range.is_none()
            {
                // Without a selected row to show it on.
                ui.painter().add(t.surface(seen.shrink(1.0), t.style.corner, Color32::TRANSPARENT, t.ring()));
            }
            if let Some(range) = range {
                ui.data_mut(|d| d.insert_temp(place, range));
            }
            lanes
        });
        out.sorted = self.headings(ui, t, id, head, &body.inner, &mut dragged);
        ui.data_mut(|d| d.insert_temp(id, dragged));
        out
    }

    /// Where each column starts and ends, in a table that starts at `left` and has `room`.
    fn lanes(&self, t: &Theme, dragged: &[Option<f32>], left: f32, room: f32) -> Vec<(f32, f32)> {
        let own = |(c, dragged): (&Column, &Option<f32>)| dragged.or(c.width).map(f32::round);
        let widths: Vec<_> = self.columns.iter().zip(dragged).map(own).collect();
        let shared = widths.iter().filter(|w| w.is_none()).count().max(1) as f32;
        let share = ((room - widths.iter().flatten().sum::<f32>()) / shared).floor().max(t.size(|s| s.column_width));
        let mut x = left;
        let mut next = |w: Option<f32>| {
            let from = x;
            x += w.unwrap_or(share);
            (from, x)
        };
        widths.into_iter().map(&mut next).collect()
    }

    /// Draws the headings. Returns whether another order was chosen.
    fn headings(&mut self, ui: &Ui, t: &Theme, id: Id, head: Rect, lanes: &[(f32, f32)], dragged: &mut [Option<f32>]) -> bool {
        let (p, mut sorted) = (&t.palette, false);
        let painter = ui.painter().with_clip_rect(head.intersect(ui.clip_rect()));
        painter.hline(head.x_range(), head.bottom() - HAIRLINE / 2.0, Stroke::new(HAIRLINE, p.line));
        for (i, (column, &(from, to))) in self.columns.iter().zip(lanes).enumerate() {
            let rect = Rect::from_x_y_ranges(from..=to, head.y_range());
            let shown = rect.intersect(head);
            if !shown.is_positive() {
                continue;
            }
            let order = self.sort.as_ref().and_then(|s| **s).filter(|s| s.column == i);
            let mut color = if order.is_some() { p.text } else { p.muted };
            if let Some(sort) = &mut self.sort
                && column.sorts
            {
                let r = ui.interact(shown, id.with(("heading", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                r.widget_info(|| WidgetInfo::labeled(Role::ColumnHeader, ui.is_enabled(), &column.title));
                if r.hovered() || r.has_focus() {
                    color = p.text;
                }
                if r.has_focus() {
                    painter.add(t.surface(shown.shrink(2.0), t.style.corner, Color32::TRANSPARENT, t.ring()));
                }
                if r.clicked() {
                    **sort = Some(Sort { column: i, descending: order.is_some_and(|s| !s.descending) });
                    sorted = true;
                }
            }

            let pad = pad(t);
            let room = if order.is_some() { t.scaled(ARROW_ROOM) } else { 0.0 };
            let text = one_line(ui, t.caption(&column.title), t.caption_font(), color, rect.width() - 2.0 * pad - room);
            let (size, y) = (text.size(), rect.center().y);
            let start = if column.right { to - pad - size.x } else { from + pad };
            painter.galley(pos2(start, y - size.y / 2.0), text, color);
            if let Some(order) = order {
                // On the side where the text ends, or before it when it ends at the edge.
                let away = t.scaled(ARROW_AT);
                let c = pos2(if column.right { start - away } else { start + size.x + away }, y);
                painter.add(arrow(t, c, if order.descending { Vec2::DOWN } else { Vec2::UP }, p.accent));
            }

            let edge = Rect::from_x_y_ranges(to - EDGE..=to, head.y_range()).intersect(head);
            if edge.is_positive() {
                let sense = Sense::CLICK | Sense::DRAG;
                let r = ui.interact(edge, id.with(("edge", i)), sense).on_hover_cursor(CursorIcon::ResizeHorizontal);
                if r.double_clicked() {
                    dragged[i] = None;
                } else if r.dragged()
                    && let Some(at) = r.interact_pointer_pos()
                {
                    dragged[i] = Some((at.x + EDGE / 2.0 - from).max(column.width.unwrap_or(NARROWEST).min(NARROWEST)));
                }
                if r.hovered() || r.dragged() {
                    painter.vline(to - THICK / 2.0, head.shrink(EDGE_IN).y_range(), Stroke::new(THICK, p.accent));
                }
            }
        }
        sorted
    }
}

/// What the rows are known by, if not by their place.
struct Keys<'a>(Option<Box<dyn Fn(usize) -> IdSalt + 'a>>);

impl Keys<'_> {
    /// The id of a row in the table with this one.
    fn of(&self, table: Id, row: usize) -> Id {
        self.0.as_ref().map_or_else(|| table.with(("row", row)), |key| table.with("key").with_salt(key(row)))
    }
}

impl std::fmt::Debug for Keys<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Keys").field(&self.0.is_some()).finish()
    }
}

/// The rows that are selected, if they can be.
#[derive(Debug)]
enum Select<'a> {
    None,
    One(&'a mut Option<usize>),
    Many(&'a mut BTreeSet<usize>),
}

/// Where a selection of several started, and the row the keyboard is on.
#[derive(Debug, Clone, Copy)]
struct Range {
    from: usize,
    at: usize,
}

impl Select<'_> {
    fn has(&self, row: usize) -> bool {
        match self {
            Self::None => false,
            Self::One(one) => **one == Some(row),
            Self::Many(many) => many.contains(&row),
        }
    }

    /// Where the keyboard is, given where it was. Your program may have selected something else since, or removed rows.
    fn range(&self, before: Option<Range>, count: usize) -> Option<Range> {
        let only = |at| Range { from: at, at };
        match self {
            Self::None => None,
            Self::One(one) => one.filter(|at| *at < count).map(only),
            Self::Many(many) => {
                let first = many.first().copied().filter(|at| *at < count)?;
                Some(
                    before
                        .filter(|r| r.at < count && r.from < count && (many.contains(&r.at) || many.contains(&r.from)))
                        .unwrap_or(only(first)),
                )
            }
        }
    }

    /// Selects a row, or all from the start of the range to it, or adds it or takes it away. Returns whether that changed anything.
    fn pick(&mut self, row: usize, range: &mut Option<Range>, extends: bool, adds: bool) -> bool {
        match self {
            Self::None => false,
            Self::One(one) => {
                *range = Some(Range { from: row, at: row });
                one.replace(row) != Some(row)
            }
            Self::Many(many) => {
                let from = range.map_or(row, |r| r.from);
                if adds && !extends {
                    *range = Some(Range { from: row, at: row });
                    if !many.remove(&row) {
                        many.insert(row);
                    }
                    return true;
                }
                let from = if extends { from } else { row };
                *range = Some(Range { from, at: row });
                let mut now: BTreeSet<usize> = (from.min(row)..=from.max(row)).collect();
                if adds {
                    now.extend(many.iter());
                }
                let changed = now != **many;
                **many = now;
                changed
            }
        }
    }

    fn all(&mut self, count: usize) -> bool {
        let Self::Many(many) = self else { return false };
        let changed = many.len() != count;
        **many = (0..count).collect();
        changed
    }
}

/// Space between the edge of a cell and its contents.
fn pad(t: &Theme) -> f32 {
    t.padding().x.min(t.scaled(PAD))
}

/// A row of a [`Table`] that is being drawn. Each call to [`text`](Self::text) or [`cell`](Self::cell) fills the next column.
pub struct TableRow<'a> {
    ui: &'a mut Ui,
    t: &'a Theme,
    id: Id,
    index: usize,
    rect: Rect,
    lanes: &'a [(f32, f32)],
    columns: &'a [Column],
    next: usize,
    /// What the app calls the row for a screen reader.
    name: Option<String>,
    /// The first text, which names the row otherwise.
    texts: Option<String>,
    /// Whether the keyboard is on this row, whose other texts are then read out too.
    aloud: bool,
    response: Response,
    between: Vec2,
    /// Room before the text of the next cell.
    indent: f32,
}

impl TableRow<'_> {
    /// The place of this row, from 0.
    pub fn index(&self) -> usize {
        self.index
    }

    /// Names the row for a screen reader. Without it, that is the first [`text`](Self::text), so give a name when the first cell is a
    /// [`cell`](Self::cell):
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, columns: &[viewr::Column], files: &[String], found: std::ops::Range<usize>) {
    /// viewr::Table::new(columns).show(ui, files.len(), |row| {
    ///     let file = &files[row.index()];
    ///     row.name(file);
    ///     row.cell(|ui| viewr::Highlight::new(file, [found.clone()]).truncate().show(ui));
    /// });
    /// # }
    /// ```
    pub fn name(&mut self, name: impl Into<String>) {
        self.name = Some(name.into());
    }

    /// Fills a cell with text on one line. What does not fit ends in an ellipsis, and characters that would not be seen are
    /// [marked](crate::visible_text).
    pub fn text(&mut self, text: impl Into<String>) {
        self.write(text.into(), &[]);
    }

    /// Text with these parts marked.
    fn write(&mut self, text: String, parts: &[std::ops::Range<usize>]) {
        let (rect, right) = self.advance();
        match &mut self.texts {
            None => self.texts = Some(text.clone()),
            Some(texts) if self.aloud => *texts = format!("{texts}, {text}"),
            Some(_) => {}
        }
        let color = self.t.palette.text;
        let text = marked_line(self.ui, self.t, text, parts, color, rect.width());
        let x = if right { rect.right() - text.size().x } else { rect.left() };
        let painter = self.ui.painter().with_clip_rect(rect.intersect(self.ui.clip_rect()));
        painter.galley(pos2(x, rect.center().y - text.size().y / 2.0), text, color);
    }

    /// The same with a symbol before the text.
    #[cfg(feature = "file-picker")]
    pub(super) fn with_symbol(
        &mut self,
        symbol: fn(&Theme, egui::Pos2, Color32) -> egui::Shape,
        text: String,
        parts: &[std::ops::Range<usize>],
    ) {
        let (lane, before) = (self.lanes.get(self.next).copied(), self.t.scaled(super::marks::MARK_ROOM));
        let left = lane.map_or(self.rect.right(), |l| l.0) + pad(self.t);
        let clip = self.rect.with_max_x(lane.map_or(left, |l| l.1)).intersect(self.ui.clip_rect());
        let c = pos2(left + self.t.scaled(super::marks::MARK_SIZE) / 2.0, self.rect.center().y);
        self.ui.painter().with_clip_rect(clip).add(symbol(self.t, c, self.t.palette.muted));
        self.indent = before;
        self.write(text, parts);
        self.indent = 0.0;
    }

    /// Fills a cell with components of your own, side by side.
    pub fn cell<R>(&mut self, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let column = self.next;
        let (rect, right) = self.advance();
        let layout = if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
        // Named by its row, so that a field keeps the keyboard while the rows scroll.
        let inside = UiBuilder::new().scope_id(self.id.with(("cell", column))).max_rect(rect).layout(layout);
        let mut ui = self.ui.new_child(inside);
        // Room for the focus ring of what is inside.
        ui.shrink_clip_rect(rect.expand2(FOCUS_ROOM));
        ui.spacing_mut().item_spacing = self.between;
        // A click on a label selects the row, not the text.
        ui.style_mut().interaction.selectable_labels = false;
        contents(&mut ui)
    }

    /// A menu that opens when the row is clicked with the secondary button.
    pub fn menu(&mut self, items: impl FnOnce(&mut Ui)) {
        Menu::context(self.ui, &self.response, items);
    }

    /// The inside of the next cell, and whether its contents go on the right. Cells beyond the last column have no width.
    fn advance(&mut self) -> (Rect, bool) {
        let end = self.rect.right();
        let (from, to) = self.lanes.get(self.next).copied().unwrap_or((end, end));
        let right = self.columns.get(self.next).is_some_and(|c| c.right);
        self.next += 1;
        let pad = pad(self.t).min((to - from) / 2.0);
        let start = (from + pad + self.indent).min(to - pad);
        (Rect::from_x_y_ranges(start..=to - pad, self.rect.y_range()), right)
    }
}
