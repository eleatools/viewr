//! The smallest app: a theme, a card, a field and a button.
//!
//!     cargo run --example hello

use eframe::egui;
use viewr::{Button, Card, Page, Status, TextInput, Theme, install, notify, show_notices};

#[derive(Default)]
struct App {
    name: String,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        Page::new().show(ui, |ui| {
            Card::new("Hello").show(ui, |ui| {
                TextInput::new(&mut self.name).hint("Your name").show(ui);
                if Button::new("Greet").primary().show(ui).clicked() {
                    notify(ui.ctx(), Status::Ok, format!("Hello, {}!", self.name));
                }
            });
        });
        show_notices(ui);
    }
}

fn main() -> eframe::Result {
    let run = |cc: &eframe::CreationContext<'_>| {
        install(&cc.egui_ctx, Theme::default());
        Ok(Box::new(App::default()) as Box<dyn eframe::App>)
    };
    eframe::run_native("Hello", eframe::NativeOptions::default(), Box::new(run))
}
