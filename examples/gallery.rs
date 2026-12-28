//! Every component in every style, then sections and single components that differ from the app.
//!
//!     cargo run --example gallery

use eframe::egui::{self, Align, Color32, Layout, Ui};
use viewr::{
    Answer, Button, Card, Checkbox, Column, Density, Dialog, Dropdown, Field, Fonts, Grid, Menu, MenuBar, MenuItem, Page, Palette,
    Progress, Radio, Sidebar, Slider, Sort, Status, StatusBar, Style, Switch, Table, Tabs, TextInput, Theme, TitleBar, install, notify,
    show_notices, theme, theme_scope,
};

/// The dialog that a form has open.
#[derive(Clone, Copy, PartialEq)]
enum Open {
    Rename,
    Delete,
}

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
    link: bool,
    may: &'static str,
    invite: String,
    open: Option<Open>,
    draft: String,
    files: Vec<File>,
    sort: Option<Sort>,
    file: Option<usize>,
}

#[derive(Clone)]
struct File {
    name: &'static str,
    size: u32,
    shared: bool,
}

impl Form {
    fn new() -> Self {
        Self {
            name: String::new(),
            page: "General",
            every: "Every day",
            copies: 1,
            summary: true,
            active: true,
            amount: 0.6,
            link: true,
            may: "Can view",
            invite: String::new(),
            open: None,
            draft: String::new(),
            files: [("Budget.ods", 48), ("Cover.png", 2310), ("Notes.txt", 3), ("Plan.pdf", 412), ("Team photo from the summer.jpg", 5120)]
                .map(|(name, size)| File { name, size, shared: size < 100 })
                .into(),
            sort: None,
            file: Some(1),
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            Tabs::new(&mut self.page, &["General", "Sharing", "Files"], |s| s.to_string()).show(ui);
            Menu::new("More").show(ui, |ui| {
                if MenuItem::new("Rename…").show(ui).clicked() {
                    (self.open, self.draft) = (Some(Open::Rename), self.name.clone());
                }
                if MenuItem::new("Duplicate").show(ui).clicked() {
                    notify(ui.ctx(), Status::Info, "This is a gallery, so there is nothing to duplicate");
                }
                ui.separator();
                if MenuItem::new("Delete…").danger().show(ui).clicked() {
                    self.open = Some(Open::Delete);
                }
            });
        });
        match self.page {
            "General" => self.general(ui),
            "Files" => self.files(ui),
            _ => self.sharing(ui),
        }
        self.dialogs(ui);
    }

    /// Drawn here, so that they have the theme of the form's card.
    fn dialogs(&mut self, ui: &mut Ui) {
        let answer = match self.open {
            None => return,
            Some(Open::Rename) => {
                let dialog = Dialog::new("Rename the project").accept("Rename").cancel("Cancel").ready(!self.draft.trim().is_empty());
                dialog.show_with(ui, |ui| {
                    TextInput::new(&mut self.draft).hint("Project name").autofocus().show(ui);
                })
            }
            Some(Open::Delete) => {
                let dialog = Dialog::new("Delete the project?").status(Status::Warn).text("Its history and its shared links go with it.");
                dialog.accept("Delete").danger().cancel("Cancel").other("Archive").show(ui)
            }
        };
        let Some(answer) = answer else { return };
        match (self.open.take(), answer) {
            (_, Answer::Cancel) => {}
            (Some(Open::Rename), _) => self.name = self.draft.trim().to_owned(),
            (_, Answer::Other) => notify(ui.ctx(), Status::Ok, "Archived"),
            (_, Answer::Accept) => {
                *self = Self::new();
                notify(ui.ctx(), Status::Ok, "Deleted");
            }
        }
    }

    fn sharing(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.link, "Anyone with the link").show(ui);
        ui.add_enabled_ui(self.link, |ui| {
            for may in ["Can view", "Can comment", "Can edit"] {
                Radio::new(&mut self.may, may, may).show(ui);
            }
        });
        ui.separator();
        TextInput::new(&mut self.invite).hint("E-mail address").show(ui);
        if ui.add_enabled(!self.invite.is_empty(), Button::new("Invite").primary()).clicked() {
            self.invite.clear();
        }
    }

    fn files(&mut self, ui: &mut Ui) {
        let columns = [Column::new("Name"), Column::new("kB").width(70.0).right(), Column::new("Shared").width(80.0).unsorted()];
        let table = Table::new(&columns).sort(&mut self.sort).select(&mut self.file).empty("No files");
        let mut delete = None;
        let table = table.show(ui, self.files.len(), |row| {
            let index = row.index();
            let file = &mut self.files[index];
            row.text(file.name);
            row.text(file.size.to_string());
            row.cell(|ui| Switch::new(&mut file.shared, "").show(ui));
            row.menu(|ui| {
                if MenuItem::new("Delete").danger().show(ui).clicked() {
                    delete = Some(index);
                }
            });
        });
        if let Some(index) = table.opened {
            notify(ui.ctx(), Status::Info, format!("Opened {}", self.files[index].name));
        }
        if table.sorted
            && let Some(sort) = self.sort
        {
            // The selection is a place, so it moves along with its file.
            let selected = self.file.map(|i| self.files[i].name);
            self.files.sort_by(|a, b| {
                sort.order(match sort.column {
                    0 => a.name.cmp(b.name),
                    _ => a.size.cmp(&b.size),
                })
            });
            self.file = self.files.iter().position(|f| Some(f.name) == selected);
        }
        if let Some(index) = delete {
            self.files.remove(index);
            self.file = None;
        }
    }

    fn general(&mut self, ui: &mut Ui) {
        TextInput::new(&mut self.name).hint("Project name").show(ui);
        Dropdown::new(&mut self.every, &["Every day", "Every week", "Never"], |s| s.to_string()).show(ui);
        Checkbox::new(&mut self.summary, "Send a summary").show(ui);
        Switch::new(&mut self.active, "Active").show(ui);
        ui.horizontal_wrapped(|ui| {
            for n in 1..=3 {
                Radio::new(&mut self.copies, n, n.to_string()).tooltip("How many copies to keep").show(ui);
            }
        });
        Slider::new(&mut self.amount, 0.0..=1.0).show(ui);
        Progress::new(self.amount).show(ui);
        ui.horizontal_wrapped(|ui| {
            if Button::new("Save").primary().show(ui).clicked() {
                match self.name.trim() {
                    "" => notify(ui.ctx(), Status::Warn, "The project has no name yet"),
                    name => notify(ui.ctx(), Status::Ok, format!("{name} is saved")),
                }
            }
            Button::new("Preview").show(ui);
            Button::new("Skip").quiet().show(ui);
        });
        ui.horizontal_wrapped(|ui| {
            if Button::new("Delete…").danger().show(ui).clicked() {
                self.open = Some(Open::Delete);
            }
            ui.add_enabled(false, Button::new("Disabled").tooltip("Save the project first"));
        });
    }
}

