//! Questions and messages that wait for an answer.

use super::{Button, marks::symbol, scroll, status::Status};
use crate::theme::{Body, Overrides, Theme, carry, margin, theme, usable};
use egui::{
    Align, Context, Event, Frame, Id, Key, Label, Layout, Modal, Modifiers, Popup, RichText, ScrollArea, Sense, Shape, Ui, UiKind,
    UiStackInfo, vec2,
};

/// Space kept between a dialog and the edges of the window.
const EDGE: f32 = 20.0;
/// The least width of a dialog and height of its middle, in a window with no room for them.
const LEAST: f32 = 40.0;
/// How much more space than in a card there is around the contents.
const MARGIN: f32 = 4.0;
/// Space around the detail.
const DETAIL_MARGIN: f32 = 8.0;
/// The size of the symbol, as a part of ordinary text.
const SYMBOL: f32 = 1.3;
/// How dark what is behind gets in a dark and a light palette, up to 255.
const SHADE: [u8; 2] = [130, 80];

/// How a [`Dialog`] was answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The main button, or Enter.
    Accept,
    /// The button added with [`Dialog::other`].
    Other,
    /// The cancel button, or Escape.
    Cancel,
}

/// A question or a message in front of the window, which waits until it is answered. Draw it for as long as it is open:
///
/// ```
/// # fn draw(ui: &mut egui::Ui, asking: &mut bool) {
/// use viewr::{Answer, Dialog, Status};
///
/// if *asking {
///     let dialog = Dialog::new("Delete the project?").status(Status::Warn).text("Its files are deleted too.");
///     if let Some(answer) = dialog.accept("Delete").danger().cancel("Cancel").show(ui) {
///         *asking = false;
///         if answer == Answer::Accept { /* … */ }
///     }
/// }
/// # }
/// ```
///
/// Enter accepts, unless the dialog is a [`danger`](Self::danger) or a component in it is using the key. Escape cancels. A click
/// beside the dialog does nothing, so that what was typed in it is not lost by accident.
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct Dialog {
    title: String,
    id: Option<Id>,
    status: Option<Status>,
    text: String,
    detail: String,
    accept: String,
    danger: bool,
    ready: bool,
    other: Option<String>,
    cancel: Option<String>,
    width: Option<f32>,
    pub(super) over: Overrides,
}

component!(container [] Dialog);

/// What is remembered of a dialog while it is open.
#[derive(Clone, Copy, Default)]
struct State {
    /// The frames in which it was first and last drawn.
    opened: u64,
    drawn: u64,
    /// The height of its buttons.
    foot: f32,
    height: f32,
}

