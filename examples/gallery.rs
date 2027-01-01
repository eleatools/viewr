//! Every component in every style, and sections and single components that differ from the app. The sidebar chooses between a form
//! drawn in each style, and the other components in the style of the app.
//!
//!     cargo run --example gallery

use eframe::egui::{self, Align, Color32, Key, Layout, Modifiers, Ui};
use std::collections::BTreeSet;
use viewr::{
    Action, Actions, Answer, Badge, Banner, Button, ButtonKind, Card, Checkbox, Collapsible, Column, CopyButton, Density, Dialog, Dropdown,
    EmptyState, Field, Fonts, FormField, Grid, Highlight, Icon, List, Menu, MenuBar, MenuItem, Notice, NumberInput, Page, Palette, Pattern,
    Progress, Radio, RangeSlider, Sidebar, Slider, Sort, Spinner, Split, Status, StatusBar, StatusDot, Style, Switch, Table, Tabs,
    TextInput, Theme, TitleBar, install, notify, popover, show_notices, theme, theme_scope,
};

/// What the menus, the keys and the palette do.
#[derive(Clone, Copy, PartialEq)]
enum Do {
    Reset,
    Quit,
    Sidebar,
    Compact,
}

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

/// What the page with the other components edits.
struct Parts {
    name: String,
    password: String,
    find: String,
    notes: String,
    weight: f64,
    seats: u32,
    toppings: [bool; 3],
    busy: bool,
    done: f32,
    offline: bool,
    news: bool,
    marks: [bool; 3],
    folder: &'static str,
    folders: Vec<&'static str>,
    file: &'static str,
    files: Vec<&'static str>,
    city: &'static str,
    visits: Vec<&'static str>,
    start: String,
    price: (u32, u32),
    rows: BTreeSet<usize>,
    tasks: Vec<&'static str>,
    bin: Vec<&'static str>,
    wrap: bool,
    advanced: bool,
}

const TASKS: [&str; 5] = ["Order paper", "Call the printer", "Check the proofs", "Send the invoice", "Water the plants"];
const FILES: [&str; 6] = ["notes.txt", "plan.md", "budget.csv", "letter.txt", "names.csv", "readme.md"];
const CITIES: [&str; 12] =
    ["Amsterdam", "Athens", "Berlin", "Brussels", "Copenhagen", "Dublin", "Helsinki", "Lisbon", "Madrid", "Paris", "Prague", "Vienna"];

impl Parts {
    fn new() -> Self {
        Self {
            name: String::new(),
            password: "correct horse".into(),
            find: "proofs".into(),
            notes: "The first line\nand another".into(),
            weight: 2.5,
            seats: 4,
            toppings: [true, false, true],
            busy: false,
            done: 0.65,
            offline: true,
            news: true,
            marks: [true, false, false],
            folder: "Inbox",
            folders: vec!["Inbox", "Sent", "Drafts"],
            file: "notes.txt",
            files: FILES.into(),
            city: "Lisbon",
            visits: vec![],
            start: String::new(),
            price: (20, 70),
            rows: [1, 2].into(),
            tasks: TASKS.into(),
            bin: vec![],
            wrap: true,
            advanced: false,
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        ui.weak("These follow the style, the palette and the density of the app.");
        Grid::new().show(ui, |grid| {
            grid.cell(|ui| Card::new("Forms").show(ui, |ui| self.forms(ui)));
            grid.cell(|ui| Card::new("Waiting").show(ui, |ui| self.waiting(ui)));
            grid.cell(|ui| Card::new("Messages").show(ui, |ui| self.messages(ui)));
            grid.cell(|ui| Card::new("Choosing").show(ui, |ui| self.choosing(ui)));
            grid.cell(|ui| Card::new("Several rows").show(ui, |ui| self.rows(ui)));
            grid.cell(|ui| Card::new("Structure").show(ui, |ui| self.structure(ui)));
        });
    }

    fn forms(&mut self, ui: &mut Ui) {
        let problem = self.name.trim().is_empty().then_some("A name is needed");
        FormField::new("Name").error(problem).show(ui, |ui| TextInput::new(&mut self.name).show(ui));
        let password = FormField::new("Password").help("At least twelve characters");
        password.show(ui, |ui| TextInput::new(&mut self.password).reveal("Show the password").show(ui));
        FormField::new("Weight").show(ui, |ui| NumberInput::new(&mut self.weight).range(0.0..=100.0).step(0.5).unit("kg").show(ui));
        FormField::new("Seats").show(ui, |ui| NumberInput::new(&mut self.seats).range(1..=12).buttons(true).show(ui));
        FormField::new("Notes").show(ui, |ui| TextInput::new(&mut self.notes).lines(3).show(ui));
        let ticked = self.toppings.iter().filter(|on| **on).count();
        let mut all = ticked == self.toppings.len();
        let some = ticked > 0 && !all;
        if Checkbox::new(&mut all, "All toppings").half(some).show(ui).changed() {
            self.toppings.fill(all);
        }
        ui.horizontal_wrapped(|ui| {
            for (on, name) in self.toppings.iter_mut().zip(["Basil", "Olives", "Capers"]) {
                Checkbox::new(on, name).show(ui);
            }
        });
    }

    fn waiting(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.busy, "Something is being done").show(ui);
        ui.horizontal(|ui| {
            Button::new("Save").primary().busy(self.busy).show(ui);
            if self.busy {
                Spinner::new().show(ui);
                ui.label("Saving");
            }
        });
        Slider::new(&mut self.done, 0.0..=1.0).show(ui);
        ui.horizontal(|ui| {
            Progress::new(self.done).ring().text(format!("{:.0} %", self.done * 100.0)).show(ui);
            if self.busy {
                Progress::endless().ring().show(ui);
            }
        });
        Progress::new(self.done).show(ui);
        if self.busy {
            Progress::endless().show(ui);
        }
    }