struct Gallery {
    theme: Theme,
    styles: Vec<Style>,
    forms: Vec<Form>,
    email: String,
    failed: bool,
    number: Option<usize>,
    sidebar: bool,
    title_bar: bool,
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
        Self {
            theme: Theme::default(),
            styles: Style::ALL.into_iter().chain([terminal]).collect(),
            forms: vec![Form::new(); 8],
            email: "someone at example.com".into(),
            failed: false,
            number: None,
            sidebar: true,
            title_bar: false,
        }
    }

    fn menus(&mut self, ui: &mut Ui) {
        Menu::new("File").show(ui, |ui| {
            if MenuItem::new("Reset the forms").show(ui).clicked() {
                self.forms.fill(Form::new());
            }
            ui.separator();
            if MenuItem::new("Quit").shortcut("Ctrl+Q").show(ui).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        Menu::new("View").show(ui, |ui| {
            if MenuItem::new("Sidebar").checked(self.sidebar).show(ui).clicked() {
                self.sidebar = !self.sidebar;
            }
            ui.separator();
            Menu::new("Style").show(ui, |ui| {
                for style in &self.styles {
                    if MenuItem::new(style.name.clone()).checked(*style == self.theme.style).show(ui).clicked() {
                        self.theme.style = style.clone();
                    }
                }
            });
            Menu::new("Palette").show(ui, |ui| {
                for palette in Palette::ALL {
                    if MenuItem::new(palette.name.clone()).checked(palette == self.theme.palette).show(ui).clicked() {
                        self.theme.palette = palette;
                    }
                }
            });
        });
    }

    fn settings(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        ui.weak("Style");
        Dropdown::new(&mut self.theme.style, &self.styles, |s| s.name.to_string()).width(width).show(ui);
        ui.weak("Palette");
        Dropdown::new(&mut self.theme.palette, &Palette::ALL, |p| p.name.to_string()).width(width).show(ui);
        ui.weak("Fonts");
        let fonts = [Fonts::plex(), Fonts::atkinson(), Fonts::EGUI];
        Dropdown::new(&mut self.theme.fonts, &fonts, |f| f.name.to_string()).width(width).show(ui);
        ui.weak("Text size");
        Slider::new(&mut self.theme.text_size, 11.0..=18.0).step(0.5).show(ui);
        let mut compact = self.theme.density == Density::Compact;
        Switch::new(&mut compact, "Compact").show(ui);
        self.theme.density = if compact { Density::Compact } else { Density::Comfortable };
        if Switch::new(&mut self.title_bar, "Own title bar").show(ui).changed() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Decorations(!self.title_bar));
        }
    }

    fn status(&mut self, ui: &mut Ui) {
        ui.label(format!("{}, {}", self.theme.style.name, self.theme.palette.name));
        ui.separator();
        let files: usize = self.forms.iter().map(|f| f.files.len()).sum();
        ui.label(format!("{files} files"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            Progress::new(self.forms[0].amount).width(120.0).tooltip("Follows the slider in the first card").show(ui);
            ui.label("Progress");
        });
    }

    fn contents(&mut self, ui: &mut Ui) {
        ui.weak("Each card has a style of its own. Colours, fonts and density follow the app.");
        let (own, rest) = self.forms.split_at_mut(Style::ALL.len());
        Grid::new().show(ui, |grid| {
            for (style, form) in Style::ALL.into_iter().zip(own) {
                grid.cell(|ui| Card::new(style.name.clone()).style(style).show(ui, |ui| form.show(ui)));
            }
            grid.cell(|ui| {
                Card::new("Like the app").show(ui, |ui| {
                    ui.label("Buttons with a style of their own:");
                    ui.horizontal_wrapped(|ui| {
                        for style in &self.styles {
                            Button::new(style.name.clone()).style(style.clone()).show(ui);
                        }
                    });
                    if Button::new("Publish").primary().accent(Color32::from_rgb(76, 195, 138)).show(ui).clicked() {
                        self.failed = true;
                    }
                    if self.failed {
                        let report = "POST /projects/12/publish\n504 Gateway Timeout\nafter 3 attempts in 30.2 s";
                        let dialog = Dialog::new("The project is not published").status(Status::Error).text("The server did not answer.");
                        if let Some(answer) = dialog.detail(report).accept("Try again").cancel("Close").show(ui) {
                            self.failed = false;
                            if answer == Answer::Accept {
                                notify(ui.ctx(), Status::Error, "Still no answer from the server");
                            }
                        }
                    }
                    let problem = (!self.email.contains('@')).then_some("An address has an @ in it");
                    TextInput::new(&mut self.email).hint("E-mail").error(problem).show(ui);
                })
            });
        });
        ui.add_space(4.0);
        ui.weak("The style follows the app. Each card changes one thing: the accent, the palette or the density.");
        Grid::new().show(ui, |grid| {
            grid.cell(|ui| Card::new("Own accent").accent(Color32::from_rgb(214, 112, 48)).show(ui, |ui| rest[0].show(ui)));
            grid.cell(|ui| {
                let other = if theme(ui).palette.dark { Palette::BRICK_LIGHT } else { Palette::TEAL_DARK };
                Card::new("Own palette").palette(other).show(ui, |ui| rest[1].show(ui));
            });
            let compact = |t: Theme| t.density(Density::Compact);
            grid.cell(|ui| theme_scope(ui, compact, |ui| Card::new("Compact").show(ui, |ui| rest[2].show(ui))));
        });
        ui.add_space(4.0);
        Card::new("A million rows").show(ui, |ui| {
            let columns = [Column::new("Number"), Column::new("Square").right(), Column::new("Binary").right()];
            Table::new(&columns).select(&mut self.number).height(320.0).show(ui, 1_000_000, |row| {
                let n = row.index() as u64;
                row.text(n.to_string());
                row.text((n * n).to_string());
                row.text(format!("{n:b}"));
            });
        });
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Q)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let before = self.theme.clone();
        // The menus go in the title bar when the app draws its own.
        if self.title_bar {
            TitleBar::new("viewr gallery").show(ui, |ui| self.menus(ui));
        } else {
            MenuBar::new().docked().show(ui, |ui| self.menus(ui));
        }
        StatusBar::new().show(ui, |ui| self.status(ui));
        let mut open = self.sidebar;
        Sidebar::left("theme").open(&mut open).show(ui, |ui| self.settings(ui));
        self.sidebar = open;
        Page::new().show(ui, |ui| self.contents(ui));
        show_notices(ui);
        if self.theme != before {
            install(ui.ctx(), self.theme.clone());
        }
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([1360.0, 860.0]).with_min_inner_size([560.0, 360.0]);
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
