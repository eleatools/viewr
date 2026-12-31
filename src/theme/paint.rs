//! The shapes components share, and egui's own widgets in the theme's colours.

use super::{Field, Rows, Theme, mix};
use egui::{Color32, CornerRadius, FontId, Id, Margin, Painter, Rect, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2, pos2, vec2};

/// The thinnest line, and one that is to stand out.
pub(crate) const HAIRLINE: f32 = 1.0;
pub(crate) const THICK: f32 = 2.0;
/// Sizes of egui's text styles, as a part of ordinary text.
const SMALL: f32 = 0.85;
const HEADING: f32 = 1.37;
const MONO: f32 = 0.96;
/// How strong a highlight is behind text that is itself coloured, or behind what is chosen but not under the pointer.
const FAINT: f32 = 6.0 / 11.0;
/// How far a widget of egui moves to the accent under the pointer.
const EGUI_HOVER: f32 = 0.15;
/// A cut corner takes at most a side divided by this.
const CUT: f32 = 3.0;
/// How strongly a field is filled, by its style.
const FILLED: f32 = 0.07;
const UNDERLINED: f32 = 0.05;
/// How dark the edge of a sunk field is, in a dark and a light palette, and how much of it shows.
const SUNK: [f32; 2] = [0.6, 0.22];
const SUNK_DEPTH: f32 = 2.0;
/// The height of the side of a key and how dark it is.
const KEY_SIDE: f32 = 3.0;
const KEY_SHADE: f32 = 0.4;
/// Cards and lists are rounder than controls.
const CARD_CORNER: f32 = 1.5;
/// How dark shadows are in a dark and a light palette, and the least blur under what floats.
const SHADOW: [f32; 2] = [90.0, 38.0];
const LIST_BLUR: u8 = 8;
const DIALOG_BLUR: u8 = 24;
/// How far a card without a border moves from the panel's colour to the raised one.
const CARD_FILL: f32 = 0.6;
/// How strongly every second row, the line under a row and the row under the pointer show.
const STRIPE: f32 = 0.04;
const RULE: f32 = 0.6;
const LIT: f32 = 0.06;
/// Space around the body of a row.
const ROW_IN: Vec2 = vec2(0.0, 1.0);
/// The space between a component and the line that shows it has the keyboard.
const FOCUS_ROOM: f32 = 3.0;
/// The tab on the top edge of a card: where it starts and ends, and its height.
const TAB: [f32; 3] = [22.0, 56.0, 3.0];
/// The marks on the bottom edge: how many, where they start, how far apart, their size and their strength.
const HATCHES: usize = 4;
const HATCH: [f32; 4] = [8.0, 5.0, 4.0, 0.7];

/// Space inside something, as egui takes it.
pub(crate) fn margin(x: f32, y: f32) -> Margin {
    let whole = |v: f32| v.clamp(0.0, f32::from(i8::MAX)) as i8;
    Margin::symmetric(whole(x), whole(y))
}

fn round(corner: f32) -> CornerRadius {
    CornerRadius::same(corner.clamp(0.0, f32::from(u8::MAX)) as u8)
}

