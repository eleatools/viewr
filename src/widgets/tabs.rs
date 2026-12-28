//! Switching between pages.

use crate::theme::{Overrides, TabBar, Theme, mix};
use egui::{Align2, Color32, Rect, Response, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};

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
pub struct Tabs<'a, T> {
    value: &'a mut T,
    options: &'a [T],
    name: Box<dyn Fn(&T) -> String + 'a>,
    pub(super) over: Overrides,
}

component!(['a, T: PartialEq + Clone] Tabs<'a, T>);

/// Space between the edge of a bar of pills and the pills.
const INSET: f32 = 3.0;

impl<'a, T: PartialEq + Clone> Tabs<'a, T> {
    /// Tabs for `options`. `name` gives the text of each.
    pub fn new(value: &'a mut T, options: &'a [T], name: impl Fn(&T) -> String + 'a) -> Self {
        Self { value, options, name: Box::new(name), over: Overrides::default() }
    }

    /// Draws the tabs, on more than one line when there is no room. The response is `changed` when another was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { value, options, name, over } = self;
        over.show(ui, |ui, t| {
            let (kind, height) = (t.style.tabs, t.control_height());
            let (inset, gap) = match kind {
                TabBar::Pills => (INSET, 2.0),
                TabBar::Line => (0.0, 4.0),
                TabBar::Boxes => (0.0, 6.0),
            };
            // Where each tab goes, from the left edge of the first line.
            let room = (ui.available_width() - 2.0 * inset).max(1.0);
            let (mut places, mut at, mut widest) = (Vec::with_capacity(options.len()), egui::Vec2::ZERO, 0.0_f32);
            for option in options {
                let label = name(option);
                let text = ui.painter().layout_no_wrap(t.caption(&label), t.caption_font(), Color32::PLACEHOLDER);
                let width = text.size().x + 2.0 * t.style.padding.x;
                if at.x > 0.0 && at.x + width > room {
                    at = vec2(0.0, at.y + height + gap);
                }
                places.push((label, text, Rect::from_min_size(at.to_pos2(), vec2(width, height))));
                at.x += width + gap;
                widest = widest.max(at.x - gap);
            }
            let (bar, mut all) = ui.allocate_exact_size(vec2(widest + 2.0 * inset, at.y + height + 2.0 * inset), Sense::hover());
            all.widget_info(|| WidgetInfo::new(Role::TabList));
            match kind {
                TabBar::Pills => {
                    ui.painter().add(t.surface(bar, t.style.corner, t.palette.text.gamma_multiply(0.07), Stroke::NONE));
                }
                TabBar::Line => {
                    ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, t.palette.line));
                }
                TabBar::Boxes => {}
            }
            let mut picked = None;
            for (i, (label, text, place)) in places.into_iter().enumerate() {
                let rect = place.translate(bar.min.to_vec2() + vec2(inset, inset));
                let r = ui.interact(rect, all.id.with(i), Sense::click());
                let chosen = options[i] == *value;
                r.widget_info(|| WidgetInfo::selected(Role::Tab, ui.is_enabled(), chosen, &label));
                let hover = ui.ctx().animate_bool(r.id, r.hovered());
                let (shape, color) = tab(t, kind, rect, chosen, hover);
                ui.painter().add(shape);
                ui.painter().galley(Align2::CENTER_CENTER.anchor_size(rect.center(), text.size()).min, text, color);
                if r.has_focus() {
                    t.focus_ring(ui.painter(), rect.shrink(3.0));
                }
                if r.clicked() && !chosen {
                    picked = Some(i);
                }
            }
            if let Some(i) = picked {
                *value = options[i].clone();
                all.mark_changed();
            }
            all
        })
    }
}

/// The body of one tab and the colour of its text.
fn tab(t: &Theme, kind: TabBar, rect: Rect, chosen: bool, hover: f32) -> (Shape, Color32) {
    let p = &t.palette;
    let color = if chosen { p.text } else { mix(p.muted, p.text, hover) };
    let shape = match kind {
        TabBar::Pills if chosen => {
            let fill = if p.dark { mix(p.panel, p.text, 0.2) } else { p.raised };
            let shadow = egui::Shadow { offset: [0, 1], blur: 4, spread: 0, color: Color32::from_black_alpha(40) };
            let corner = (t.style.corner - INSET).max(0.0);
            let shadow = shadow.as_shape(rect, egui::CornerRadius::same(corner as u8)).into();
            Shape::Vec(vec![shadow, t.surface(rect, corner, fill, Stroke::NONE)])
        }
        TabBar::Line => {
            let line = if chosen { p.accent } else { p.muted.gamma_multiply(0.6 * hover) };
            let y = rect.bottom() - 1.0;
            Shape::line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(2.0, line))
        }
        TabBar::Boxes => {
            let (fill, edge) = if chosen { (0.16, p.accent) } else { (0.08 * hover, mix(p.line, p.accent, hover)) };
            t.surface(rect, t.style.corner, p.accent.gamma_multiply(fill), Stroke::new(1.0, edge))
        }
        TabBar::Pills => Shape::Noop,
    };
    (shape, color)
}
