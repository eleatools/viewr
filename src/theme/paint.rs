//! The shapes components share, and egui's own widgets in the theme's colours.

use super::{Field, Theme, mix};
use egui::{Color32, CornerRadius, FontId, Painter, Rect, Shape, Stroke, StrokeKind, TextStyle, pos2, vec2};

fn round(corner: f32) -> CornerRadius {
    CornerRadius::same(corner.clamp(0.0, 255.0) as u8)
}

/// What a surface that holds others is.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Body {
    Card,
    /// A list floating above the rest.
    List,
    /// In front of the window.
    Dialog,
}

impl Theme {
    /// Makes egui's own widgets follow the theme.
    pub(crate) fn apply(&self, s: &mut egui::Style) {
        let (p, st) = (&self.palette, &self.style);
        let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let corner = round(st.corner);
        v.panel_fill = p.bg;
        v.window_fill = p.panel;
        v.extreme_bg_color = p.bg;
        v.faint_bg_color = p.raised;
        v.window_stroke = Stroke::new(st.border, p.line);
        v.window_corner_radius = corner;
        v.menu_corner_radius = corner;
        v.hyperlink_color = p.accent;
        v.warn_fg_color = p.warn;
        v.error_fg_color = p.error;
        v.weak_text_color = Some(p.muted);
        v.selection.bg_fill = p.selection;
        v.selection.stroke = Stroke::new(1.0, p.text);
        v.slider_trailing_fill = true;
        let hover = mix(p.raised, p.accent, 0.15);
        let w = &mut v.widgets;
        for (w, fill, edge) in [
            (&mut w.noninteractive, p.panel, p.line),
            (&mut w.inactive, p.raised, p.line),
            (&mut w.hovered, hover, p.accent),
            (&mut w.active, p.selection, p.accent),
            (&mut w.open, hover, p.line),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(st.border, edge);
            w.fg_stroke.color = p.text;
            w.corner_radius = corner;
            w.expansion = 0.0;
        }
        // Lines between things stay visible in a style without borders.
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
        // egui draws check boxes and slider tracks with this; they must stand out from the panel.
        v.widgets.inactive.bg_fill = p.line;
        s.visuals = v;
        s.spacing.item_spacing = vec2(self.gap(), self.gap());
        s.spacing.button_padding = self.padding();
        s.spacing.interact_size.y = self.control_height();
        // Scroll bars get room of their own when there is something to scroll, rather than cover what is at the edge.
        s.spacing.scroll.floating_allocated_width = s.spacing.scroll.bar_width + s.spacing.scroll.bar_inner_margin;
        let (text, mono, size) = (&self.fonts.text, &self.fonts.mono, self.text_size);
        s.text_styles = [
            (TextStyle::Small, FontId::new(size * 0.85, text.clone())),
            (TextStyle::Body, FontId::new(size, text.clone())),
            (TextStyle::Button, FontId::new(size, text.clone())),
            (TextStyle::Heading, FontId::new(size * 1.37, text.clone())),
            (TextStyle::Monospace, FontId::new(size * 0.96, mono.clone())),
        ]
        .into();
    }

    /// The body of something, with the style's kind of corners.
    pub(crate) fn surface(&self, rect: Rect, corner: f32, fill: Color32, edge: Stroke) -> Shape {
        let cut = self.style.cut.min(rect.height() / 3.0).min(rect.width() / 3.0);
        if cut > 0.0 {
            let r = rect.shrink(edge.width / 2.0);
            let points = vec![
                pos2(r.left() + cut, r.top()),
                r.right_top(),
                pos2(r.right(), r.bottom() - cut),
                pos2(r.right() - cut, r.bottom()),
                r.left_bottom(),
                pos2(r.left(), r.top() + cut),
            ];
            return Shape::convex_polygon(points, fill, edge);
        }
        let corner = round(corner.min(rect.height() / 2.0));
        let body = Shape::rect_filled(rect, corner, fill);
        if edge.is_empty() { body } else { Shape::Vec(vec![body, Shape::rect_stroke(rect, corner, edge, StrokeKind::Inside)]) }
    }