impl Dialog {
    /// A dialog with this title and an OK button.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            id: None,
            status: None,
            text: String::new(),
            detail: String::new(),
            accept: "OK".into(),
            danger: false,
            ready: true,
            other: None,
            cancel: None,
            width: None,
            over: Overrides::default(),
        }
    }
    /// Tells this dialog from others. Without it the title does, so it is needed only for a title that changes while the dialog
    /// is open.
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::unique(("viewr.dialog.id", id)));
        self
    }
    /// Adds a symbol before the title.
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }
    /// The message under the title.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
    /// Long text such as an error report, in a box that scrolls and can be copied from.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
    /// The text of the main button, instead of OK.
    pub fn accept(mut self, label: impl Into<String>) -> Self {
        self.accept = label.into();
        self
    }
    /// Marks the main button as destroying something: it looks the part, and Enter does not press it.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// Whether the main button can be pressed, such as only once a name is filled in.
    pub fn ready(mut self, ready: bool) -> Self {
        self.ready = ready;
        self
    }
    /// Adds a button with a second choice, such as “Don't save”.
    pub fn other(mut self, label: impl Into<String>) -> Self {
        self.other = Some(label.into());
        self
    }
    /// Adds a cancel button. Escape cancels without it too.
    pub fn cancel(mut self, label: impl Into<String>) -> Self {
        self.cancel = Some(label.into());
        self
    }
    /// The width in points, instead of the theme's. A window that is narrower than this makes the dialog narrower.
    pub fn width(mut self, width: f32) -> Self {
        self.width = usable(width);
        self
    }

    /// Draws the dialog, and returns the answer in the frame it is given.
    pub fn show(self, ui: &Ui) -> Option<Answer> {
        self.show_with(ui, |_| ())
    }

    /// Draws the dialog with components of your own under the message:
    ///
    /// ```
    /// # fn draw(ui: &mut egui::Ui, name: &mut String) {
    /// let dialog = viewr::Dialog::new("Rename").accept("Rename").cancel("Cancel").ready(!name.is_empty());
    /// let answer = dialog.show_with(ui, |ui| {
    ///     viewr::TextInput::new(name).autofocus().show(ui);
    /// });
    /// # }
    /// ```
    pub fn show_with(mut self, ui: &Ui, contents: impl FnOnce(&mut Ui)) -> Option<Answer> {
        let (ctx, t) = (ui.ctx(), std::mem::take(&mut self.over).on(theme(ui)));
        let id = self.id.unwrap_or_else(|| Id::unique(("viewr.dialog", &self.title)));
        let now = ctx.cumulative_frame_nr();
        let known = ctx.data(|d| d.get_temp::<State>(id)).filter(|s| s.drawn + 1 >= now);
        if known.is_none() {
            // What is behind gives up the keyboard.
            ctx.memory_mut(|m| m.focused().into_iter().for_each(|focus| m.surrender_focus(focus)));
        }
        let mut state = known.unwrap_or(State { opened: now, foot: t.control_height() + t.gap(), ..State::default() });
        state.drawn = now;

        let info = carry(UiStackInfo::new(UiKind::Modal), &t);
        let area = Modal::default_area(id).info(info).accessible_name(self.title.clone());
        let shade = egui::Color32::from_black_alpha(SHADE[usize::from(!t.palette.dark)]);
        let modal = Modal::new(id).area(area).frame(Frame::NONE).backdrop_color(shade).show(ctx, |ui| {
            t.apply(ui.style_mut());
            self.body(ui, &t, &mut state, contents)
        });

        let mut answer = modal.inner;
        // The key that opened the dialog must not answer it as well.
        if answer.is_none() && state.opened != now && modal.is_top_modal {
            // A field for one line has given up the keyboard by now. Whatever still has it uses Enter for itself.
            let enter = self.ready && !self.danger && ctx.memory(|m| m.focused().is_none());
            // In a list that was open, Escape only closes it. Enter is for the dialog too where it left no list open.
            if !modal.any_popup_open && pressed(ctx, Key::Escape) {
                answer = Some(Answer::Cancel);
            } else if enter && !Popup::is_any_open(ctx) && pressed(ctx, Key::Enter) {
                answer = Some(Answer::Accept);
            }
        }
        let height = modal.response.rect.height();
        if state.height != height {
            // egui places it in the middle by the height it had the frame before.
            state.height = height;
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(id, state));
        answer
    }

    fn body(&self, ui: &mut Ui, t: &Theme, state: &mut State, contents: impl FnOnce(&mut Ui)) -> Option<Answer> {
        let window = ui.ctx().content_rect().size();
        let around = margin(t.card_padding() + t.scaled(MARGIN), t.card_padding() + t.scaled(MARGIN));
        let edges = egui::Vec2::splat(2.0 * EDGE) + around.sum();
        let width = self.width.unwrap_or_else(|| t.size(|s| s.dialog_width));
        let slot = ui.painter().add(Shape::Noop);
        let out = Frame::NONE.inner_margin(around).show(ui, |ui| {
            ui.set_width(width.min(window.x - edges.x).max(LEAST));
            // Not the height it had before, so that it can grow.
            ui.set_max_height(window.y);
            self.heading(ui, t);
            // The middle scrolls, so that the buttons can be reached in a small window.
            let room = window.y - edges.y - ui.min_rect().height() - state.foot;
            scroll(ui, ScrollArea::vertical().max_height(room.max(LEAST)), |ui| {
                ui.set_width(ui.available_width());
                if !self.text.is_empty() {
                    ui.add(Label::new(&self.text).wrap());
                }
                if !self.detail.is_empty() {
                    self.report(ui, t);
                }
                contents(ui);
            });
            let above = ui.min_rect().height();
            ui.add_space(t.gap());
            let answer = self.buttons(ui, t);
            state.foot = ui.min_rect().height() - above + t.gap();
            answer
        });
        ui.painter().set(slot, t.card(out.response.rect, Body::Dialog));
        out.inner
    }

    fn heading(&self, ui: &mut Ui, t: &Theme) {
        let title = RichText::new(&self.title).heading();
        ui.horizontal_top(|ui| {
            if let Some(status) = self.status {
                let line = ui.text_style_height(&egui::TextStyle::Heading);
                let (rect, _) = ui.allocate_exact_size(vec2(line, line), Sense::hover());
                ui.painter().add(symbol(status, rect.center(), t.text_size * SYMBOL, status.color(t)));
            }
            ui.add(Label::new(title).wrap());
        });
    }

    fn report(&self, ui: &mut Ui, t: &Theme) {
        let slot = ui.painter().add(Shape::Noop);
        let shown = Frame::NONE.inner_margin(margin(t.scaled(DETAIL_MARGIN), t.scaled(DETAIL_MARGIN))).show(ui, |ui| {
            scroll(ui, ScrollArea::vertical().id_salt("detail").max_height(t.size(|s| s.detail_height)), |ui| {
                ui.set_width(ui.available_width());
                ui.add(Label::new(RichText::new(&self.detail).monospace()).wrap());
            });
        });
        ui.painter().set(slot, t.field(shown.response.rect, None));
    }

    fn buttons(&self, ui: &mut Ui, t: &Theme) -> Option<Answer> {
        let mut answer = None;
        let row = vec2(ui.available_width(), t.control_height());
        // From the right, and on to another line when there is no room.
        ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center).with_main_wrap(true), |ui| {
            let accept = Button::new(&self.accept);
            let accept = if self.danger { accept.danger() } else { accept.primary() };
            if ui.add_enabled(self.ready, accept).clicked() {
                answer = Some(Answer::Accept);
            }
            for (label, what) in [(&self.cancel, Answer::Cancel), (&self.other, Answer::Other)] {
                if let Some(label) = label
                    && Button::new(label).show(ui).clicked()
                {
                    answer = Some(what);
                }
            }
        });
        answer
    }
}

/// Whether a key was pressed, which nothing else sees after this. One that is held down from before does not count, as it
/// would answer a question that nobody has read.
pub(super) fn pressed(ctx: &Context, key: Key) -> bool {
    ctx.input_mut(|i| {
        let now = |e: &Event| matches!(e, Event::Key { key: k, pressed: true, repeat: false, .. } if *k == key);
        let new = i.events.iter().any(now);
        i.consume_key(Modifiers::NONE, key) && new
    })
}