    fn messages(&mut self, ui: &mut Ui) {
        if self.offline && Banner::new(Status::Warn, "You are offline").action("Try again").show(ui) {
            self.offline = false;
        }
        Banner::new(Status::Info, "A new version is out").open(&mut self.news).show(ui);
        if !(self.offline && self.news) && Button::new("Show the messages again").show(ui).clicked() {
            (self.offline, self.news) = (true, true);
        }
        ui.horizontal_wrapped(|ui| {
            Badge::new("12").show(ui);
            for (status, text) in [(Status::Info, "New"), (Status::Ok, "Paid"), (Status::Warn, "Late"), (Status::Error, "Failed")] {
                Badge::new(text).status(status).show(ui);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (on, (icon, name)) in self.marks.iter_mut().zip([("B", "Bold"), ("I", "Italic"), ("U", "Underlined")]) {
                if Button::new(name).icon(icon).only_icon().pressed(*on).show(ui).clicked() {
                    *on = !*on;
                }
            }
            Button::new("Favourite").icon("★").show(ui);
            let dot = Icon::paint(|painter, rect, color| _ = painter.circle_filled(rect.center(), rect.width() / 4.0, color));
            Button::new("Record").icon(dot).quiet().show(ui);
            CopyButton::new("viewr").kind(ButtonKind::Quiet).show(ui);
        });
    }

    fn choosing(&mut self, ui: &mut Ui) {
        // Files that can be closed, and put in another order by dragging, like the folders below.
        let (mut closed, mut moved) = (None, None);
        let files = Tabs::new(&mut self.file, &self.files, |f| f.to_string()).mark(|f| *f == "plan.md");
        files.close(&mut closed).reorder(&mut moved).scroll().show(ui);
        if let Some(moved) = moved {
            moved.apply(&mut self.files);
        }
        if let Some(closed) = closed {
            let gone = self.files.remove(closed);
            if gone == self.file {
                self.file = self.files.get(closed).or(self.files.last()).copied().unwrap_or_default();
            }
        }
        if !self.files.is_empty() {
            ui.weak(format!("Here is what {} says.", self.file));
        } else if Button::new("Open the files again").show(ui).clicked() {
            (self.file, self.files) = (FILES[0], FILES.into());
        }
        let mut moved = None;
        List::new(&mut self.folder, &self.folders, |s| s.to_string())
            .icon(|s| match *s {
                "Inbox" => "📥",
                "Sent" => "📤",
                _ => "📝",
            })
            .badge(|s| (*s == "Inbox").then(|| Badge::new("3").status(Status::Info)))
            .reorder(&mut moved)
            .show(ui);
        if let Some(moved) = moved {
            moved.apply(&mut self.folders);
        }
        FormField::new("City").show(ui, |ui| Dropdown::new(&mut self.city, &CITIES, |s| s.to_string()).search("Search").show(ui));
        FormField::new("By way of")
            .show(ui, |ui| Dropdown::many(&mut self.visits, &CITIES, |s| s.to_string()).hint("No other city").show(ui));
        FormField::new("From").show(ui, |ui| TextInput::new(&mut self.start).hint("Any place").suggestions(&CITIES).show(ui));
        let (low, high) = &mut self.price;
        FormField::new(format!("Price, from {low} to {high}"))
            .show(ui, |ui| RangeSlider::new(low, high, 0..=100).step(5.0).names("From", "To").show(ui));
    }

    fn rows(&mut self, ui: &mut Ui) {
        TextInput::new(&mut self.find).hint("Search").clear("Clear the search").show(ui);
        let find = self.find.to_ascii_lowercase();
        let found: Vec<&str> = self.tasks.iter().copied().filter(|t| t.to_ascii_lowercase().contains(&find)).collect();
        if found.is_empty() {
            let nothing = EmptyState::new("Nothing found").text("No task has these words in it").icon("🔍");
            if nothing.action("Clear the search").show(ui) {
                self.find.clear();
            }
        } else {
            Table::new(&[Column::new("Task")]).select_many(&mut self.rows).show(ui, found.len(), |row| {
                let task = found[row.index()];
                let lower = task.to_ascii_lowercase();
                let parts = lower.match_indices(&find).map(|(at, part)| at..at + part.len());
                row.name(task);
                row.cell(|ui| Highlight::new(task, parts).truncate().show(ui));
            });
        }
        self.rows.retain(|row| *row < found.len());
        if ui.add_enabled(!self.rows.is_empty(), Button::new("Delete").icon("🗑").danger()).clicked() {
            self.bin = self.rows.iter().map(|row| found[*row]).collect();
            self.tasks.retain(|task| !self.bin.contains(task));
            self.rows.clear();
            Notice::new(Status::Ok, format!("{} deleted", self.bin.len())).action("undelete", "Undo").send(ui.ctx());
        }
        if Notice::chosen(ui.ctx(), "undelete") {
            self.tasks.append(&mut self.bin);
        }
    }

    fn structure(&mut self, ui: &mut Ui) {
        let r = Button::new("View").icon("⚙").show(ui);
        popover(ui, &r, |ui| {
            Switch::new(&mut self.wrap, "Wrap lines").show(ui);
            Dropdown::new(&mut self.folder, &["Inbox", "Sent", "Drafts"], |s| s.to_string()).show(ui);
        });
        Collapsible::new("Details").starts_open().show(ui, |ui| ui.label("A section that folds away under its title."));
        Collapsible::new("Advanced").open(&mut self.advanced).show(ui, |ui| Switch::new(&mut self.wrap, "Wrap lines").show(ui));
        Split::columns("parts").share(0.4).height(130.0).show(ui, |split| {
            split.pane(|ui| ui.label("Drag the edge between the two parts, or double-click it to put it back."));
            split.pane(|ui| ui.label("What does not fit in a part is scrolled. ".repeat(8)));
        });
    }
}

struct Gallery {
    page: &'static str,
    parts: Parts,
    pattern: Option<Pattern>,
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
            page: "Styles",
            parts: Parts::new(),
            pattern: None,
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

