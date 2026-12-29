//! The file dialog of the system, from the crate `rfd`, in place of viewr's. The window goes on as usual while it is open.
//!
//!     cargo run --example system_picker

use eframe::egui::{self, Ui};
use std::{path::PathBuf, sync::mpsc};
use viewr::{Button, Card, Page, Theme, install};

#[derive(Default)]
struct App {
    /// Brings the answer of the dialog that is open.
    choosing: Option<mpsc::Receiver<Option<PathBuf>>>,
    path: Option<PathBuf>,
}

impl App {
    fn choose(&mut self, ctx: &egui::Context, window: &eframe::Frame) {
        // Asked for here, as macOS opens dialogs from the main thread, and waited for in another, which leaves this one free.
        let dialog = rfd::AsyncFileDialog::new().set_parent(window).add_filter("Images", &["png", "jpg"]).pick_file();
        let (send, receive) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let file = pollster::block_on(dialog);
            let _ = send.send(file.map(|file| file.path().to_owned()));
            // The window may be asleep.
            ctx.request_repaint();
        });
        self.choosing = Some(receive);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, window: &mut eframe::Frame) {
        if let Some(answer) = self.choosing.as_ref().and_then(|answer| answer.try_recv().ok()) {
            self.choosing = None;
            self.path = answer;
        }
        Page::new().show(ui, |ui| {
            Card::new("The system's file dialog").show(ui, |ui| {
                if ui.add_enabled(self.choosing.is_none(), Button::new("Open an image…").primary()).clicked() {
                    self.choose(ui.ctx(), window);
                }
                match &self.path {
                    Some(path) => ui.label(path.display().to_string()),
                    None => ui.weak("Nothing is chosen"),
                };
            });
        });
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([520.0, 240.0]).with_min_inner_size([300.0, 200.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "System picker",
        options,
        Box::new(|cc| {
            install(&cc.egui_ctx, Theme::default());
            Ok(Box::new(App::default()))
        }),
    )
}
