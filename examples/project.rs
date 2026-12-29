//! A whole window with menus, a form and a table, in four looks to choose from in the View menu.
//!
//!     cargo run --example project

use eframe::egui::{self, Align, Layout, Ui};
use viewr::{
    Button, Card, Checkbox, Column, Dropdown, Grid, Menu, MenuBar, MenuItem, Page, Palette, Progress, Radio, Slider, Sort, Status,
    StatusBar, Style, Switch, Table, Tabs, TextInput, Theme, install, notify, show_notices,
};

const LOOKS: [(Style, Palette); 4] = [
    (Style::SOFT, Palette::TEAL_DARK),
    (Style::PLAIN, Palette::MONO_LIGHT),
    (Style::TECHNICAL, Palette::FIELD_DARK),
    (Style::OUTLINE, Palette::BRICK_LIGHT),
];

struct Task {
    name: &'static str,
    owner: &'static str,
    days: u32,
    done: bool,
}

struct App {
    look: usize,
    name: String,
    every: &'static str,
    summary: bool,
    shared: bool,
    may: &'static str,
    budget: f32,
    show: &'static str,
    tasks: Vec<Task>,
    sort: Option<Sort>,
    task: Option<usize>,
}

impl App {
    fn new() -> Self {
        let tasks = [
            ("Draw the floor plan", "Ada", 4, true),
            ("Ask for three offers", "Grace", 2, true),
            ("Order the windows", "Ada", 1, false),
            ("Paint the north wall", "Linus", 3, false),
            ("Move the bookshelves", "Grace", 1, false),
        ];
        Self {
            look: 0,
            name: "New office".into(),
            every: "Every week",
            summary: true,
            shared: true,
            may: "Can view",
            budget: 0.65,
            show: "All",
            tasks: tasks.map(|(name, owner, days, done)| Task { name, owner, days, done }).into(),
            sort: None,
            task: Some(2),
        }
    }

    /// The part of the work that is done.
    fn done(&self) -> f32 {
        let days = |done: bool| self.tasks.iter().filter(|t| t.done || !done).map(|t| t.days as f32).sum::<f32>();
        days(true) / days(false)
    }

    fn menus(&mut self, ui: &mut Ui) {
        Menu::new("File").show(ui, |ui| {
            if MenuItem::new("Quit").show(ui).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        Menu::new("View").show(ui, |ui| {
            for (i, (style, palette)) in LOOKS.into_iter().enumerate() {
                let name = format!("{}, {}", style.name, palette.name);
                if MenuItem::new(name).checked(i == self.look).show(ui).clicked() {
                    self.look = i;
                    install(ui.ctx(), Theme::new(style, palette));
                }
            }
        });
    }

    fn project(&mut self, ui: &mut Ui) {
        let problem = self.name.trim().is_empty().then_some("A name is needed");
        TextInput::new(&mut self.name).hint("Name").error(problem).show(ui);
        Dropdown::new(&mut self.every, &["Every day", "Every week", "Never"], |s| s.to_string()).show(ui);
        Checkbox::new(&mut self.summary, "Send a summary").show(ui);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(problem.is_none(), Button::new("Save").primary()).clicked() {
                notify(ui.ctx(), Status::Ok, format!("{} is saved", self.name.trim()));
            }
            Button::new("Preview").show(ui);
            Button::new("Delete").danger().show(ui);
        });
    }

    fn sharing(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.shared, "Anyone with the link").show(ui);
        ui.add_enabled_ui(self.shared, |ui| {
            ui.horizontal_wrapped(|ui| {
                for may in ["Can view", "Can edit"] {
                    Radio::new(&mut self.may, may, may).show(ui);
                }
            });
        });
        ui.label(format!("Budget: {:.0} %", self.budget * 100.0));
        Slider::new(&mut self.budget, 0.0..=1.0).show(ui);
    }

    fn tasks(&mut self, ui: &mut Ui) {
        if Tabs::new(&mut self.show, &["All", "Open", "Done"], |s| s.to_string()).show(ui).changed() {
            self.task = None;
        }
        let shown: Vec<usize> = (0..self.tasks.len())
            .filter(|&i| match self.show {
                "Open" => !self.tasks[i].done,
                "Done" => self.tasks[i].done,
                _ => true,
            })
            .collect();
        let columns = [
            Column::new("Task"),
            Column::new("Owner").width(140.0),
            Column::new("Days").width(80.0).right(),
            Column::new("Done").width(80.0),
        ];
        let table = Table::new(&columns).sort(&mut self.sort).select(&mut self.task).empty("No tasks");
        let table = table.show(ui, shown.len(), |row| {
            let task = &mut self.tasks[shown[row.index()]];
            row.text(task.name);
            row.text(task.owner);
            row.text(task.days.to_string());
            row.cell(|ui| Checkbox::new(&mut task.done, "").show(ui));
        });
        if table.sorted
            && let Some(sort) = self.sort
        {
            self.task = None;
            self.tasks.sort_by(|a, b| {
                sort.order(match sort.column {
                    0 => a.name.cmp(b.name),
                    1 => a.owner.cmp(b.owner),
                    2 => a.days.cmp(&b.days),
                    _ => a.done.cmp(&b.done),
                })
            });
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        MenuBar::new().docked().show(ui, |ui| self.menus(ui));
        StatusBar::new().show(ui, |ui| {
            let (style, palette) = &LOOKS[self.look];
            ui.label(format!("{}, {}", style.name, palette.name));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                Progress::new(self.done()).width(140.0).show(ui);
                ui.label("Work done");
            });
        });
        Page::new().show(ui, |ui| {
            Grid::new().show(ui, |grid| {
                grid.cell(|ui| Card::new("Project").show(ui, |ui| self.project(ui)));
                grid.cell(|ui| Card::new("Sharing").show(ui, |ui| self.sharing(ui)));
            });
            Card::new("Tasks").show(ui, |ui| self.tasks(ui));
        });
        show_notices(ui);
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([860.0, 710.0]).with_min_inner_size([400.0, 320.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Project",
        options,
        Box::new(|cc| {
            let (style, palette) = LOOKS[0].clone();
            install(&cc.egui_ctx, Theme::new(style, palette));
            Ok(Box::new(App::new()))
        }),
    )
}
