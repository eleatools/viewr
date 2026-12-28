//! Every component in every style, then sections and single components that differ from the app.
//!
//!     cargo run --example gallery

use eframe::egui::{self, Color32, Ui};
use viewr::{
    Button, Card, Checkbox, Dropdown, Field, Fonts, Menu, MenuItem, Palette, Progress, Radio, Slider, Style, Switch, Tabs, TextInput,
    Theme, install, theme,
};

/// What a form edits. The form names no theme, so the same code is drawn in each.
#[derive(Clone)]
struct Form {
    name: String,
    page: &'static str,
    every: &'static str,
    copies: u8,
    summary: bool,
    active: bool,
    amount: f32,
}

impl Form {
    fn show(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            Tabs::new(&mut self.page, &["General", "Sharing"], |s| s.to_string()).show(ui);
            Menu::new("More").show(ui, |ui| {
                MenuItem::new("Rename…").shortcut("F2").show(ui);
                MenuItem::new("Duplicate").shortcut("Ctrl+D").show(ui);
                ui.separator();
                MenuItem::new("Delete").danger().show(ui);
            });
        });
        TextInput::new(&mut self.name).hint("Project name").show(ui);
        Dropdown::new(&mut self.every, &["Every day", "Every week", "Never"], |s| s.to_string()).show(ui);
        Checkbox::new(&mut self.summary, "Send a summary").show(ui);
        Switch::new(&mut self.active, "Active").show(ui);
        ui.horizontal(|ui| {
            for n in 1..=3 {
                Radio::new(&mut self.copies, n, n.to_string()).tooltip("How many copies to keep").show(ui);
            }
        });
        Slider::new(&mut self.amount, 0.0..=1.0).show(ui);
        Progress::new(self.amount).show(ui);
        ui.horizontal(|ui| {
            Button::new("Save").primary().show(ui);
            Button::new("Preview").show(ui);
            Button::new("Skip").quiet().show(ui);
        });
        ui.horizontal(|ui| {
            Button::new("Delete").danger().show(ui);
            ui.add_enabled(false, Button::new("Disabled").tooltip("Save the project first"));
        });
    }
}

struct Gallery {
    theme: Theme,
    styles: Vec<Style>,
    forms: Vec<Form>,
    email: String,
}

impl Gallery {
    fn new() -> Self {
        // A style of your own starts from another.
        let terminal = Style::TECHNICAL.named("Terminal").with(|s| {
            s.cut = 0.0;
            s.field = Field::Boxed;
            s.ornaments = false;
            s.gap = 6.0;
        });
        let form = Form { name: String::new(), page: "General", copies: 1, every: "Every day", summary: true, active: true, amount: 0.6 };
        Self {
            theme: Theme::default(),
            styles: Style::ALL.into_iter().chain([terminal]).collect(),
            forms: vec![form; 5],
            email: "someone at example.com".into(),
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        let before = self.theme.clone();
        ui.horizontal(|ui| {
            ui.label("Style");
            Dropdown::new(&mut self.theme.style, &self.styles, |s| s.name.to_string()).width(150.0).show(ui);
            ui.label("Palette");
            Dropdown::new(&mut self.theme.palette, &Palette::ALL, |p| p.name.to_string()).width(150.0).show(ui);
            ui.label("Fonts");
            Dropdown::new(&mut self.theme.fonts, &[Fonts::plex(), Fonts::inter(), Fonts::EGUI], |f| f.name.to_string())
                .width(130.0)
                .show(ui);
        });
        if self.theme != before {
            install(ui.ctx(), self.theme.clone());
        }
    }

    fn contents(&mut self, ui: &mut Ui) {
        self.settings(ui);
        ui.add_space(4.0);
        ui.weak("Each card has a style of its own. Colours and fonts follow the app.");
        ui.columns(3, |columns| {
            for ((ui, style), form) in columns.iter_mut().zip(Style::ALL).zip(&mut self.forms) {
                Card::new(style.name.clone()).style(style).show(ui, |ui| form.show(ui));
            }
        });
        ui.add_space(4.0);
        ui.weak("The style follows the app. The second card has its own accent, the third its own palette.");
        ui.columns(3, |columns| {
            Card::new("Like the app").show(&mut columns[0], |ui| {
                ui.label("Buttons with a style of their own:");
                ui.horizontal_wrapped(|ui| {
                    for style in &self.styles {
                        Button::new(style.name.clone()).style(style.clone()).show(ui);
                    }
                });
                Button::new("Publish").primary().accent(Color32::from_rgb(76, 195, 138)).show(ui);
                let problem = (!self.email.contains('@')).then_some("An address has an @ in it");
                TextInput::new(&mut self.email).hint("E-mail").error(problem).show(ui);
            });
            Card::new("Own accent").accent(Color32::from_rgb(214, 112, 48)).show(&mut columns[1], |ui| self.forms[3].show(ui));
            let other = if theme(&columns[2]).palette.dark { Palette::BRICK_LIGHT } else { Palette::TEAL_DARK };
            Card::new("Own palette").palette(other).show(&mut columns[2], |ui| self.forms[4].show(ui));
        });
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ground = egui::Frame::NONE.fill(theme(ui).palette.bg).inner_margin(20);
        ground.show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            egui::ScrollArea::vertical().show(ui, |ui| self.contents(ui));
        });
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([1180.0, 1080.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "viewr gallery",
        options,
        Box::new(|cc| {
            let gallery = Gallery::new();
            install(&cc.egui_ctx, gallery.theme.clone());
            Ok(Box::new(gallery))
        }),
    )
}