    fn actions(&self, ui: &Ui) -> Actions<Do> {
        let all = [
            Action::new(Do::Reset, "Reset the forms").group("File"),
            Action::new(Do::Quit, "Quit").group("File").keys(Modifiers::COMMAND, Key::Q),
            Action::new(Do::Sidebar, "Sidebar").group("View").keys(Modifiers::COMMAND, Key::B).checked(self.sidebar),
            Action::new(Do::Compact, "Compact").group("View").checked(self.theme.density == Density::Compact),
        ];
        Actions::new(ui, all).palette(Modifiers::COMMAND, Key::K)
    }

    fn act(&mut self, ui: &Ui, action: Do) {
        match action {
            Do::Reset => {
                self.forms.fill(Form::new());
                self.parts = Parts::new();
            }
            Do::Quit => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
            Do::Sidebar => self.sidebar = !self.sidebar,
            Do::Compact => {
                let compact = self.theme.density == Density::Compact;
                self.theme.density = if compact { Density::Comfortable } else { Density::Compact };
            }
        }
    }

    fn menus(&mut self, ui: &mut Ui, actions: &mut Actions<Do>) {
        Menu::new("File").show(ui, |ui| {
            actions.item(ui, Do::Reset);
            ui.separator();
            actions.item(ui, Do::Quit);
        });
        Menu::new("View").show(ui, |ui| {
            actions.item(ui, Do::Sidebar);
            actions.item(ui, Do::Compact);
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
        List::new(&mut self.page, &["Styles", "Components"], |s| s.to_string()).show(ui);
        ui.separator();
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
        ui.weak("Background");
        let name = |pattern: &Option<Pattern>| match pattern {
            Some(Pattern::Grid) => "Grid".into(),
            Some(Pattern::Dots) => "Dots".into(),
            _ => "Plain".into(),
        };
        Dropdown::new(&mut self.pattern, &[None, Some(Pattern::Grid), Some(Pattern::Dots)], name).width(width).show(ui);
        if Switch::new(&mut self.title_bar, "Own title bar").show(ui).changed() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Decorations(!self.title_bar));
        }
    }

    fn status(&mut self, ui: &mut Ui) {
        let (status, text) = if self.forms[0].amount < 1.0 { (Status::Info, "In progress") } else { (Status::Ok, "Done") };
        StatusDot::new(status).text(text).glow(true).show(ui);
        ui.separator();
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
        // Ctrl+K lists all of them.
        let mut actions = self.actions(ui);
        let before = self.theme.clone();
        // The menus go in the title bar when the app draws its own.
        if self.title_bar {
            TitleBar::new("viewr gallery").show(ui, |ui| self.menus(ui, &mut actions));
        } else {
            MenuBar::new().docked().show(ui, |ui| self.menus(ui, &mut actions));
        }
        StatusBar::new().show(ui, |ui| self.status(ui));
        let mut open = self.sidebar;
        Sidebar::left("theme").open(&mut open).show(ui, |ui| self.settings(ui));
        self.sidebar = open;
        Page::new().pattern(self.pattern).show(ui, |ui| match self.page {
            "Styles" => self.contents(ui),
            _ => self.parts.show(ui),
        });
        if let Some(action) = actions.show(ui) {
            self.act(ui, action);
        }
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
