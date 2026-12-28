//! Cells side by side, in as many columns as fit.

use crate::theme::{Overrides, usable};
use egui::{Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

/// Cells of the same width side by side, in as many columns as fit. They go on in another row when a window is made narrower, down
/// to a single column.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, projects: &[String]) {
/// use viewr::{Card, Grid};
/// Grid::new().show(ui, |grid| {
///     for name in projects {
///         grid.cell(|ui| Card::new(name).show(ui, |ui| ui.label("…")));
///     }
/// });
/// # }
/// ```
///
/// A row is as high as its highest cell. When there are fewer cells than would fit in a row, they share its whole width.
#[derive(Debug, Clone, Default)]
#[must_use = "nothing is drawn without `show`"]
pub struct Grid {
    min_width: Option<f32>,
    max_columns: Option<usize>,
    over: Overrides,
}

component!(container [] Grid);

impl Grid {
    /// A grid whose cells are as wide as the theme says or wider.
    pub fn new() -> Self {
        Self::default()
    }
    /// The narrowest a cell gets, in points, instead of the theme's. Only one that is alone in its row gets narrower, when there is
    /// no room.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = usable(width);
        self
    }
    /// The most columns there are, however wide the window is.
    pub fn max_columns(mut self, columns: usize) -> Self {
        self.max_columns = Some(columns);
        self
    }

    /// Draws the grid across the width there is, and returns what `cells` returns.
    pub fn show<R>(self, ui: &mut Ui, cells: impl FnOnce(&mut GridCells<'_>) -> R) -> R {
        let Self { min_width, max_columns, over } = self;
        over.section(ui, |ui, t| {
            let (gap, room) = (ui.spacing().item_spacing, ui.available_width());
            // At least a point, or there would be no end to the columns.
            let least = min_width.unwrap_or_else(|| t.size(|s| s.cell_width)).max(1.0);
            // Something around it may give room without end.
            let room = if room.is_finite() { room.max(0.0) } else { least };
            let columns = ((room + gap.x) / (least + gap.x)) as usize;
            // No more than there are cells, which is known from the frame before, so that a few of them fill the width too.
            let id = ui.next_auto_id().with("viewr.grid");
            let known = ui.data(|d| d.get_temp::<usize>(id));
            let columns = columns.min(max_columns.unwrap_or(usize::MAX)).min(known.unwrap_or(usize::MAX)).max(1);
            let width = ((room + gap.x) / columns as f32 - gap.x).floor().max(0.0);
            let area = Rect::from_min_size(ui.available_rect_before_wrap().min, vec2(room, 0.0));
            let mut grid = GridCells { ui, columns, width, gap, column: 0, count: 0, top: area.top(), area };
            let out = cells(&mut grid);
            let GridCells { ui, area, count, .. } = grid;
            if known != Some(count) {
                ui.data_mut(|d| d.insert_temp(id, count));
                ui.ctx().request_repaint();
            }
            if area.height() > 0.0 {
                ui.allocate_rect(area, Sense::hover());
            }
            out
        })
    }
}

/// The cells of a [`Grid`] that is being drawn. Each call to [`cell`](Self::cell) fills the next.
pub struct GridCells<'a> {
    ui: &'a mut Ui,
    columns: usize,
    width: f32,
    gap: Vec2,
    /// Where the next cell goes.
    column: usize,
    count: usize,
    top: f32,
    /// What is filled so far.
    area: Rect,
}

impl GridCells<'_> {
    /// How many columns there are.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Fills a cell, and returns what `contents` returns.
    pub fn cell<R>(&mut self, contents: impl FnOnce(&mut Ui) -> R) -> R {
        if self.column == self.columns {
            (self.column, self.top) = (0, self.area.bottom() + self.gap.y);
        }
        let left = self.area.left() + self.column as f32 * (self.width + self.gap.x);
        let bottom = self.ui.max_rect().bottom().max(self.top);
        let rect = Rect::from_min_max(pos2(left, self.top), pos2(left + self.width, bottom));
        let layout = egui::Layout::top_down(egui::Align::Min);
        let mut ui = self.ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
        let out = contents(&mut ui);
        self.area.max.y = self.area.bottom().max(ui.min_rect().bottom());
        self.column += 1;
        self.count += 1;
        out
    }
}
