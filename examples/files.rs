//! The files of a folder in a table that can be sorted, with menus, a menu on each row and a status bar. It changes no files.
//!
//!     cargo run --example files

use eframe::egui::{self, Key, Ui};
use std::path::PathBuf;
use viewr::{
    Button, Column, Menu, MenuBar, MenuItem, Page, Palette, Sort, Status, StatusBar, Style, Table, TextInput, Theme, install, notify,
    show_notices,
};

struct Entry {
    name: String,
    folder: bool,
    size: u64,
}

struct App {
    folder: PathBuf,
    entries: Vec<Entry>,
    hidden: bool,
    filter: String,
    sort: Option<Sort>,
    selected: Option<usize>,
}

impl App {
    fn new() -> Self {
        Self {
            folder: std::env::current_dir().unwrap_or_default(),
            entries: vec![],
            hidden: false,
            filter: String::new(),
            sort: Some(Sort { column: 0, descending: false }),
            selected: None,
        }
    }

    fn open(&mut self, ctx: &egui::Context, folder: PathBuf) {
        let read = match std::fs::read_dir(&folder) {
            Ok(read) => read,
            Err(error) => return notify(ctx, Status::Error, format!("{} cannot be opened: {error}", folder.display())),
        };
        let entry = |e: std::fs::DirEntry| {
            let about = e.metadata().ok()?;
            Some(Entry { name: e.file_name().to_string_lossy().into_owned(), folder: about.is_dir(), size: about.len() })
        };
        self.entries = read.flatten().filter_map(entry).collect();
        self.folder = folder;
        self.selected = None;
        self.filter.clear();
        self.order();
    }

    /// Folders come first in any order.
    fn order(&mut self) {
        let Some(sort) = self.sort else { return };
        self.entries.sort_by(|a, b| {
            b.folder.cmp(&a.folder).then_with(|| {
                sort.order(match sort.column {
                    0 => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    _ => a.size.cmp(&b.size),
                })
            })
        });
    }

    fn up(&mut self, ctx: &egui::Context) {
        if let Some(parent) = self.folder.parent() {
            self.open(ctx, parent.to_owned());
        }
    }

    fn menus(&mut self, ui: &mut Ui) {
        Menu::new("File").show(ui, |ui| {
            if MenuItem::new("Read again").shortcut("F5").show(ui).clicked() {
                self.open(ui.ctx(), self.folder.clone());
            }
            ui.separator();
            if MenuItem::new("Quit").show(ui).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        Menu::new("View").show(ui, |ui| {
            if MenuItem::new("Hidden files").checked(self.hidden).show(ui).clicked() {
                self.hidden = !self.hidden;
                self.selected = None;
            }
        });
    }

    fn contents(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.add_enabled(self.folder.parent().is_some(), Button::new("Up")).clicked() {
                self.up(ui.ctx());
            }
            if TextInput::new(&mut self.filter).hint("Filter by name").show(ui).changed() {
                self.selected = None;
            }
        });

        // The places of the rows that are shown. The table draws only those that can be seen.
        let wanted = self.filter.to_lowercase();
        let fits = |e: &Entry| (self.hidden || !e.name.starts_with('.')) && e.name.to_lowercase().contains(&wanted);
        let shown: Vec<usize> = (0..self.entries.len()).filter(|&i| fits(&self.entries[i])).collect();

        let columns = [Column::new("Name"), Column::new("Size").width(110.0).right()];
        let table = Table::new(&columns).id("files").sort(&mut self.sort).select(&mut self.selected).empty("Nothing here");
        let mut open = None;
        let table = table.show(ui, shown.len(), |row| {
            let index = row.index();
            let entry = &self.entries[shown[index]];
            row.text(if entry.folder { format!("{}/", entry.name) } else { entry.name.clone() });
            row.text(if entry.folder { String::new() } else { size(entry.size) });
            row.menu(|ui| {
                if entry.folder && MenuItem::new("Open").show(ui).clicked() {
                    open = Some(index);
                }
                if MenuItem::new("Copy the path").show(ui).clicked() {
                    ui.ctx().copy_text(self.folder.join(&entry.name).display().to_string());
                    notify(ui.ctx(), Status::Ok, "The path is copied");
                }
            });
        });
        if table.sorted {
            self.selected = None;
            self.order();
        } else if let Some(index) = open.or(table.opened) {
            let entry = &self.entries[shown[index]];
            if entry.folder {
                self.open(ui.ctx(), self.folder.join(&entry.name));
            } else {
                notify(ui.ctx(), Status::Info, format!("{} is a file, and this example only opens folders", entry.name));
            }
        }
    }
}

fn size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} B"),
        1_000..1_000_000 => format!("{:.1} kB", bytes as f64 / 1e3),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(Key::F5)) {
            self.open(ui.ctx(), self.folder.clone());
        }
        MenuBar::new().docked().show(ui, |ui| self.menus(ui));
        StatusBar::new().show(ui, |ui| {
            let count = self.entries.len();
            ui.label(format!("{count} {} in {}", if count == 1 { "item" } else { "items" }, self.folder.display()));
        });
        // The table scrolls by itself, so the page stays in place.
        Page::new().fixed().show(ui, |ui| self.contents(ui));
        show_notices(ui);
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([760.0, 560.0]).with_min_inner_size([420.0, 300.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Files",
        options,
        Box::new(|cc| {
            install(&cc.egui_ctx, Theme::new(Style::PLAIN, Palette::MONO_LIGHT));
            let mut app = App::new();
            app.open(&cc.egui_ctx, app.folder.clone());
            Ok(Box::new(app))
        }),
    )
}
