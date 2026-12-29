//! A settings window: pages in a sidebar, a form that says what is wrong, and a question before changes are lost.
//!
//!     cargo run --example settings

use eframe::egui::{self, Align, Layout, Ui, ViewportCommand};
use viewr::{
    Answer, Button, Card, Checkbox, Density, Dialog, Dropdown, FormField, List, Page, Palette, Radio, Sidebar, Slider, Status, StatusBar,
    Style, Switch, Tabs, TextInput, Theme, install, notify, show_notices,
};

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Account,
    Look,
}

#[derive(Clone, PartialEq)]
struct Settings {
    name: String,
    email: String,
    every: &'static str,
    summary: bool,
    theme: Theme,
}

struct App {
    section: Section,
    /// What is kept, and what is being edited.
    saved: Settings,
    draft: Settings,
    asking: bool,
}

impl App {
    fn new() -> Self {
        let saved =
            Settings { name: "Ada".into(), email: "ada@example.com".into(), every: "Every day", summary: true, theme: Theme::default() };
        Self { section: Section::Account, draft: saved.clone(), saved, asking: false }
    }

    fn account(&mut self, ui: &mut Ui) {
        let draft = &mut self.draft;
        Card::new("You").show(ui, |ui| {
            let problem = draft.name.trim().is_empty().then_some("A name is needed");
            FormField::new("Name").error(problem).show(ui, |ui| TextInput::new(&mut draft.name).show(ui));
            let problem = (!draft.email.contains('@')).then_some("An address has an @ in it");
            let field = FormField::new("E-mail").help("For the summary, and nothing else").error(problem);
            field.show(ui, |ui| TextInput::new(&mut draft.email).show(ui));
        });
        Card::new("News").show(ui, |ui| {
            Checkbox::new(&mut draft.summary, "Send me a summary").show(ui);
            // Off while there is nothing to send.
            ui.add_enabled_ui(draft.summary, |ui| {
                for every in ["Every day", "Every week"] {
                    Radio::new(&mut draft.every, every, every).show(ui);
                }
            });
        });
    }

    fn look(&mut self, ui: &mut Ui) {
        let theme = &mut self.draft.theme;
        Card::new("Look").show(ui, |ui| {
            Tabs::new(&mut theme.style, &Style::ALL, |s| s.name.to_string()).show(ui);
            Dropdown::new(&mut theme.palette, &Palette::ALL, |p| p.name.to_string()).show(ui);
            FormField::new("Text size").show(ui, |ui| Slider::new(&mut theme.text_size, 11.0..=18.0).step(0.5).show(ui));
            let mut compact = theme.density == Density::Compact;
            Switch::new(&mut compact, "Compact").show(ui);
            theme.density = if compact { Density::Compact } else { Density::Comfortable };
        });
    }

    fn save(&mut self, ui: &Ui) {
        self.saved = self.draft.clone();
        notify(ui.ctx(), Status::Ok, "Settings are saved");
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let shown = self.draft.theme.clone();
        let changed = self.draft != self.saved;
        let ready = changed && !self.draft.name.trim().is_empty() && self.draft.email.contains('@');

        // The bars and the sidebar first, then the page in what is left.
        StatusBar::new().show(ui, |ui| {
            ui.label(if changed { "Not saved yet" } else { "Everything is saved" });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(ready, Button::new("Save").primary()).clicked() {
                    self.save(ui);
                }
                if ui.add_enabled(changed, Button::new("Undo").quiet()).clicked() {
                    self.draft = self.saved.clone();
                }
            });
        });
        Sidebar::left("sections").width(180.0).show(ui, |ui| {
            let name = |section: &Section| match section {
                Section::Account => "Account".into(),
                Section::Look => "Look".into(),
            };
            List::new(&mut self.section, &[Section::Account, Section::Look], name).show(ui);
        });
        Page::new().show(ui, |ui| match self.section {
            Section::Account => self.account(ui),
            Section::Look => self.look(ui),
        });

        // Closing the window with changes asks first.
        if ui.input(|i| i.viewport().close_requested()) && changed {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
            self.asking = true;
        }
        if self.asking {
            let dialog = Dialog::new("Save the changes?").status(Status::Warn).text("They are lost if you close without saving.");
            if let Some(answer) = dialog.accept("Save").ready(ready).other("Don't save").cancel("Cancel").show(ui) {
                self.asking = false;
                match answer {
                    Answer::Accept => self.save(ui),
                    Answer::Other => self.draft = self.saved.clone(),
                    Answer::Cancel => {}
                }
                if answer != Answer::Cancel {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
        show_notices(ui);

        // The look is shown at once, also before it is saved.
        if self.draft.theme != shown {
            install(ui.ctx(), self.draft.theme.clone());
        }
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([720.0, 520.0]).with_min_inner_size([480.0, 320.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Settings",
        options,
        Box::new(|cc| {
            let app = App::new();
            install(&cc.egui_ctx, app.saved.theme.clone());
            Ok(Box::new(app))
        }),
    )
}
