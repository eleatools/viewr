use super::{Demo, Length, Own, field, text};
use crate::code::{Chain, function, with};
use viewr::{
    Button, Card, Collapsible, Dropdown, Grid, List, Menu, MenuBar, MenuItem, NumberInput, Page, Pattern, Sidebar, Slider, Split,
    StatusBar, Switch, TextInput,
    egui::{Ui, UiBuilder, vec2},
};

pub struct CollapsibleDemo {
    title: String,
    starts_open: bool,
    kept: bool,
    open: bool,
    server: String,
    own: Own,
}

impl Default for CollapsibleDemo {
    fn default() -> Self {
        Self { title: "Advanced".into(), starts_open: true, kept: false, open: true, server: String::new(), own: Own::default() }
    }
}

impl Demo for CollapsibleDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let starts = self.starts_open && !self.kept;
        let mut section = Collapsible::new(self.title.clone());
        let mut code = Chain::new(format!("Collapsible::new({:?})", self.title));
        with!(section, code;
            starts => starts_open();
            self.kept => open(&mut self.open => "open");
        );
        own!(section, code, self.own);
        // It starts anew when the option changes.
        ui.push_id(starts, |ui| section.show(ui, |ui| TextInput::new(&mut self.server).hint("Server").show(ui)));
        let body = code.head(4, "", "section", ".show(ui, |ui| {") + "        TextInput::new(server).hint(\"Server\").show(ui);\n    });\n";
        let mut parameters = vec!["ui: &mut egui::Ui", "server: &mut String"];
        if self.kept {
            parameters.push("open: &mut bool");
        }
        function("", "draw", &parameters, &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Title", &mut self.title);
        ui.add_enabled_ui(!self.kept, |ui| Switch::new(&mut self.starts_open, "Starts open").show(ui));
        Switch::new(&mut self.kept, "Your program keeps whether it is open").show(ui);
        self.own.options(ui);
    }
}

pub struct GridDemo {
    cells: usize,
    min_width: Length,
    limited: bool,
    most: usize,
    own: Own,
}

impl Default for GridDemo {
    fn default() -> Self {
        Self { cells: 5, min_width: Length { on: true, points: 180.0 }, limited: false, most: 2, own: Own::default() }
    }
}

const PLANETS: [&str; 8] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"];

impl Demo for GridDemo {
    fn on_page(&self) -> bool {
        true
    }

