//! What surrounds a component in a form.

use crate::theme::Overrides;
use egui::{Id, Label, Response, RichText, Sense, Ui, UiBuilder, UiStackInfo, accesskit::Invalid};

/// Marks what is inside a field whose value is wrong.
const WRONG: &str = "viewr.wrong";
/// Tells what is inside a field what to say of it.
const TOLD: &str = "viewr.told";
/// The space between a component and the words around it, as a part of that between components.
const CLOSE: f32 = 0.4;

/// A component of a form with its name above it, and help or what is wrong with it below. A click on the name goes to the component,
/// and a screen reader says the name with it.
///
/// ```
/// # fn draw(ui: &mut egui::Ui, email: &mut String) {
/// use viewr::{FormField, TextInput};
///
/// let problem = (!email.contains('@')).then_some("An address has an @ in it");
/// FormField::new("E-mail").help("Only used to send you receipts").error(problem).show(ui, |ui| TextInput::new(email).show(ui));
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use = "nothing is drawn without `show`"]
pub struct FormField {
    label: String,
    help: String,
    error: Option<String>,
    over: Overrides,
}

component!(container [] FormField);

impl FormField {
    /// A field with this name.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), help: String::new(), error: None, over: Overrides::default() }
    }
    /// Explains what to fill in.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = help.into();
        self
    }
    /// What is wrong with the value, if anything. It takes the place of the help, and marks a text or number field.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Draws the field around the component that `component` draws, and returns the response of that.
    pub fn show(self, ui: &mut Ui, component: impl FnOnce(&mut Ui) -> Response) -> Response {
        let Self { label, help, error, over } = self;
        over.section(ui, |ui, t| {
            let wrong = error.is_some();
            let told = Told { name: label, note: error.unwrap_or(help), wrong };
            let info = UiStackInfo::default().with_tag_value(TOLD, told.clone());
            let info = if wrong { info.with_tag(WRONG) } else { info };
            let between = ui.spacing().item_spacing;
            let layout = egui::Layout::top_down(egui::Align::Min);
            ui.scope_builder(UiBuilder::new().layout(layout).ui_stack_info(info), |ui| {
                ui.spacing_mut().item_spacing.y = between.y * CLOSE;
                let name = ui.add(Label::new(RichText::new(&told.name).color(t.palette.text)).selectable(false).sense(Sense::CLICK));
                let r = ui
                    .scope(|ui| {
                        ui.spacing_mut().item_spacing = between;
                        component(ui)
                    })
                    .inner;
                if name.clicked() {
                    r.request_focus();
                }
                if !told.note.is_empty() {
                    let color = if wrong { t.palette.error } else { t.palette.muted };
                    ui.add(Label::new(RichText::new(&told.note).small().color(color)).wrap());
                }
                told.on(ui, r.id);
                r
            })
            .inner
        })
    }
}

/// What a screen reader says of what is inside a field: its name, and the help or what is wrong.
#[derive(Clone)]
struct Told {
    name: String,
    note: String,
    wrong: bool,
}

impl Told {
    /// The name of the field comes before any that the component has of its own.
    fn on(&self, ui: &Ui, id: Id) {
        let Self { name, note, wrong } = self;
        ui.ctx().accesskit_node_builder(id, |node| {
            let own = node.label().filter(|own| !own.is_empty()).map(|own| format!("{name}, {own}"));
            node.set_label(own.unwrap_or_else(|| name.clone()));
        });
        describe(ui, id, note, *wrong);
    }
}

/// Has a screen reader say this after the name and the value, and that the value is wrong if it is.
pub(super) fn describe(ui: &Ui, id: Id, note: &str, wrong: bool) {
    if note.is_empty() {
        return;
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        let note = node.description().map_or_else(|| note.to_owned(), |own| format!("{own}, {note}"));
        node.set_description(note);
        if wrong {
            node.set_invalid(Invalid::True);
        }
    });
}

/// Has a screen reader say the same of a second part of a component, whose response is that of the first.
pub(super) fn told_by_field(ui: &Ui, id: Id) {
    if let Some(field) = ui.stack().iter().find_map(|node| node.tags().get_downcast::<Told>(TOLD)) {
        field.on(ui, id);
    }
}

/// Whether the field around this component says that its value is wrong.
pub(super) fn wrong(ui: &Ui) -> bool {
    ui.stack().iter().any(|node| node.tags().contains(WRONG))
}
