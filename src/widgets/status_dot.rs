//! A small light that shows the state something is in.

use super::{
    Status, one_line,
    progress::{moves, phase},
};
use crate::theme::{Bar, Overrides, usable};
use egui::{Align2, Color32, Mesh, Pos2, Rect, Response, Role, Sense, Shape, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::f32::consts::TAU;

/// A small light in the colour of a [`Status`], with or without a text beside it, such as in a [`StatusBar`](crate::StatusBar).
///
/// ```
/// # fn draw(ui: &mut egui::Ui) {
/// use viewr::{Status, StatusDot};
///
/// StatusDot::new(Status::Ok).text("Connected").glow(true).show(ui);
/// StatusDot::new(Status::Warn).text("Connecting…").pulse(true).show(ui);
/// // Grey, for something that is off:
/// StatusDot::new(None).tooltip("Offline").show(ui);
/// # }
/// ```
///
/// Not everyone can tell the colours apart, so give it a text, or a tooltip where there is no room for one.
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct StatusDot {
    status: Option<Status>,
    text: String,
    color: Option<Color32>,
    size: Option<f32>,
    glow: bool,
    pulse: bool,
    pub(super) over: Overrides,
}

component!([] StatusDot);

/// The size of the dot beside text of the usual size.
const SIZE: f32 = 8.0;
/// How wide the light around it is, in dots.
const HALO: f32 = 2.0;
/// Space between the light and the text.
const BEFORE_TEXT: f32 = 2.0;
/// How strong the light is in its middle. It fades to nothing at its edge.
const LIGHT: f32 = 0.7;
/// The seconds in which the light comes and goes, and in how many steps it does in a style that moves in steps.
const PULSE: f64 = 1.8;
const STEPS: usize = 12;
/// The corners that the edge of a round light is made of.
const CORNERS: usize = 32;

impl StatusDot {
    /// A dot in the colour of this status, or a grey one for `None`.
    pub fn new(status: impl Into<Option<Status>>) -> Self {
        let (text, over) = (String::new(), Overrides::default());
        Self { status: status.into(), text, color: None, size: None, glow: false, pulse: false, over }
    }
    /// Puts a text beside it, on one line.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
    /// A colour in place of that of the status.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
    /// The size of the dot in points. Without it, the dot grows with the text of the theme. It keeps half as much free on each side for
    /// its light, also while there is none.
    pub fn size(mut self, size: f32) -> Self {
        self.size = usable(size);
        self
    }
    /// Gives it a soft light around it.
    pub fn glow(mut self, on: bool) -> Self {
        self.glow = on;
        self
    }
    /// Has its light come and go, for something that goes on, whether or not it has a [`glow`](Self::glow). The app is drawn anew for as
    /// long as it can be seen.
    pub fn pulse(mut self, on: bool) -> Self {
        self.pulse = on;
        self
    }

    /// Draws the dot and its text.
    pub fn show(self, ui: &mut Ui) -> Response {
        let Self { status, text, color, size, glow, pulse, over } = self;
        // What it means, for who does not see the colour.
        let name = if text.is_empty() { over.tooltip.clone().unwrap_or_default() } else { text.clone() };
        // As quiet or as loud as the words around it, also when the dot has a theme of its own.
        let ink = ui.visuals().text_color();
        over.show(ui, |ui, t| {
            let size = size.unwrap_or_else(|| t.scaled(SIZE));
            let (halo, before) = (size * HALO, t.scaled(BEFORE_TEXT));
            let text = (!text.is_empty()).then(|| one_line(ui, text, t.text_font(), ink, ui.available_width() - halo - before));
            let beside = text.as_ref().map_or(Vec2::ZERO, |text| text.size() + vec2(before, 0.0));
            let (rect, r) = ui.allocate_exact_size(vec2(halo + beside.x, beside.y.max(halo)), Sense::hover());
            r.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), &name));
            if !ui.is_rect_visible(rect) {
                return r;
            }
            let color = color.unwrap_or_else(|| status.map_or(t.palette.muted, |status| status.color(t)));
            let (c, painter) = (pos2(rect.left() + halo / 2.0, rect.center().y), ui.painter());
            // Square where everything else is made of blocks.
            let square = t.style.bar == Bar::Blocks;
            if glow || pulse {
                let mut strength = LIGHT;
                if pulse {
                    moves(ui, t.style.bar, STEPS, PULSE);
                    // From nothing to all of it and back, without a jump.
                    strength *= (1.0 - (TAU * phase(ui, PULSE)).cos()) / 2.0;
                }
                painter.add(light(c, halo / 2.0, square, color.gamma_multiply(strength)));
            }
            let dot = Rect::from_center_size(c, Vec2::splat(size));
            painter.rect_filled(dot, if square { 0.0 } else { size / 2.0 }, color);
            if let Some(text) = text {
                let at = Align2::LEFT_CENTER.anchor_size(pos2(rect.left() + halo + before, rect.center().y), text.size());
                painter.galley(at.min, text, ink);
            }
            r
        })
    }
}

/// A light that fades from its middle to its edge, which is as far on each side.
fn light(c: Pos2, reach: f32, square: bool, color: Color32) -> Shape {
    let edge: Vec<Pos2> = if square {
        let all = Rect::from_center_size(c, Vec2::splat(2.0 * reach));
        vec![all.left_top(), all.right_top(), all.right_bottom(), all.left_bottom()]
    } else {
        (0..CORNERS).map(|i| c + reach * Vec2::angled(TAU * i as f32 / CORNERS as f32)).collect()
    };
    let (mut mesh, count) = (Mesh::default(), edge.len() as u32);
    mesh.colored_vertex(c, color);
    for (at, i) in edge.into_iter().zip(0..) {
        mesh.colored_vertex(at, Color32::TRANSPARENT);
        mesh.add_triangle(0, i + 1, (i + 1) % count + 1);
    }
    Shape::mesh(mesh)
}
