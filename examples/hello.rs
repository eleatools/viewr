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
                if ui.add_enabled(!self.name.is_empty(), Button::new("Greet").primary()).clicked() {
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
    let viewport = egui::ViewportBuilder::default().with_inner_size([380.0, 260.0]);
    eframe::run_native("Hello", eframe::NativeOptions { viewport, ..Default::default() }, Box::new(run))
}
