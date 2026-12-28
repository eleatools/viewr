//! Choosing files, a folder and where to save. The app only shows the paths it gets, and changes no files.
//!
//!     cargo run --example picker --features file-picker

use eframe::egui::{self, Ui};
use viewr::{Button, Card, FilePicker, Page, Picked, Theme, install};

#[derive(Default)]
struct App {
    picker: Option<FilePicker>,
    paths: Vec<String>,
}

impl App {
    fn buttons(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if Button::new("Open a file…").primary().show(ui).clicked() {
                self.picker = Some(FilePicker::open());
            }
            if Button::new("Open images…").show(ui).clicked() {
                let picker = FilePicker::open_many().title("Open images");
                self.picker = Some(picker.kind("Images", &["png", "jpg", "jpeg", "webp"]).kind("All files", &[]));
            }
            if Button::new("Choose a folder…").show(ui).clicked() {
                self.picker = Some(FilePicker::folder());
            }
            if Button::new("Save as…").show(ui).clicked() {
                self.picker = Some(FilePicker::save("report").kind("Text", &["txt"]).kind("Markdown", &["md"]));
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        Page::new().show(ui, |ui| {
            Card::new("File picker").show(ui, |ui| {
                self.buttons(ui);
                for path in &self.paths {
                    ui.label(path);
                }
            });
        });
        // It stays for as long as it is open, and says once how it was closed.
        if let Some(picker) = &mut self.picker
            && let Some(picked) = picker.show(ui)
        {
            self.picker = None;
            self.paths = match picked {
                Picked::Cancelled => vec!["Nothing was chosen".into()],
                Picked::Paths(paths) => paths.iter().map(|path| path.display().to_string()).collect(),
            };
        }
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([900.0, 640.0]).with_min_inner_size([420.0, 360.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "File picker",
        options,
        Box::new(|cc| {
            install(&cc.egui_ctx, Theme::default());
            Ok(Box::new(App::default()))
        }),
    )
}