    fn show(&mut self, ui: &mut Ui) -> String {
        let mut grid = Grid::new();
        let mut code = Chain::new("Grid::new()");
        with!(grid, code;
            self.min_width.on => min_width(self.min_width.points);
            self.limited => max_columns(self.most);
        );
        own!(grid, code, self.own);
        grid.show(ui, |grid| {
            for name in PLANETS.iter().take(self.cells) {
                grid.cell(|ui| Card::new(*name).show(ui, |ui| ui.label("…")));
            }
        });
        let mut body = code.head(4, "", "grid", ".show(ui, |grid| {");
        body += "        for name in names {\n            grid.cell(|ui| Card::new(*name).show(ui, |ui| ui.label(\"…\")));\n        }\n    });\n";
        function("", "draw", &["ui: &mut egui::Ui", "names: &[&str]"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        field(ui, "Cells", |ui| NumberInput::new(&mut self.cells).range(1..=PLANETS.len()).show(ui));
        self.min_width.option(ui, "The least width of a cell", 80.0..=400.0);
        Switch::new(&mut self.limited, "The most columns").show(ui);
        if self.limited {
            NumberInput::new(&mut self.most).range(1..=PLANETS.len()).show(ui);
        }
        self.own.options(ui);
    }
}

pub struct SplitDemo {
    rows: bool,
    /// In hundredths.
    share: u32,
    height: f32,
    file: &'static str,
    own: Own,
}

impl Default for SplitDemo {
    fn default() -> Self {
        Self { rows: false, share: 30, height: 200.0, file: "Notes.txt", own: Own::default() }
    }
}

impl Demo for SplitDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let (mut split, start) = if self.rows {
            (Split::rows("files"), "Split::rows(\"files\")")
        } else {
            (Split::columns("files"), "Split::columns(\"files\")")
        };
        // The place of the edge is kept, so another share needs another name to show.
        if self.share != 50 {
            split = if self.rows { Split::rows(("files", self.share)) } else { Split::columns(("files", self.share)) };
        }
        let mut code = Chain::new(start);
        let share = self.share as f32 / 100.0;
        with!(split, code;
            self.share != 50 => share(share);
            true => height(self.height);
        );
        own!(split, code, self.own);
        split.show(ui, |split| {
            split.pane(|ui| List::new(&mut self.file, &["Notes.txt", "Plan.pdf"], |f| f.to_string()).show(ui));
            split.pane(|ui| ui.label(format!("What is in {}", self.file)));
        });
        let mut body = code.head(4, "", "split", ".show(ui, |split| {");
        body += "        split.pane(|ui| List::new(file, files, |f| f.clone()).show(ui));\n";
        body += "        split.pane(|ui| ui.label(format!(\"What is in {file}\")));\n    });\n";
        function("", "draw", &["ui: &mut egui::Ui", "file: &mut String", "files: &[String]"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.rows, "One above the other").show(ui);
        field(ui, "Share of the first, in percent", |ui| Slider::new(&mut self.share, 10..=90).step(5.0).show(ui));
        field(ui, "Height", |ui| Slider::new(&mut self.height, 120.0..=400.0).step(10.0).show(ui));
        self.own.options(ui);
    }
}

pub struct WindowDemo {
    menus: bool,
    status: bool,
    sidebar: bool,
    right: bool,
    open: bool,
    folder: &'static str,
    pattern: Option<Pattern>,
}

impl Default for WindowDemo {
    fn default() -> Self {
        Self { menus: true, status: true, sidebar: true, right: false, open: true, folder: "Inbox", pattern: None }
    }
}

const HEIGHT: f32 = 320.0;

impl WindowDemo {
    fn window(&mut self, ui: &mut Ui) {
        if self.menus {
            MenuBar::new().docked().show(ui, |ui| {
                Menu::new("View").show(ui, |ui| {
                    if MenuItem::new("Sidebar").checked(self.open).show(ui).clicked() {
                        self.open = !self.open;
                    }
                });
            });
        }
        if self.status {
            StatusBar::new().show(ui, |ui| ui.label("3 messages"));
        }
        if self.sidebar {
            let sidebar = if self.right { Sidebar::right("shown right") } else { Sidebar::left("shown left") };
            sidebar.width(160.0).open(&mut self.open).show(ui, |ui| {
                List::new(&mut self.folder, &["Inbox", "Sent"], |f| f.to_string()).show(ui);
            });
        }
        Page::new().fixed().pattern(self.pattern).show(ui, |ui| {
            ui.heading(self.folder);
            Card::new("").show(ui, |ui| Button::new("Write a message").primary().show(ui));
        });
    }
}

impl Demo for WindowDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        // A part of this page stands in for the window.
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), viewr::egui::Sense::hover());
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.shrink_clip_rect(rect);
            self.window(ui);
        });
        ui.painter().rect_stroke(rect, 0.0, line, viewr::egui::StrokeKind::Outside);

        let mut body = String::from("    // The bars and sidebars come first, then the page in what is left.\n");
        if self.menus {
            body += "    MenuBar::new().docked().show(ui, |ui| {\n        Menu::new(\"View\").show(ui, |ui| {\n";
            body += "            if MenuItem::new(\"Sidebar\").checked(*open).show(ui).clicked() {\n                *open = !*open;\n";
            body += "            }\n        });\n    });\n";
        }
        if self.status {
            body += "    StatusBar::new().show(ui, |ui| ui.label(\"3 messages\"));\n";
        }
        if self.sidebar {
            let side = if self.right { "right" } else { "left" };
            body += &format!("    let sidebar = Sidebar::{side}(\"folders\").width(160.0).open(open);\n    sidebar.show(ui, |ui| {{\n");
            body += "        List::new(folder, &[\"Inbox\", \"Sent\"], |f| f.to_string()).show(ui);\n    });\n";
        }
        let mut page = Chain::new("Page::new()");
        if let Some(pattern) = self.pattern {
            page.call("pattern", &[format!("Pattern::{pattern:?}")]);
        }
        body += &page.head(4, "", "page", ".show(ui, |ui| {");
        body += "        ui.heading(*folder);\n        Card::new(\"\").show(ui, |ui| {\n";
        body += "            Button::new(\"Write a message\").primary().show(ui);\n        });\n    });\n    viewr::show_notices(ui);\n";
        let mut parameters = vec!["ui: &mut egui::Ui", "folder: &mut &'static str"];
        if self.menus || self.sidebar {
            parameters.push("open: &mut bool");
        }
        function("", "draw", &parameters, &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.menus, "Menu bar").show(ui);
        Switch::new(&mut self.status, "Status bar").show(ui);
        Switch::new(&mut self.sidebar, "Sidebar").show(ui);
        ui.add_enabled_ui(self.sidebar, |ui| {
            Switch::new(&mut self.open, "It is open").show(ui);
            Switch::new(&mut self.right, "It is on the right").show(ui);
        });
        let name = |pattern: &Option<Pattern>| pattern.map_or("Plain".into(), |p| format!("{p:?}"));
        let patterns = [None, Some(Pattern::Grid), Some(Pattern::Dots)];
        field(ui, "Background", |ui| Dropdown::new(&mut self.pattern, &patterns, name).show(ui));
    }
}

#[cfg(test)]
mod all {
    use super::{super::*, *};

    impl CollapsibleDemo {
        pub fn all() -> Vec<Self> {
            each(3, |on| Self { starts_open: on(0), kept: on(1), own: Own::some(on(2)), ..Self::default() })
        }
    }
    impl GridDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                min_width: Length { on: on(0), points: 180.0 },
                limited: on(1),
                own: Own::some(on(2)),
                ..Self::default()
            };
            each(3, make)
        }
    }
    impl SplitDemo {
        pub fn all() -> Vec<Self> {
            each(3, |on| Self { rows: on(0), share: if on(1) { 50 } else { 30 }, own: Own::some(on(2)), ..Self::default() })
        }
    }
    impl WindowDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                menus: on(0),
                status: on(1),
                sidebar: on(2),
                right: on(3),
                pattern: on(4).then_some(Pattern::Dots),
                ..Self::default()
            };
            each(5, make)
        }
    }
}
