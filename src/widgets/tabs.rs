//! Switching between pages.

use super::{
    Moved,
    list::Of,
    marks::{arrow, cross},
    reorder::{Held, by_keys},
    visible_text,
};
use crate::theme::{HAIRLINE, Overrides, THICK, TabBar, Theme, mix};
use egui::{
    Color32, Galley, Id, Key, Modifiers, Pos2, Rect, Response, Role, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2, scroll_area::ScrollBarVisibility, vec2,
};
use std::sync::Arc;

/// A row of names of which one is chosen, for switching between pages or views. Draw the page for the chosen value below it:
///
/// ```
/// # fn draw(ui: &mut egui::Ui, page: &mut &'static str) {
/// viewr::Tabs::new(page, &["General", "Account"], |p| p.to_string()).show(ui);
/// match *page {
///     "General" => { /* … */ }
///     _ => { /* … */ }
/// }
/// # }
/// ```
///
/// Tabs can also be files or documents that the user opens, closes and puts in order:
///
/// ```
/// # #[derive(Clone, PartialEq)] struct File { name: String, changed: bool }
/// # fn draw(ui: &mut egui::Ui, file: &mut File, files: &mut Vec<File>) {
/// let (mut closed, mut moved) = (None, None);
/// let tabs = viewr::Tabs::new(file, files, |f| f.name.clone()).mark(|f| f.changed);
/// tabs.close(&mut closed).reorder(&mut moved).scroll().show(ui);
/// if let Some(moved) = moved {
///     moved.apply(files);
/// }
/// if let Some(closed) = closed {
///     let gone = files.remove(closed);
///     // The one that takes its place, or the last.
///     if gone == *file && let Some(next) = files.get(closed).or(files.last()) {
///         *file = next.clone();
///     }
/// }
/// # }
/// ```
#[must_use = "nothing is drawn without `show`"]
pub struct Tabs<'a, T> {
    value: &'a mut T,
    options: &'a [T],
    name: Box<dyn Fn(&T) -> String + 'a>,
    mark: Of<'a, T, bool>,
    close: Option<&'a mut Option<usize>>,
    close_name: String,
    reorder: Option<&'a mut Option<Moved>>,
    scroll: bool,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq + Clone] Tabs<'a, T>);

/// Space between the edge of a bar of pills and the pills.
const INSET: f32 = 3.0;
/// Space between two tabs.
const PILL_GAP: f32 = 2.0;
const LINE_GAP: f32 = 4.0;
const BOX_GAP: f32 = 6.0;
/// How strongly the bar behind pills shows, and the chosen pill in a dark palette.
const PILL_BAR: f32 = 0.07;
const PILL: f32 = 0.2;
/// The offset, blur and darkness of the shadow under the chosen pill.
const PILL_SHADOW: (i8, u8, f32) = (1, 4, 40.0);
/// How strongly the line under a tab that is not chosen shows under the pointer.
const LINE_LIT: f32 = 0.6;
/// How strongly the accent fills a box that is chosen, and one under the pointer.
const BOX_CHOSEN: f32 = 0.16;
const BOX_LIT: f32 = 0.08;
/// Space between the edge of a tab and the line that shows it has the keyboard.
const FOCUS_IN: f32 = 3.0;
/// The space for a cross or a mark after the text, how far it reaches into the padding, and half the width of a mark.
const END: f32 = 20.0;
const END_IN: f32 = 4.0;
const MARK: f32 = 3.0;
/// The width of the arrows beside tabs that scroll, and how much of what is seen one click scrolls by.
const ARROW: f32 = 24.0;
const ARROW_STEP: f32 = 0.8;
/// How strongly an arrow shows when there is nothing more its way.
const ENDED: f32 = 0.4;