    /// The body of a field. `edge` replaces its usual line, for a field in use or with a mistake in it.
    pub(crate) fn field(&self, rect: Rect, edge: Option<Color32>) -> Shape {
        let (p, s) = (&self.palette, &self.style);
        match s.field {
            Field::Boxed => self.surface(rect, s.corner, p.bg, Stroke::new(s.border.max(1.0), edge.unwrap_or(p.line))),
            Field::Filled => {
                let ring = edge.map_or(Stroke::NONE, |c| Stroke::new(1.5, c));
                self.surface(rect, s.corner, p.text.gamma_multiply(0.07), ring)
            }
            Field::Sunk => {
                // The edge above is in shadow, and shows over the top of the floor.
                let shade = mix(p.bg, Color32::BLACK, if p.dark { 0.6 } else { 0.22 });
                let floor = Rect::from_min_max(rect.min + vec2(0.0, 2.0), rect.max);
                let ring = Stroke::new(if edge.is_some() { 1.5 } else { 1.0 }, edge.unwrap_or(p.line));
                Shape::Vec(vec![
                    self.surface(rect, s.corner, shade, Stroke::NONE),
                    self.surface(floor, s.corner, p.bg, Stroke::NONE),
                    self.surface(rect, s.corner, Color32::TRANSPARENT, ring),
                ])
            }
            Field::Underlined => {
                let line = Stroke::new(if edge.is_some() { 2.0 } else { 1.0 }, edge.unwrap_or(p.muted));
                Shape::Vec(vec![
                    Shape::rect_filled(rect, 0.0, p.accent.gamma_multiply(0.05)),
                    Shape::line_segment([rect.left_bottom(), rect.right_bottom()], line),
                ])
            }
        }
    }

    /// A key: its face and, below it, the side it goes down by while `pressed`. Returns the face.
    pub(crate) fn key(&self, painter: &Painter, rect: Rect, fill: Color32, pressed: bool) -> Rect {
        let side = 3.0;
        let face = Rect::from_min_max(rect.min, rect.max - vec2(0.0, side));
        let below = face.translate(vec2(0.0, side));
        let face = if pressed { below } else { face };
        painter.add(self.surface(below, self.style.corner, mix(fill, Color32::BLACK, 0.4), Stroke::NONE));
        painter.add(self.surface(face, self.style.corner, fill, Stroke::NONE));
        face
    }

    /// The body of a surface that holds others.
    pub(crate) fn card(&self, rect: Rect, body: Body) -> Shape {
        let (p, s) = (&self.palette, &self.style);
        let corner = s.corner * 1.5;
        let mut out = Vec::new();
        let blur = match body {
            Body::Card => s.shadow,
            Body::List => s.shadow.max(8),
            Body::Dialog => s.shadow.max(24),
        };
        if blur > 0 {
            let color = Color32::from_black_alpha(if p.dark { 90 } else { 38 });
            let shadow = egui::Shadow { offset: [0, (blur / 4) as i8], blur, spread: 0, color };
            out.push(shadow.as_shape(rect, round(corner)).into());
        }
        // A list can lie on a card, so it is lighter and outlined in every style.
        let (fill, border) = match body {
            Body::Card => (self.card_fill(), s.border),
            Body::List => (p.raised, s.border.max(1.0)),
            Body::Dialog => (self.card_fill(), s.border.max(1.0)),
        };
        out.push(self.surface(rect, corner, fill, Stroke::new(border, p.line)));
        if s.ornaments {
            let y = rect.top() + 1.5;
            out.push(Shape::line_segment([pos2(rect.left() + 22.0, y), pos2(rect.left() + 56.0, y)], Stroke::new(3.0, p.accent)));
            for i in 0..4 {
                let x = rect.left() + 8.0 + i as f32 * 5.0;
                let line = [pos2(x, rect.bottom() - 2.0), pos2(x + 4.0, rect.bottom() - 6.0)];
                out.push(Shape::line_segment(line, Stroke::new(1.0, p.accent.gamma_multiply(0.7))));
            }
        }
        Shape::Vec(out)
    }

    /// A small note floating above the rest.
    pub(crate) fn floating(&self, rect: Rect) -> Shape {
        let (p, corner) = (&self.palette, self.style.corner);
        let color = Color32::from_black_alpha(if p.dark { 90 } else { 38 });
        let shadow = egui::Shadow { offset: [0, 2], blur: 8, spread: 0, color };
        // Always outlined, since it can lie on a card of the same colour.
        let body = self.surface(rect, corner, p.raised, Stroke::new(1.0, p.line));
        Shape::Vec(vec![shadow.as_shape(rect, round(corner)).into(), body])
    }

    /// Without a border, a card is told from what is behind it by a stronger fill.
    pub(crate) fn card_fill(&self) -> Color32 {
        let p = &self.palette;
        if self.style.flat {
            p.bg
        } else if self.style.border > 0.0 {
            p.panel
        } else {
            mix(p.panel, p.raised, 0.6)
        }
    }

    /// Marks the component that has the keyboard.
    pub(crate) fn focus_ring(&self, painter: &Painter, rect: Rect) {
        let ring = Stroke::new(1.5, self.palette.accent);
        painter.add(self.surface(rect.expand(3.0), self.style.corner + 3.0, Color32::TRANSPARENT, ring));
    }
}
