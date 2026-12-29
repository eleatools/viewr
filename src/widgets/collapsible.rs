//! A section that folds away.

use super::{marks::arrow, one_line};
use crate::theme::{Overrides, margin};
use egui::{Frame, Id, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, collapsing_header::CollapsingState, emath::Rot2, pos2, vec2};
use std::f32::consts::FRAC_PI_2;

/// The room of the arrow, by which the contents also stand in, and the space beside it.
const ARROW: f32 = 18.0;
const PAD: f32 = 4.0;

/// A section whose contents fold away under its title.
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// viewr::Collapsible::new("Advanced").show(ui, |ui| ui.label("…"));
/// # }
/// ```
#[derive(Debug)]
#[must_use = "nothing is drawn without `show`"]
pub struct Collapsible<'a> {
    title: String,
    id: Option<Id>,
    starts_open: bool,
    open: Option<&'a mut bool>,
    over: Overrides,
}

component!(container ['a] Collapsible<'a>);

impl<'a> Collapsible<'a> {
    /// A closed section with this title.
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), id: None, starts_open: false, open: None, over: Overrides::default() }
    }
    /// Has it open until the user closes it.
    pub fn starts_open(mut self) -> Self {
        self.starts_open = true;
        self
    }
    /// Whether it is open, kept by your program. Without it, viewr remembers it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }
    /// What tells it from others in the same place, instead of its title.
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::unique(("viewr.collapsible.id", id)));
        self
    }

    /// Draws the section. Returns what `contents` returns, unless it is closed.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let Self { title, id, starts_open, open, over } = self;
        over.section(ui, |ui, t| {
            let id = id.unwrap_or_else(|| ui.make_persistent_id(("viewr.collapsible", &title)));
            let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, starts_open);
            if let Some(open) = &open {
                state.set_open(**open);
            }
            let (room, pad) = (t.scaled(ARROW), t.scaled(PAD));
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), t.control_height()), Sense::hover());
            let r = ui.interact(rect, id.with("title"), Sense::click());
            if r.clicked() {
                state.toggle(ui);
            }
            r.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), state.is_open(), &title));
            ui.ctx().accesskit_node_builder(r.id, |node| node.set_expanded(state.is_open()));
            if ui.is_rect_visible(rect) {
                let hover = t.lit(ui, r.id, r.hovered());
                let fill = t.faint(t.palette.accent).gamma_multiply(hover);
                ui.painter().add(t.surface(rect, t.style.corner, fill, if r.has_focus() { t.ring() } else { Stroke::NONE }));
                let to = Rot2::from_angle(FRAC_PI_2 * state.openness(ui.ctx())) * Vec2::RIGHT;
                ui.painter().add(arrow(t, pos2(rect.left() + pad + room / 2.0, rect.center().y), to, t.palette.muted));
                let color = if t.style.caps { t.palette.accent } else { t.palette.text };
                let left = rect.left() + pad + room;
                let text = one_line(ui, t.caption(&title), t.caption_font(), color, rect.right() - pad - left);
                ui.painter().galley(pos2(left, rect.center().y - text.size().y / 2.0), text, color);
            }
            let mut inside = margin(0.0, 0.0);
            inside.left = margin(pad + room, 0.0).left;
            let out = state.show_body_unindented(ui, |ui| {
                Frame::NONE
                    .inner_margin(inside)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        contents(ui)
                    })
                    .inner
            });
            if let Some(open) = open {
                *open = state.is_open();
            }
            out.map(|out| out.inner)
        })
    }
}
