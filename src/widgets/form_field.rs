//! What surrounds a component in a form.

use crate::theme::Overrides;
use egui::{Id, Label, Response, RichText, Sense, Ui, UiBuilder, UiStackInfo};

/// Marks what is inside a field whose value is wrong.
const WRONG: &str = "viewr.wrong";
/// Tells what is inside a field the name of it.
const NAME: &str = "viewr.name";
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
            let info = UiStackInfo::default().with_tag_value(NAME, label.clone());
            let info = if error.is_some() { info.with_tag(WRONG) } else { info };
            let between = ui.spacing().item_spacing;
            let layout = egui::Layout::top_down(egui::Align::Min);
            ui.scope_builder(UiBuilder::new().layout(layout).ui_stack_info(info), |ui| {
                ui.spacing_mut().item_spacing.y = between.y * CLOSE;
                let name = ui.add(Label::new(RichText::new(&label).color(t.palette.text)).selectable(false).sense(Sense::CLICK));
                let r = ui
                    .scope(|ui| {
                        ui.spacing_mut().item_spacing = between;
                        component(ui)
                    })
                    .inner;
                if name.clicked() {
                    r.request_focus();
                }
                let below = error.map(|e| (e, t.palette.error)).or_else(|| (!help.is_empty()).then_some((help, t.palette.muted)));
                if let Some((text, color)) = below {
                    ui.add(Label::new(RichText::new(text).small().color(color)).wrap());
                }
                told(ui, r.id, &label);
                r
            })
            .inner
        })
    }
}

/// Gives what has this id the name of the field for a screen reader, before any name of its own.
fn told(ui: &Ui, id: Id, field: &str) {
    ui.ctx().accesskit_node_builder(id, |node| {
        let own = node.label().filter(|own| !own.is_empty()).map(|own| format!("{field}, {own}"));
        node.set_label(own.unwrap_or_else(|| field.to_owned()));
    });
}

/// The same for a second part of a component, whose response is that of the first.
pub(super) fn told_by_field(ui: &Ui, id: Id) {
    if let Some(field) = ui.stack().iter().find_map(|node| node.tags().get_downcast::<String>(NAME)) {
        told(ui, id, field);
    }
}

/// Whether the field around this component says that its value is wrong.
pub(super) fn wrong(ui: &Ui) -> bool {
    ui.stack().iter().any(|node| node.tags().contains(WRONG))
}