/// The first in a dark palette, the second in a light one.
fn by(dark: bool, [in_dark, in_light]: [f32; 2]) -> f32 {
    if dark { in_dark } else { in_light }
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
        v.selection.stroke = Stroke::new(HAIRLINE, p.text);
        v.slider_trailing_fill = true;
        let hover = mix(p.raised, p.accent, EGUI_HOVER * self.style.hover);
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
        v.widgets.noninteractive.bg_stroke = Stroke::new(HAIRLINE, p.line);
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
            (TextStyle::Small, FontId::new(size * SMALL, text.clone())),
            (TextStyle::Body, FontId::new(size, text.clone())),
            (TextStyle::Button, FontId::new(size, text.clone())),
            (TextStyle::Heading, FontId::new(size * HEADING, text.clone())),
            (TextStyle::Monospace, FontId::new(size * MONO, mono.clone())),
        ]
        .into();
    }

    /// The body of something with the corners of the style, to draw components of your own with: cut where the style cuts them, and
    /// otherwise as round as `corner`, such as that of the [`style`](Self::style). `edge` is the line around it, inside `rect`.
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui) {
    /// let t = viewr::theme(ui);
    /// let (rect, _) = ui.allocate_exact_size(egui::vec2(80.0, t.control_height()), egui::Sense::hover());
    /// let edge = egui::Stroke::new(t.style.border, t.palette.line);
    /// ui.painter().add(t.surface(rect, t.style.corner, t.palette.raised, edge));
    /// # }
    /// ```
    pub fn surface(&self, rect: Rect, corner: f32, fill: Color32, edge: Stroke) -> Shape {
        let cut = self.style.cut.min(rect.height() / CUT).min(rect.width() / CUT);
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
            Field::Boxed => self.surface(rect, s.corner, p.bg, Stroke::new(self.border(), edge.unwrap_or(p.line))),
            Field::Filled => {
                let ring = edge.map_or(Stroke::NONE, |c| Stroke::new(self.ring().width, c));
                self.surface(rect, s.corner, p.text.gamma_multiply(FILLED), ring)
            }
            Field::Sunk => {
                // The edge above is in shadow, and shows over the top of the floor.
                let shade = mix(p.bg, Color32::BLACK, by(p.dark, SUNK));
                let floor = Rect::from_min_max(rect.min + vec2(0.0, SUNK_DEPTH), rect.max);
                let ring = Stroke::new(if edge.is_some() { self.ring().width } else { HAIRLINE }, edge.unwrap_or(p.line));
                Shape::Vec(vec![
                    self.surface(rect, s.corner, shade, Stroke::NONE),
                    self.surface(floor, s.corner, p.bg, Stroke::NONE),
                    self.surface(rect, s.corner, Color32::TRANSPARENT, ring),
                ])
            }
            Field::Underlined => {
                let line = Stroke::new(if edge.is_some() { THICK } else { HAIRLINE }, edge.unwrap_or(p.muted));
                Shape::Vec(vec![
                    Shape::rect_filled(rect, 0.0, p.accent.gamma_multiply(UNDERLINED)),
                    Shape::line_segment([rect.left_bottom(), rect.right_bottom()], line),
                ])
            }
        }
    }

    /// A key: its face and, below it, the side it goes down by while `pressed`. Returns the face.
    pub(crate) fn key(&self, painter: &Painter, rect: Rect, fill: Color32, pressed: bool) -> Rect {
        let face = Rect::from_min_max(rect.min, rect.max - vec2(0.0, KEY_SIDE));
        let below = face.translate(vec2(0.0, KEY_SIDE));
        let face = if pressed { below } else { face };
        painter.add(self.surface(below, self.style.corner, mix(fill, Color32::BLACK, KEY_SHADE), Stroke::NONE));
        painter.add(self.surface(face, self.style.corner, fill, Stroke::NONE));
        face
    }

    /// The body of a surface that holds others.
    pub(crate) fn card(&self, rect: Rect, body: Body) -> Shape {
        let (p, s) = (&self.palette, &self.style);
        let corner = s.corner * CARD_CORNER;
        let mut out = Vec::new();
        let blur = match body {
            Body::Card => s.shadow,
            Body::List => s.shadow.max(LIST_BLUR),
            Body::Dialog => s.shadow.max(DIALOG_BLUR),
        };
        if blur > 0 {
            out.push(self.shadow(blur, by(p.dark, SHADOW)).as_shape(rect, round(corner)).into());
        }
        // A list can lie on a card, so it is lighter and outlined in every style.
        let (fill, border) = match body {
            Body::Card => (self.card_fill(), s.border),
            Body::List => (p.raised, self.border()),
            Body::Dialog => (self.card_fill(), self.border()),
        };
        out.push(self.surface(rect, corner, fill, Stroke::new(border, p.line)));
        if s.ornaments {
            let [from, to, height] = TAB;
            let y = rect.top() + height / 2.0;
            out.push(Shape::line_segment([pos2(rect.left() + from, y), pos2(rect.left() + to, y)], Stroke::new(height, p.accent)));
            let [from, apart, size, strength] = HATCH;
            for i in 0..HATCHES {
                let x = rect.left() + from + i as f32 * apart;
                let line = [pos2(x, rect.bottom() - THICK), pos2(x + size, rect.bottom() - THICK - size)];
                out.push(Shape::line_segment(line, Stroke::new(HAIRLINE, p.accent.gamma_multiply(strength))));
            }
        }
        Shape::Vec(out)
    }

    /// A small note floating above the rest.
    pub(crate) fn floating(&self, rect: Rect) -> Shape {
        let (p, corner) = (&self.palette, self.style.corner);
        let shadow = self.shadow(LIST_BLUR, by(p.dark, SHADOW));
        // Always outlined, since it can lie on a card of the same colour.
        let body = self.surface(rect, corner, p.raised, Stroke::new(HAIRLINE, p.line));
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
            mix(p.panel, p.raised, CARD_FILL)
        }
    }

    /// The width of a border that is there in every style.
    pub(crate) fn border(&self) -> f32 {
        self.style.border.max(HAIRLINE)
    }

    /// A shadow with this blur, `dark` being how dark it is up to 255.
    pub(crate) fn shadow(&self, blur: u8, dark: f32) -> egui::Shadow {
        let color = Color32::from_black_alpha((dark * self.style.shadow_strength).round() as u8);
        egui::Shadow { offset: [0, (blur / 4) as i8], blur, spread: 0, color }
    }

    /// The line around what has the keyboard, for [`surface`](Self::surface).
    pub fn ring(&self) -> Stroke {
        Stroke::new(self.style.focus, self.palette.accent)
    }

    /// Behind a row that is chosen or under the pointer, in the accent or another colour.
    pub(crate) fn highlight(&self, color: Color32) -> Color32 {
        color.gamma_multiply(self.style.highlight)
    }
    /// The same, less strong.
    pub(crate) fn faint(&self, color: Color32) -> Color32 {
        color.gamma_multiply(self.style.highlight * FAINT)
    }

    /// What is behind a row of data, as [`Table`](crate::Table) draws it: the stripes or lines of the style, by the place of the row, and
    /// whether it is chosen or under the pointer.
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, names: &[String], chosen: &mut usize) {
    /// let t = viewr::theme(ui);
    /// for (i, name) in names.iter().enumerate() {
    ///     let size = egui::vec2(ui.available_width(), t.control_height());
    ///     let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    ///     ui.painter().add(t.row(rect, i, *chosen == i, r.hovered()));
    ///     ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, name, t.text_font(), t.palette.text);
    ///     if r.clicked() {
    ///         *chosen = i;
    ///     }
    /// }
    /// # }
    /// ```
    pub fn row(&self, rect: Rect, index: usize, chosen: bool, hovered: bool) -> Shape {
        let p = &self.palette;
        let ground = match self.style.rows {
            Rows::Stripes if index % 2 == 1 => Shape::rect_filled(rect, 0.0, p.text.gamma_multiply(STRIPE)),
            Rows::Lines => {
                let line = Stroke::new(HAIRLINE, mix(self.card_fill(), p.line, RULE));
                Shape::hline(rect.x_range(), rect.bottom() - HAIRLINE / 2.0, line)
            }
            _ => Shape::Noop,
        };
        let fill = if chosen {
            self.highlight(p.accent)
        } else if hovered {
            p.text.gamma_multiply(LIT * self.style.hover)
        } else {
            return ground;
        };
        Shape::Vec(vec![ground, self.surface(rect.shrink2(ROW_IN), self.style.corner, fill, Stroke::NONE)])
    }

    /// The line around a row that has the keyboard.
    pub(crate) fn row_ring(&self, rect: Rect) -> Shape {
        self.surface(rect.shrink2(ROW_IN), self.style.corner, Color32::TRANSPARENT, self.ring())
    }

    /// How strongly a component is lit, on the way there and back, `over` being whether the pointer is over it.
    pub(crate) fn lit(&self, ui: &Ui, id: Id, over: bool) -> f32 {
        ui.ctx().animate_bool(id, over) * self.style.hover
    }

    /// Marks the component that has the keyboard.
    pub(crate) fn focus_ring(&self, painter: &Painter, rect: Rect) {
        painter.add(self.surface(rect.expand(FOCUS_ROOM), self.style.corner + FOCUS_ROOM, Color32::TRANSPARENT, self.ring()));
    }
}
