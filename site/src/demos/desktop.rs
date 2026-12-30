//! What a browser has no place for: a picture and the code.

use super::Demo;
use crate::code::function;
use viewr::egui::{ColorImage, Image, TextureHandle, TextureOptions, Ui};

/// A picture of a component, taken on a computer.
struct Picture {
    file: &'static [u8],
    about: &'static str,
    shown: Option<TextureHandle>,
}

impl Picture {
    fn show(&mut self, ui: &mut Ui) {
        ui.weak("This one is for the desktop, so here is a picture of it.");
        let texture = self.shown.get_or_insert_with(|| {
            let picture = image::load_from_memory(self.file).map(|p| p.to_rgba8()).unwrap_or_default();
            let size = [picture.width() as usize, picture.height() as usize];
            ui.ctx().load_texture(self.about, ColorImage::from_rgba_unmultiplied(size, &picture), TextureOptions::LINEAR)
        });
        ui.add(Image::new(&*texture).max_width(ui.available_width()).alt_text(self.about));
    }
}

pub struct TitleBarDemo(Picture);

impl Default for TitleBarDemo {
    fn default() -> Self {
        let file = include_bytes!("../../pictures/title_bar.png");
        Self(Picture { file, about: "A window with menus, its title and its buttons in one bar", shown: None })
    }
}

impl Demo for TitleBarDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        self.0.show(ui);
        let items = "/// For `eframe::NativeOptions`: a window without the bar of the system.\nfn viewport() -> egui::ViewportBuilder {\n    \
                     egui::ViewportBuilder::default().with_decorations(false)\n}\n";
        let body = "    // Before everything else.\n    TitleBar::new(\"My app\").show(ui, |ui| {\n        Menu::new(\"File\").show(ui, |ui| {\n            \
                    if MenuItem::new(\"Open…\").show(ui).clicked() {\n                // What it does.\n            }\n        });\n    });\n";
        function(items, "draw", &["ui: &mut egui::Ui"], body)
    }

    fn options(&mut self, ui: &mut Ui) {
        ui.label("The title can stand on the left, in the middle or on the right, and the buttons on either side.");
        ui.label("The bar can have any height, and any components in it.");
    }
}

pub struct FilePickerDemo(Picture);

impl Default for FilePickerDemo {
    fn default() -> Self {
        let file = include_bytes!("../../pictures/file_picker.png");
        Self(Picture { file, about: "A dialog with places, the files of a folder and a search", shown: None })
    }
}

impl Demo for FilePickerDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        self.0.show(ui);
        let body = "    if Button::new(\"Open images…\").show(ui).clicked() {\n        \
                    *picker = Some(FilePicker::open_many().kind(\"Images\", &[\"png\", \"jpg\"]));\n    }\n    \
                    // It stays for as long as it is open, and says once what was chosen.\n    if let Some(open) = picker\n        \
                    && let Some(picked) = open.show(ui)\n    {\n        *picker = None;\n        for path in picked.paths() {\n            \
                    println!(\"{}\", path.display());\n        }\n    }\n";
        let code = function("", "draw", &["ui: &mut egui::Ui", "picker: &mut Option<FilePicker>"], body);
        format!(
            "// In Cargo.toml: viewr = {{ version = \"{}\", features = [\"file-picker\"] }}\n{code}",
            crate::intro::short(crate::intro::version())
        )
    }

    fn options(&mut self, ui: &mut Ui) {
        ui.label("It chooses a file, several, a folder, or where to save.");
        ui.label("It can start in a folder of yours, show only some kinds of files, and have places of yours on the left.");
    }
}

#[cfg(test)]
mod all {
    use super::*;

    impl TitleBarDemo {
        pub fn all() -> Vec<Self> {
            vec![Self::default()]
        }
    }
    impl FilePickerDemo {
        pub fn all() -> Vec<Self> {
            vec![Self::default()]
        }
    }

    #[test]
    fn pictures_open() {
        for picture in [TitleBarDemo::default().0, FilePickerDemo::default().0] {
            assert!(image::load_from_memory(picture.file).is_ok(), "{}", picture.about);
        }
    }
}