impl<'a, T: PartialEq + Clone> Tabs<'a, T> {
    /// Tabs for `options`. `name` gives the text of each.
    pub fn new(value: &'a mut T, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self {
            value,
            options,
            name: Box::new(name),
            mark: None,
            close: None,
            close_name: "Close".into(),
            reorder: None,
            scroll: false,
            over: Overrides::default(),
        }
    }
    /// Puts a dot on those for which this is true, such as files with changes that are not saved.
    pub fn mark(mut self, mark: impl Fn(&T) -> bool + 'a) -> Self {
        self.mark = Some(Box::new(mark));
        self
    }
    /// Puts a cross on each tab. `closed` is set to the place of a tab in the frame in which the user closes it, with its cross, the
    /// middle button of the mouse, or Delete while it has the keyboard. It stays until your app takes it out of the options.
    pub fn close(mut self, closed: &'a mut Option<usize>) -> Self {
        self.close = Some(closed);
        self
    }
    /// What a screen reader calls the crosses, before the text of the tab, instead of "Close".
    pub fn close_name(mut self, name: impl Into<String>) -> Self {
        self.close_name = name.into();
        self
    }
    /// Lets the user drag a tab to another place, or move the one that has the keyboard with Alt and the left and right keys. `moved`
    /// is set in the frame in which a tab is put down, for your app to change the order with [`Moved::apply`]. Escape puts a tab back
    /// while it is dragged.
    pub fn reorder(mut self, moved: &'a mut Option<Moved>) -> Self {
        self.reorder = Some(moved);
        self
    }
    /// Keeps the tabs on one line, which scrolls when there is no room for all of them, rather than on several.
    pub fn scroll(mut self) -> Self {
        self.scroll = true;
        self
    }

    /// Draws the tabs, on more than one line when there is no room, unless they [`scroll`](Self::scroll). The response is `changed` when
    /// another was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, options, name, mark, close, close_name, reorder, scroll, over } = self;
        over.show(ui, |ui, t| {
            let (kind, height) = (t.style.tabs, t.control_height());
            let (inset, gap) = match kind {
                TabBar::Pills => (t.scaled(INSET), t.scaled(PILL_GAP)),
                TabBar::Line => (0.0, t.scaled(LINE_GAP)),
                TabBar::Boxes => (0.0, t.scaled(BOX_GAP)),
            };
            let end = if close.is_some() || mark.is_some() { t.scaled(END - END_IN) } else { 0.0 };
            let label = |option| {
                let label = name(option);
                let text = ui.painter().layout_no_wrap(t.caption(&visible_text(&label)), t.caption_font(), Color32::PLACEHOLDER);
                (label, text)
            };
            let labels: Vec<(String, Arc<Galley>)> = options.iter().map(label).collect();
            let widths = labels.iter().map(|(_, text)| text.size().x + 2.0 * t.padding().x + end).collect();
            let room = (ui.available_width() - 2.0 * inset).max(1.0);
            let lines = Lines { widths, height, gap, room: if scroll { f32::INFINITY } else { room } };

            // While one is dragged, the others are where they would be if it were let go.
            let id = ui.next_auto_id();
            let mut held = reorder.as_ref().and_then(|_| Held::find(ui, id, options.len(), |i| labels[i].0.clone()));
            let (places, size) = lines.places(held.as_ref().map(|held| held.moved));
            let scrolls = scroll && size.x > room;
            let seen = vec2(if scrolls { room } else { size.x }, size.y);
            let (bar, mut all) = ui.allocate_exact_size(seen + Vec2::splat(2.0 * inset), Sense::hover());
            all.widget_info(|| WidgetInfo::new(Role::TabList));
            match kind {
                // Nothing is left of a bar once all are closed.
                _ if options.is_empty() => {}
                TabBar::Pills => {
                    ui.painter().add(t.surface(bar, t.style.corner, t.palette.text.gamma_multiply(PILL_BAR), Stroke::NONE));
                }
                TabBar::Line => {
                    ui.painter().hline(bar.x_range(), bar.bottom() - HAIRLINE / 2.0, Stroke::new(HAIRLINE, t.palette.line));
                }
                TabBar::Boxes => {}
            }

            let (mut picked, mut closed, mut moved) = (None, None, None);
            let mut draw = |ui: &mut Ui, start: Pos2| {
                let start = start.to_vec2();
                let lifted = held.as_mut().map(|held| {
                    let (from, corner) = (held.moved.from, held.corner() - start);
                    let most = (size - places[from].size()).max(Vec2::ZERO);
                    let place = Rect::from_min_size(corner.clamp(Pos2::ZERO, most.to_pos2()), places[from].size());
                    moved = held.over(ui, id, lines.target(from, place));
                    (from, place.translate(start))
                });
                let mut one = |ui: &mut Ui, i: usize, rect: Rect| {
                    let (label, text) = &labels[i];
                    let chosen = options[i] == *value;
                    let marked = mark.as_ref().is_some_and(|mark| mark(&options[i]));
                    let tab = Tab { t, kind, label, text, chosen, marked, end };
                    let sense = if reorder.is_some() { Sense::click_and_drag() } else { Sense::click() };
                    let (r, gone) = tab.show(ui, id.with(i), rect, sense, close.is_some().then_some(&close_name));
                    if gone {
                        closed = Some(i);
                    }
                    if reorder.is_some() && lifted.is_none() {
                        Held::start(ui, id, &r, i, label);
                        if r.has_focus()
                            && let Some(by) = by_keys(ui, (Key::ArrowLeft, Key::ArrowRight), i, options.len())
                        {
                            moved = Some(by);
                            // The keyboard goes along.
                            ui.memory_mut(|m| m.request_focus(id.with(by.to)));
                        }
                    }
                    if scrolls && r.gained_focus() {
                        ui.scroll_to_rect(rect, None);
                    }
                    if r.clicked() && !chosen {
                        picked = Some(i);
                    }
                };
                let still = |i: &usize| lifted.is_none_or(|(from, _)| from != *i);
                for i in (0..options.len()).filter(still) {
                    one(ui, i, places[i].translate(start));
                }
                if let Some((from, rect)) = lifted {
                    // In front of those that make room for it.
                    ui.painter().add(t.floating(rect));
                    one(ui, from, rect);
                    ui.scroll_to_rect(rect, None);
                }
            };
            if scrolls {
                let chosen = options.iter().position(|option| option == value);
                let to = chosen.map(|i| (i, places[i]));
                line(ui, t, id, (bar.shrink(inset), size), to, draw);
            } else {
                draw(ui, bar.min + Vec2::splat(inset));
            }

            if let Some(close) = close
                && closed.is_some()
            {
                *close = closed;
            }
            if let Some(reorder) = reorder
                && moved.is_some()
            {
                *reorder = moved;
            }
            if let Some(i) = picked {
                *value = options[i].clone();
                all.mark_changed();
            }
            all
        })
    }
}

/// How tabs are put on lines, from the corner of the first.
struct Lines {
    widths: Vec<f32>,
    height: f32,
    gap: f32,
    /// How wide a line can be.
    room: f32,
}

impl Lines {
    /// Where each tab is, after this move, and how much room they take together.
    fn places(&self, moved: Option<Moved>) -> (Vec<Rect>, Vec2) {
        let mut places = vec![Rect::ZERO; self.widths.len()];
        let (mut at, mut widest) = (Vec2::ZERO, 0.0_f32);
        for place in 0..self.widths.len() {
            let i = moved.map_or(place, |moved| moved.before(place));
            let width = self.widths[i];
            if at.x > 0.0 && at.x + width > self.room {
                at = vec2(0.0, at.y + self.height + self.gap);
            }
            places[i] = Rect::from_min_size(at.to_pos2(), vec2(width, self.height));
            at.x += width + self.gap;
            widest = widest.max(at.x - self.gap);
        }
        (places, vec2(widest, at.y + self.height))
    }

    /// The place for the tab from `from` while it is dragged over `place`: after those whose middle it has passed. They are taken
    /// where they were before, or two of different widths would keep changing places under the pointer.
    fn target(&self, from: usize, place: Rect) -> usize {
        let (before, _) = self.places(None);
        let passed = |i: usize| {
            let (other, half) = (before[i].center(), (self.height + self.gap) / 2.0);
            let edge = if i > from { place.right() } else { place.left() };
            match place.center().y - other.y {
                below if below > half => true,
                above if above < -half => false,
                _ => edge > other.x,
            }
        };
        (0..before.len()).filter(|i| *i != from && passed(*i)).count()
    }
}

/// One line of tabs of this `size` in a `place` that is too narrow for it, with arrows at its ends. It scrolls to the chosen tab when
/// another is chosen.
fn line(ui: &mut Ui, t: &Theme, id: Id, (place, size): (Rect, Vec2), chosen: Option<(usize, Rect)>, draw: impl FnOnce(&mut Ui, Pos2)) {
    let wide = t.scaled(ARROW).min(place.width() / 4.0);
    let (left, right) = (place.with_max_x(place.left() + wide), place.with_min_x(place.right() - wide));
    let ends =
        [(left, Vec2::LEFT), (right, Vec2::RIGHT)].map(|(rect, to)| (ui.interact(rect, id.with(("end", to.x as i8)), Sense::CLICK), to));
    let view = place.shrink2(vec2(wide, 0.0));
    let mut inside = ui.new_child(UiBuilder::new().scope_id(id.with("line")).max_rect(view));
    // There is no other way for the wheel to go.
    inside.style_mut().always_scroll_the_only_direction = true;
    // The arrows tell that there is more, and a fade would hide a part of the chosen tab.
    inside.spacing_mut().scroll.fade.strength = 0.0;
    let area = ScrollArea::horizontal().auto_shrink(false).scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden);
    let shown = area.show(&mut inside, |ui| {
        let (all, _) = ui.allocate_exact_size(size, Sense::hover());
        for (r, to) in &ends {
            if r.clicked() {
                ui.scroll_with_delta(-*to * view.width() * ARROW_STEP);
            }
        }
        let now = chosen.map(|(i, _)| i);
        let last = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<Option<usize>>(id.with("chosen")), now));
        if let Some((_, tab)) = chosen
            && last != now
        {
            ui.scroll_to_rect(tab.translate(all.min.to_vec2()), None);
        }
        draw(ui, all.min);
    });
    let (at, most) = (shown.state.clamped_offset().x, size.x - view.width());
    for (r, to) in ends {
        let more = if to.x < 0.0 { at > 0.5 } else { at < most - 0.5 };
        let color = if more && r.hovered() { t.palette.text } else { t.palette.muted };
        ui.painter().add(arrow(t, r.rect.center(), to, if more { color } else { color.gamma_multiply(ENDED) }));
    }
}

/// One tab, and what is needed to draw it.
struct Tab<'t> {
    t: &'t Theme,
    kind: TabBar,
    label: &'t str,
    text: &'t Arc<Galley>,
    chosen: bool,
    marked: bool,
    /// The space after the text.
    end: f32,
}

impl Tab<'_> {
    /// Draws the tab, with a cross of this name if it has one. Returns whether it is to be closed as well.
    fn show(self, ui: &Ui, id: Id, rect: Rect, sense: Sense, close: Option<&String>) -> (Response, bool) {
        let Self { t, kind, label, text, chosen, marked, end } = self;
        let r = ui.interact(rect, id, sense);
        r.widget_info(|| WidgetInfo::selected(Role::Tab, ui.is_enabled(), chosen, label));
        let middle = pos2(rect.right() - t.padding().x - end / 2.0 + t.scaled(END_IN) / 2.0, rect.center().y);
        // It takes clicks but not the keyboard, for which there is Delete.
        let cross_at = Rect::from_center_size(middle, Vec2::splat(t.scaled(END)));
        let closes = close.map(|name| {
            let r = ui.interact(cross_at, id.with("close"), Sense::CLICK);
            r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), format!("{name} {label}")));
            r
        });
        let on_cross = closes.as_ref().is_some_and(Response::hovered);
        let over = r.hovered() || on_cross;
        let (shape, color) = body(t, kind, rect, chosen, t.lit(ui, r.id, over));
        ui.painter().add(shape);
        let left = rect.center().x - (text.size().x + end) / 2.0;
        ui.painter().galley(pos2(left, rect.center().y - text.size().y / 2.0), text.clone(), color);
        if marked && !(over && closes.is_some()) {
            ui.painter().circle_filled(middle, t.scaled(MARK), t.palette.accent);
        } else if closes.is_some() {
            ui.painter().add(cross(t, middle, if on_cross { t.palette.text } else { t.palette.muted }));
        }
        if r.has_focus() {
            t.focus_ring(ui.painter(), rect.shrink(FOCUS_IN));
        }
        let gone = closes.is_some_and(|cross| {
            let by_key = r.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete));
            cross.clicked() || r.middle_clicked() || by_key
        });
        (r, gone)
    }
}

/// The body of one tab and the colour of its text.
fn body(t: &Theme, kind: TabBar, rect: Rect, chosen: bool, hover: f32) -> (Shape, Color32) {
    let p = &t.palette;
    let color = if chosen { p.text } else { mix(p.muted, p.text, hover) };
    let shape = match kind {
        TabBar::Pills if chosen => {
            let fill = if p.dark { mix(p.panel, p.text, PILL) } else { p.raised };
            let (down, blur, dark) = PILL_SHADOW;
            let shadow = egui::Shadow { offset: [0, down], ..t.shadow(blur, dark) };
            let corner = (t.style.corner - t.scaled(INSET)).max(0.0);
            let shadow = shadow.as_shape(rect, egui::CornerRadius::same(corner as u8)).into();
            Shape::Vec(vec![shadow, t.surface(rect, corner, fill, Stroke::NONE)])
        }
        TabBar::Line => {
            let line = if chosen { p.accent } else { p.muted.gamma_multiply(LINE_LIT * hover) };
            let y = rect.bottom() - THICK / 2.0;
            Shape::line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(THICK, line))
        }
        TabBar::Boxes => {
            let (fill, edge) = if chosen { (BOX_CHOSEN, p.accent) } else { (BOX_LIT * hover, mix(p.line, p.accent, hover)) };
            t.surface(rect, t.style.corner, p.accent.gamma_multiply(fill), Stroke::new(HAIRLINE, edge))
        }
        TabBar::Pills => Shape::Noop,
    };
    (shape, color)
}
